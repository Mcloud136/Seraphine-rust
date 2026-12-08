use serde_json::{json, Value};

use crate::catalog::Catalog;
use crate::error::CoreError;
use crate::session::SessionManager;

pub async fn current_summoner(session: &SessionManager) -> Result<Value, CoreError> {
    session.lcu_get("/lol-summoner/v1/current-summoner").await
}

pub async fn summoner_by_puuid(session: &SessionManager, puuid: &str) -> Result<Value, CoreError> {
    let path = format!(
        "/lol-summoner/v2/summoners/puuid/{}",
        urlencoding::encode(puuid)
    );
    session.lcu_get(&path).await
}

/// Resolves a summoner by display name or by PUUID.
pub async fn resolve_summoner(session: &SessionManager, query: &str) -> Result<Value, CoreError> {
    let query = query.trim();
    if query.is_empty() {
        return Err(CoreError::InvalidParams("summoner name is empty".into()));
    }
    let path = if query.len() > 30 && query.contains('-') {
        format!(
            "/lol-summoner/v2/summoners/puuid/{}",
            urlencoding::encode(query)
        )
    } else {
        format!(
            "/lol-summoner/v1/summoners?name={}",
            urlencoding::encode(query)
        )
    };
    session.lcu_get(&path).await
}

pub async fn ranked_stats(session: &SessionManager, puuid: &str) -> Result<Value, CoreError> {
    let path = format!("/lol-ranked/v1/ranked-stats/{puuid}");
    session.lcu_get(&path).await
}

pub async fn match_history(
    session: &SessionManager,
    puuid: &str,
    begin: u32,
    end: u32,
) -> Result<Value, CoreError> {
    let path = format!(
        "/lol-match-history/v1/products/lol/{puuid}/matches?begIndex={begin}&endIndex={end}"
    );
    session.lcu_get(&path).await
}

pub async fn match_detail(session: &SessionManager, game_id: u64) -> Result<Value, CoreError> {
    let path = format!("/lol-match-history/v1/games/{game_id}");
    session.lcu_get(&path).await
}

pub async fn platform_config(session: &SessionManager) -> Result<Value, CoreError> {
    session.lcu_get("/lol-platform-config/v1/namespaces").await
}

/// Builds the career page payload: summoner, ranked queues and recent games.
pub async fn overview(
    session: &SessionManager,
    catalog: &Catalog,
    limit: u32,
) -> Result<Value, CoreError> {
    let summoner = current_summoner(session).await?;
    let puuid = summoner
        .get("puuid")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| CoreError::InvalidParams("summoner has no puuid".into()))?;
    overview_for_puuid(session, catalog, &puuid, limit, Some(summoner)).await
}

pub async fn overview_for_puuid(
    session: &SessionManager,
    catalog: &Catalog,
    puuid: &str,
    limit: u32,
    summoner: Option<Value>,
) -> Result<Value, CoreError> {
    let summoner = match summoner {
        Some(summoner) => summoner,
        None => summoner_by_puuid(session, puuid).await?,
    };
    let ranked = ranked_stats(session, puuid).await.unwrap_or(Value::Null);
    // SGP keeps much more history than the client; fall back to LCU when it is
    // unavailable or the account has no SGP summary.
    let (matches, has_more, raw_total, source) =
        match sgp_history_page(session, catalog, puuid, 0, limit.saturating_add(1)).await {
            Ok(page) => {
                let matches = page
                    .matches
                    .into_iter()
                    .take(limit as usize)
                    .collect::<Vec<_>>();
                (matches, page.raw_len > limit, page.raw_len, "sgp")
            }
            Err(_) => {
                let history = match_history(session, puuid, 0, limit).await?;
                let raw_total = history_games(&history).len() as u32;
                let matches = summarize_history(session, catalog, &history, puuid, limit).await;
                (matches, raw_total > limit, raw_total, "lcu")
            }
        };
    log::debug!("overview history source={source} rawLen={raw_total} hasMore={has_more}");

    Ok(json!({
        "summoner": summoner,
        "ranked": ranked,
        "matches": matches,
        "hasMore": has_more,
        "rawTotal": raw_total,
        "nextBegin": limit,
        "pageSize": limit,
    }))
}

/// Loads one page of games for the search view.
///
/// SGP is preferred because it keeps far more history than the client; the LCU
/// path grows its window from index 0 and slices locally, so it keeps working
/// even when the client ignores `begIndex > 0`.
pub async fn matches_page(
    session: &SessionManager,
    catalog: &Catalog,
    puuid: &str,
    begin: u32,
    count: u32,
) -> Result<Value, CoreError> {
    let puuid = puuid.trim();
    if puuid.is_empty() {
        return Err(CoreError::InvalidParams("puuid is empty".into()));
    }
    const MAX_PAGE_BEGIN: u32 = 1000;
    let begin = begin.min(MAX_PAGE_BEGIN);
    let count = count.clamp(1, 50);
    match sgp_history_page(session, catalog, puuid, begin, count).await {
        Ok(page) => {
            let raw_total = begin.saturating_add(page.raw_len);
            log::debug!(
                "matches_page begin={begin} count={count} source=sgp rawLen={} summarized={} nextBegin={} hasMore={}",
                page.raw_len,
                page.matches.len(),
                page.next_begin,
                page.has_more
            );
            Ok(json!({
                "matches": page.matches,
                "nextBegin": page.next_begin,
                "rawTotal": raw_total,
                "hasMore": page.has_more,
                "pageSize": count,
                "source": "sgp",
            }))
        }
        Err(_) => {
            let end = begin.saturating_add(count - 1);
            // The client treats endIndex as inclusive, so probing end+1 tells us
            // whether another screen exists after this page.
            let request_end = end.saturating_add(1);
            let history = match_history(session, puuid, 0, request_end).await?;
            let (slice, next_begin, raw_total, has_more) =
                page_from_history(&history, begin, count);
            let matches = summarize_games(session, catalog, &slice, puuid).await;
            let first = slice
                .first()
                .and_then(|game| game.get("gameId"))
                .cloned()
                .unwrap_or(Value::Null);
            let last = slice
                .last()
                .and_then(|game| game.get("gameId"))
                .cloned()
                .unwrap_or(Value::Null);
            log::debug!(
                "matches_page begin={begin} count={count} source=lcu requestEnd={request_end} rawLen={raw_total} first={first} last={last} summarized={} nextBegin={next_begin} hasMore={has_more}",
                matches.len()
            );
            Ok(json!({
                "matches": matches,
                "nextBegin": next_begin,
                "rawTotal": raw_total,
                "hasMore": has_more,
                "pageSize": count,
                "source": "lcu",
            }))
        }
    }
}

/// Extracts the raw game list from a match-history payload.
fn history_games(history: &Value) -> Vec<Value> {
    history
        .get("games")
        .and_then(|games| games.get("games"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// Slices a page out of the raw (0-based) history window.
///
/// `next_begin` always points past the requested window, so a caller keeps
/// advancing even when the client ignored `begIndex`; `has_more` compares the
/// real history length against that window. Missing or duplicate `gameId`s do
/// not move the cursor.
fn page_slice(all: &[Value], begin: u32, count: u32) -> (Vec<Value>, u32, u32, bool) {
    let raw_total = all.len() as u32;
    let count = count.max(1);
    let end = begin.saturating_add(count - 1);
    let next_begin = begin.saturating_add(count);
    if begin >= raw_total {
        return (Vec::new(), begin, raw_total, false);
    }
    let slice_end = end.min(raw_total - 1);
    let slice = all[begin as usize..=slice_end as usize].to_vec();
    let has_more = raw_total > next_begin;
    (slice, next_begin, raw_total, has_more)
}

/// Builds a page from a fetched history window.
///
/// The caller must request one entry past the page (`0..=end+1`), otherwise
/// `has_more` cannot see a following screen.
fn page_from_history(history: &Value, begin: u32, count: u32) -> (Vec<Value>, u32, u32, bool) {
    let all = history_games(history);
    page_slice(&all, begin, count)
}

struct SgpPage {
    matches: Vec<Value>,
    raw_len: u32,
    next_begin: u32,
    has_more: bool,
}

/// Extracts the SGP SUMMARY games, accepting both `{games:[…]}` and
/// `{data:{games:[…]}}` response shapes.
fn sgp_games(value: &Value) -> Vec<Value> {
    value
        .get("data")
        .and_then(|data| data.get("games"))
        .or_else(|| value.get("games"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// Page bounds for an SGP response that includes one probe entry.
fn sgp_page_bounds(start: u32, count: u32, raw_len: u32) -> (u32, u32, bool) {
    let count = count.clamp(1, 50);
    let display = count.min(raw_len);
    (display, start.saturating_add(display), raw_len > count)
}

/// Maps SGP SUMMARY entries to the same fields the search list consumes.
fn summarize_sgp_entries(entries: &[Value], puuid: &str, catalog: &Catalog) -> Vec<Value> {
    entries
        .iter()
        .filter_map(|entry| {
            let game = entry.get("json").unwrap_or(entry);
            // Entries without this participant (e.g. a data-source mismatch)
            // would only produce zero-value rows; omit them instead.
            let me = game
                .get("participants")
                .and_then(Value::as_array)
                .and_then(|participants| {
                    participants.iter().find(|participant| {
                        participant.get("puuid").and_then(Value::as_str) == Some(puuid)
                    })
                })?;
            let queue_id = game.get("queueId").and_then(Value::as_u64).unwrap_or(0);
            let queue_name = catalog
                .queue_name(queue_id)
                .map(str::to_string)
                .or_else(|| {
                    game.get("gameMode")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                })
                .unwrap_or_else(|| format!("Queue {queue_id}"));
            let champion_id = me.get("championId").and_then(Value::as_u64).unwrap_or(0);
            let champion_name = catalog
                .champion_name(champion_id)
                .map(str::to_string)
                .unwrap_or_else(|| format!("#{champion_id}"));
            Some(json!({
                "gameId": game.get("gameId").and_then(Value::as_u64).unwrap_or(0),
                "queueId": queue_id,
                "queueName": queue_name,
                "gameMode": game.get("gameMode").and_then(Value::as_str).unwrap_or(""),
                "gameCreation": game.get("gameCreation").and_then(Value::as_u64).unwrap_or(0),
                "gameDuration": game.get("gameDuration").and_then(Value::as_u64).unwrap_or(0),
                "championId": champion_id,
                "championName": champion_name,
                "win": me.get("win").and_then(Value::as_bool).unwrap_or(false),
                "kills": me.get("kills").and_then(Value::as_u64).unwrap_or(0),
                "deaths": me.get("deaths").and_then(Value::as_u64).unwrap_or(0),
                "assists": me.get("assists").and_then(Value::as_u64).unwrap_or(0),
            }))
        })
        .collect()
}

/// Loads one SGP SUMMARY page. `start == 0` with no games means SGP has no
/// history for this account, which the caller treats as "fall back to LCU";
/// later empty pages are honest end-of-history pages.
async fn sgp_history_page(
    session: &SessionManager,
    catalog: &Catalog,
    puuid: &str,
    start: u32,
    count: u32,
) -> Result<SgpPage, CoreError> {
    let puuid = puuid.trim();
    if puuid.is_empty() {
        return Err(CoreError::InvalidParams("puuid is empty".into()));
    }
    const MAX_SGP_START: u32 = 1000;
    let start = start.min(MAX_SGP_START);
    let count = count.clamp(1, 50);
    let requested = count.saturating_add(1);
    let path = format!("/match-history-query/v1/products/lol/player/{puuid}/SUMMARY");
    let params = json!({ "startIndex": start, "count": requested });
    let mut entries = sgp_games(&session.sgp_get(&path, Some(params.clone())).await?);
    // A short or empty page can be a transient data-source wobble; retry the
    // same window once and keep whichever answer is longer. Never loop further.
    let mut retried = false;
    if (entries.len() as u32) < requested {
        retried = true;
        if let Ok(data) = session.sgp_get(&path, Some(params)).await {
            let second = sgp_games(&data);
            if second.len() > entries.len() {
                entries = second;
            }
        }
    }
    if entries.is_empty() {
        if start == 0 {
            return Err(CoreError::InvalidState("sgp history is unavailable".into()));
        }
        return Ok(SgpPage {
            matches: Vec::new(),
            raw_len: 0,
            next_begin: start,
            has_more: false,
        });
    }
    let raw_len = entries.len() as u32;
    let (display_len, next_begin, has_more) = sgp_page_bounds(start, count, raw_len);
    let matches = summarize_sgp_entries(&entries[..display_len as usize], puuid, catalog);
    log::debug!(
        "sgp_history_page start={start} count={count} rawLen={raw_len} summarized={} nextBegin={next_begin} hasMore={has_more} retried={retried}",
        matches.len()
    );
    Ok(SgpPage {
        matches,
        raw_len,
        next_begin,
        has_more,
    })
}

async fn summarize_history(
    session: &SessionManager,
    catalog: &Catalog,
    history: &Value,
    puuid: &str,
    limit: u32,
) -> Vec<Value> {
    let games = history_games(history);
    let take = (limit as usize).min(games.len());
    summarize_games(session, catalog, &games[..take], puuid).await
}

async fn summarize_games(
    session: &SessionManager,
    catalog: &Catalog,
    games: &[Value],
    puuid: &str,
) -> Vec<Value> {
    const DETAIL_CONCURRENCY: usize = 6;
    let selected = games
        .iter()
        .filter(|game| game.get("gameId").and_then(Value::as_u64).is_some())
        .collect::<Vec<_>>();

    let mut matches = Vec::with_capacity(selected.len());
    for chunk in selected.chunks(DETAIL_CONCURRENCY) {
        let details = futures_util::future::join_all(chunk.iter().map(|game| {
            let game_id = game
                .get("gameId")
                .and_then(Value::as_u64)
                .unwrap_or_default();
            async move { match_detail(session, game_id).await.ok() }
        }))
        .await;
        for (game, detail) in chunk.iter().zip(details) {
            matches.push(summarize_game(game, detail.as_ref(), puuid, catalog));
        }
    }
    matches
}

fn summarize_game(game: &Value, detail: Option<&Value>, puuid: &str, catalog: &Catalog) -> Value {
    let source = detail.unwrap_or(game);
    let participant = source
        .get("participantIdentities")
        .and_then(Value::as_array)
        .and_then(|identities| {
            identities.iter().find(|identity| {
                identity
                    .get("player")
                    .and_then(|player| player.get("puuid"))
                    .and_then(Value::as_str)
                    == Some(puuid)
            })
        })
        .and_then(|identity| identity.get("participantId"))
        .and_then(Value::as_u64);

    let participants = source.get("participants").and_then(Value::as_array);
    let stats = participants
        .and_then(|participants| {
            participants.iter().find(|candidate| {
                participant.is_some_and(|id| {
                    candidate.get("participantId").and_then(Value::as_u64) == Some(id)
                })
            })
        })
        .or_else(|| participants.and_then(|participants| participants.first()));

    let stats = stats.and_then(|entry| entry.get("stats"));
    let champion_id = stats
        .and_then(|stats| stats.get("championId"))
        .and_then(Value::as_u64)
        .or_else(|| {
            source
                .get("participants")
                .and_then(Value::as_array)
                .and_then(|participants| {
                    participants
                        .iter()
                        .find(|entry| {
                            entry.get("participantId").and_then(Value::as_u64) == participant
                        })
                        .and_then(|entry| entry.get("championId"))
                        .and_then(Value::as_u64)
                })
        })
        .unwrap_or(0);
    let queue_id = source
        .get("queueId")
        .and_then(Value::as_u64)
        .or_else(|| game.get("queueId").and_then(Value::as_u64))
        .unwrap_or(0);
    let queue_name = catalog
        .queue_name(queue_id)
        .map(str::to_string)
        .or_else(|| {
            source
                .get("gameMode")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_else(|| format!("Queue {queue_id}"));
    let champion_name = catalog
        .champion_name(champion_id)
        .map(str::to_string)
        .unwrap_or_else(|| format!("#{champion_id}"));

    json!({
        "gameId": source.get("gameId").and_then(Value::as_u64).unwrap_or(0),
        "queueId": queue_id,
        "queueName": queue_name,
        "gameMode": source.get("gameMode").and_then(Value::as_str).unwrap_or(""),
        "gameCreation": source.get("gameCreation").and_then(Value::as_u64).unwrap_or(0),
        "gameDuration": source.get("gameDuration").and_then(Value::as_u64).unwrap_or(0),
        "championId": champion_id,
        "championName": champion_name,
        "win": stats.and_then(|stats| stats.get("win")).and_then(Value::as_bool).unwrap_or(false),
        "kills": stats.and_then(|stats| stats.get("kills")).and_then(Value::as_u64).unwrap_or(0),
        "deaths": stats.and_then(|stats| stats.get("deaths")).and_then(Value::as_u64).unwrap_or(0),
        "assists": stats.and_then(|stats| stats.get("assists")).and_then(Value::as_u64).unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn summarizes_the_searched_participant() {
        let game = json!({ "gameId": 42, "queueId": 450 });
        let detail = json!({
            "gameId": 42,
            "queueId": 450,
            "gameMode": "ARAM",
            "gameCreation": 1_700_000_000_000u64,
            "gameDuration": 900,
            "participantIdentities": [
                { "participantId": 3, "player": { "puuid": "p1" } }
            ],
            "participants": [
                {
                    "participantId": 3,
                    "teamId": 100,
                    "championId": 1,
                    "stats": { "win": true, "kills": 5, "deaths": 2, "assists": 10 }
                },
                {
                    "participantId": 4,
                    "teamId": 200,
                    "championId": 2,
                    "stats": { "win": false, "kills": 1, "deaths": 8, "assists": 3 }
                }
            ]
        });

        let summary = summarize_game(&game, Some(&detail), "p1", &Catalog::empty());
        assert_eq!(summary["gameId"], 42);
        assert_eq!(summary["queueId"], 450);
        assert_eq!(summary["queueName"], "ARAM");
        assert_eq!(summary["championId"], 1);
        assert_eq!(summary["championName"], "#1");
        assert_eq!(summary["win"], true);
        assert_eq!(summary["kills"], 5);
        assert_eq!(summary["deaths"], 2);
        assert_eq!(summary["assists"], 10);
    }

    #[test]
    fn falls_back_to_the_list_entry_without_details() {
        let game = json!({
            "gameId": 7,
            "queueId": 420,
            "gameMode": "CLASSIC",
            "gameCreation": 1_700_000_000_000u64,
            "gameDuration": 1800
        });
        let summary = summarize_game(&game, None, "p1", &Catalog::empty());
        assert_eq!(summary["gameId"], 7);
        assert_eq!(summary["championId"], 0);
        assert_eq!(summary["win"], false);
        assert_eq!(summary["kills"], 0);
    }

    fn raw_games(ids: &[u64]) -> Vec<Value> {
        ids.iter().map(|id| json!({ "gameId": id })).collect()
    }

    #[test]
    fn history_games_reads_the_nested_payload() {
        let history = json!({ "games": { "games": [{ "gameId": 1 }, { "gameId": 2 }] } });
        assert_eq!(history_games(&history).len(), 2);
        assert!(history_games(&json!({})).is_empty());
    }

    #[test]
    fn page_slice_covers_a_full_window_past_the_history() {
        let all = raw_games(&(1..=21).collect::<Vec<_>>());
        let (slice, next_begin, raw_total, has_more) = page_slice(&all, 10, 10);
        assert_eq!(slice.len(), 10);
        assert_eq!(slice[0]["gameId"], 11);
        assert_eq!(slice[9]["gameId"], 20);
        assert_eq!(next_begin, 20);
        assert_eq!(raw_total, 21);
        assert!(has_more);
    }

    #[test]
    fn page_slice_stops_at_a_short_history() {
        let all = raw_games(&[1, 2, 3, 4, 5]);
        let (slice, next_begin, raw_total, has_more) = page_slice(&all, 0, 10);
        assert_eq!(slice.len(), 5);
        assert_eq!(next_begin, 10);
        assert_eq!(raw_total, 5);
        assert!(!has_more);
    }

    #[test]
    fn page_slice_advances_even_when_a_client_ignores_beg_index() {
        // The window is always grown from 0; consecutive slices must move on.
        let all = raw_games(&(1..=25).collect::<Vec<_>>());
        let (_, next_1, _, more_1) = page_slice(&all, 0, 10);
        let (slice_2, next_2, _, more_2) = page_slice(&all, next_1, 10);
        let (slice_3, next_3, _, more_3) = page_slice(&all, next_2, 10);
        assert_eq!(next_1, 10);
        assert_eq!(next_2, 20);
        assert_eq!(slice_2[0]["gameId"], 11);
        assert_eq!(next_3, 30);
        assert_eq!(slice_3.len(), 5);
        assert!(more_1);
        assert!(more_2);
        assert!(!more_3);
    }

    #[test]
    fn page_slice_returns_an_empty_page_past_the_history() {
        let all = raw_games(&[1, 2, 3, 4, 5]);
        let (slice, next_begin, raw_total, has_more) = page_slice(&all, 5, 10);
        assert!(slice.is_empty());
        assert_eq!(next_begin, 5);
        assert_eq!(raw_total, 5);
        assert!(!has_more);
        let (empty, next, _, more) = page_slice(&all, 99, 10);
        assert!(empty.is_empty());
        assert_eq!(next, 99);
        assert!(!more);
    }

    #[test]
    fn page_slice_keeps_missing_and_duplicate_ids_from_moving_the_cursor() {
        let all = vec![
            json!({ "gameId": 1 }),
            json!({ "foo": "no-game-id" }),
            json!({ "gameId": 1 }),
            json!({ "gameId": 2 }),
        ];
        let (slice, next_begin, raw_total, has_more) = page_slice(&all, 1, 2);
        assert_eq!(slice.len(), 2);
        assert_eq!(next_begin, 3);
        assert_eq!(raw_total, 4);
        assert!(has_more);
        assert!(slice[0].get("gameId").is_none());
        assert_eq!(slice[1]["gameId"], 1);
    }

    #[test]
    fn page_slice_treats_a_zero_count_as_one_entry() {
        let all = raw_games(&[1, 2]);
        let (slice, next_begin, raw_total, has_more) = page_slice(&all, 0, 0);
        assert_eq!(slice.len(), 1);
        assert_eq!(next_begin, 1);
        assert_eq!(raw_total, 2);
        assert!(has_more);
    }

    fn history_of(ids: &[u64]) -> Value {
        json!({ "games": { "games": raw_games(ids) } })
    }

    #[test]
    fn page_from_history_sees_the_next_screen_through_the_probe_entry() {
        // Page end is 9; the caller requested 0..=10, so 11 entries arrive.
        let history = history_of(&(1..=11).collect::<Vec<_>>());
        let (slice, next_begin, raw_total, has_more) = page_from_history(&history, 0, 10);
        assert_eq!(slice.len(), 10);
        assert_eq!(next_begin, 10);
        assert_eq!(raw_total, 11);
        assert!(has_more);
    }

    #[test]
    fn page_from_history_stops_when_the_probe_slot_is_empty() {
        // Page end is 9; only the page itself exists (10 entries).
        let history = history_of(&(1..=10).collect::<Vec<_>>());
        let (slice, next_begin, raw_total, has_more) = page_from_history(&history, 0, 10);
        assert_eq!(slice.len(), 10);
        assert_eq!(next_begin, 10);
        assert_eq!(raw_total, 10);
        assert!(!has_more);
    }

    #[test]
    fn page_from_history_handles_short_and_ignored_windows() {
        let history = history_of(&[1, 2, 3, 4, 5]);
        let (slice, next_begin, raw_total, has_more) = page_from_history(&history, 0, 10);
        assert_eq!(slice.len(), 5);
        assert_eq!(next_begin, 10);
        assert_eq!(raw_total, 5);
        assert!(!has_more);
        // A client returning the same short window cannot trap the cursor.
        let (empty, next, _, more) = page_from_history(&history, 5, 10);
        assert!(empty.is_empty());
        assert_eq!(next, 5);
        assert!(!more);
    }

    #[test]
    fn page_from_history_advances_with_duplicate_and_missing_ids() {
        let history = json!({ "games": { "games": [
            { "gameId": 1 },
            { "foo": "no-game-id" },
            { "gameId": 1 },
            { "gameId": 2 },
            { "gameId": 3 }
        ] } });
        let (slice, next_begin, raw_total, has_more) = page_from_history(&history, 1, 2);
        assert_eq!(slice.len(), 2);
        assert_eq!(next_begin, 3);
        assert_eq!(raw_total, 5);
        assert!(has_more);
    }

    #[test]
    fn summarize_sgp_entries_maps_participant_fields() {
        let entries = vec![
            json!({
                "json": {
                    "gameId": 11,
                    "queueId": 420,
                    "gameMode": "CLASSIC",
                    "gameCreation": 1_700_000_000_000u64,
                    "gameDuration": 1800,
                    "participants": [
                        { "puuid": "p1", "championId": 1, "win": true, "kills": 5, "deaths": 2, "assists": 10 },
                        { "puuid": "p2", "championId": 9, "win": false, "kills": 1, "deaths": 8, "assists": 3 }
                    ]
                }
            }),
            json!({
                "gameId": 12,
                "queueId": 450,
                "gameMode": "ARAM",
                "gameCreation": 1_700_000_100_000u64,
                "gameDuration": 900,
                "participants": [
                    { "puuid": "p2", "championId": 9, "win": false, "kills": 1, "deaths": 8, "assists": 3 },
                    { "puuid": "p1", "championId": 2, "win": false, "kills": 2, "deaths": 4, "assists": 6 }
                ]
            }),
        ];
        let summaries = summarize_sgp_entries(&entries, "p1", &Catalog::empty());
        assert_eq!(summaries.len(), 2);
        assert_eq!(summaries[0]["gameId"], 11);
        assert_eq!(summaries[0]["queueId"], 420);
        assert_eq!(summaries[0]["queueName"], "CLASSIC");
        assert_eq!(summaries[0]["championId"], 1);
        assert_eq!(summaries[0]["championName"], "#1");
        assert_eq!(summaries[0]["win"], true);
        assert_eq!(summaries[0]["kills"], 5);
        assert_eq!(summaries[0]["deaths"], 2);
        assert_eq!(summaries[0]["assists"], 10);
        assert_eq!(summaries[1]["gameId"], 12);
        assert_eq!(summaries[1]["queueName"], "ARAM");
        assert_eq!(summaries[1]["championId"], 2);
        assert_eq!(summaries[1]["win"], false);
        assert_eq!(summaries[1]["kills"], 2);
        assert_eq!(summaries[1]["deaths"], 4);
        assert_eq!(summaries[1]["assists"], 6);
    }

    #[test]
    fn summarize_sgp_entries_skips_entries_without_the_participant() {
        let entries = vec![
            json!({ "json": { "gameId": 1, "participants": [
                { "puuid": "p1", "championId": 1, "win": true, "kills": 1, "deaths": 2, "assists": 3 }
            ] } }),
            json!({ "json": { "gameId": 2, "participants": [
                { "puuid": "p2", "championId": 9, "win": false, "kills": 0, "deaths": 0, "assists": 0 }
            ] } }),
        ];
        let summaries = summarize_sgp_entries(&entries, "p1", &Catalog::empty());
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0]["gameId"], 1);
        assert_eq!(summaries[0]["championId"], 1);
    }

    #[test]
    fn sgp_page_bounds_uses_the_probe_entry_for_has_more() {
        // count=20 requested, 21 entries returned (one probe entry).
        let (display, next_begin, has_more) = sgp_page_bounds(0, 20, 21);
        assert_eq!(display, 20);
        assert_eq!(next_begin, 20);
        assert!(has_more);

        // Exactly one page, no probe slot.
        let (display, next_begin, has_more) = sgp_page_bounds(20, 20, 20);
        assert_eq!(display, 20);
        assert_eq!(next_begin, 40);
        assert!(!has_more);

        // Short page.
        let (display, next_begin, has_more) = sgp_page_bounds(0, 20, 7);
        assert_eq!(display, 7);
        assert_eq!(next_begin, 7);
        assert!(!has_more);

        // Empty page past the start.
        let (display, next_begin, has_more) = sgp_page_bounds(40, 20, 0);
        assert_eq!(display, 0);
        assert_eq!(next_begin, 40);
        assert!(!has_more);
    }

    #[test]
    fn sgp_page_bounds_clamps_the_page_size_to_fifty() {
        let (display, next_begin, has_more) = sgp_page_bounds(10, 99, 60);
        assert_eq!(display, 50);
        assert_eq!(next_begin, 60);
        assert!(has_more);
    }

    #[test]
    fn sgp_games_accepts_both_response_shapes() {
        let wrapped = json!({ "data": { "games": [{ "json": { "gameId": 1 } }] } });
        let flat = json!({ "games": [{ "gameId": 2 }] });
        assert_eq!(sgp_games(&wrapped).len(), 1);
        assert_eq!(sgp_games(&flat).len(), 1);
        assert!(sgp_games(&json!({})).is_empty());
    }
}
