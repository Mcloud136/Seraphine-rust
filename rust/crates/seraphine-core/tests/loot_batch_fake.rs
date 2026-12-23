//! Scripted fake transport exercises the real WriteService batch engine
//! (guards, quarantine, readback, stop, audit) without any LCU write.

use seraphine_core::error::CoreError;
use seraphine_core::loot::{
    self, BatchKind, LootCraftSpec, LootProgress, LootTransport, LootTransportError,
    LOOT_BATCH_TOO_LARGE, LOOT_BUSY, LOOT_DUPLICATE_ITEM, LOOT_INVALID_ITEM, LOOT_MIXED_BATCH,
    LOOT_OUTCOME_UNKNOWN, LOOT_STALE_PREVIEW,
};
use seraphine_core::paths::AppPaths;
use seraphine_core::writes::WriteService;
use seraphine_core::SessionManager;
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

const MAP: &str = include_str!("fixtures/loot/player_loot_map_sanitized.json");
const RECIPES: &str = include_str!("fixtures/loot/recipes_sanitized.json");

struct FakeState {
    map: Value,
    recipes: Value,
    phase: Value,
    enabled: Value,
    /// Responses queued for POSTs: Ok(value) or Err(message).
    posts: VecDeque<Result<Value, LootTransportError>>,
    post_calls: Vec<(String, Value)>,
    /// Number of readback polls to fail before returning the current map.
    readback_failures: u32,
    readback_remaining: u32,
    /// Extra sleeps recorded.
    slept_ms: Vec<u64>,
}

struct FakeTransport {
    state: Arc<Mutex<FakeState>>,
}

impl FakeTransport {
    fn new() -> (Arc<Self>, Arc<Mutex<FakeState>>) {
        let state = Arc::new(Mutex::new(FakeState {
            map: serde_json::from_str(MAP).unwrap(),
            recipes: serde_json::from_str(RECIPES).unwrap(),
            phase: json!("None"),
            enabled: json!(true),
            posts: VecDeque::new(),
            post_calls: Vec::new(),
            readback_failures: 0,
            readback_remaining: 0,
            slept_ms: Vec::new(),
        }));
        (
            Arc::new(Self {
                state: Arc::clone(&state),
            }),
            state,
        )
    }
}

#[async_trait::async_trait]
impl LootTransport for FakeTransport {
    async fn get_json(&self, path: &str) -> Result<Value, LootTransportError> {
        let mut state = self.state.lock().unwrap();
        if path == "/lol-loot/v1/player-loot-map" {
            if state.readback_remaining > 0 && state.readback_failures > 0 {
                state.readback_failures -= 1;
                return Err(LootTransportError::new(None, "readback failed"));
            }
            return Ok(state.map.clone());
        }
        if path == "/lol-gameflow/v1/gameflow-phase" {
            return Ok(state.phase.clone());
        }
        if path == "/lol-loot/v1/enabled" {
            return Ok(state.enabled.clone());
        }
        if let Some(loot_id) = path.strip_prefix("/lol-loot/v1/recipes/initial-item/") {
            // The sanitized fixture is keyed by a readable alias; route the
            // two known loot ids to their recipe lists.
            let key = match loot_id {
                "CHAMPION_RENTAL_90001" => "champion_rental_90001",
                "CHAMPION_SKIN_RENTAL_90003" => "skin_rental_90003",
                "CHEST_sample" | "CHEST_live_1" => "chest_sample",
                _ => loot_id,
            };
            return Ok(state.recipes[key].clone());
        }
        Err(LootTransportError::new(
            Some(404),
            format!("unexpected GET {path}"),
        ))
    }

    async fn post_json(&self, path: &str, body: &Value) -> Result<Value, LootTransportError> {
        let mut state = self.state.lock().unwrap();
        state.post_calls.push((path.to_string(), body.clone()));
        state.readback_remaining = 10;
        if let Some(scripted) = state.posts.pop_front() {
            match scripted {
                Ok(value) => {
                    // Apply the expected map mutation when the scripted
                    // response is a confirming one.
                    let repeat: u64 = path
                        .rsplit("repeat=")
                        .next()
                        .and_then(|value| value.parse().ok())
                        .unwrap_or(1);
                    let loot_id = body
                        .as_array()
                        .and_then(|items| items.first())
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    if let Some(count) = state
                        .map
                        .get_mut(&loot_id)
                        .and_then(|entry| entry.get_mut("count"))
                    {
                        let current = count.as_u64().unwrap_or(0);
                        *count = json!(current.saturating_sub(repeat));
                    }
                    if let Some(currency) = state
                        .map
                        .get_mut("CURRENCY_champion")
                        .and_then(|entry| entry.get_mut("count"))
                    {
                        let current = currency.as_u64().unwrap_or(0);
                        *currency = json!(current.saturating_add(960 * repeat));
                    }
                    Ok(value)
                }
                Err(message) => Err(message),
            }
        } else {
            Err(LootTransportError::new(None, "no scripted response"))
        }
    }

    async fn sleep_ms(&self, millis: u64) {
        self.state.lock().unwrap().slept_ms.push(millis);
    }
}

fn service(label: &str) -> (WriteService, Arc<SessionManager>, AppPaths) {
    let root = std::env::temp_dir().join(format!(
        "seraphine-loot-test-{}-{}",
        std::process::id(),
        label
    ));
    let _ = std::fs::remove_dir_all(&root);
    let paths = AppPaths {
        legacy_data: root.join("legacy"),
        local: root.clone(),
        state: root.join("app"),
        cache: root.join("cache"),
        catalog: root.clone(),
    };
    std::fs::create_dir_all(&paths.state).unwrap();
    let session = SessionManager::new(paths.clone());
    let writes = WriteService::new(Arc::clone(&session), &paths);
    (writes, session, paths)
}

async fn current_plan_hash(
    transport: &FakeTransport,
    kind: BatchKind,
    specs: &[LootCraftSpec],
) -> String {
    let plan = loot::plan_from_transport(transport, kind, specs, &[])
        .await
        .expect("plan");
    plan.plan_hash
}

fn disenchant_spec(loot_id: &str, repeat: u32) -> LootCraftSpec {
    LootCraftSpec {
        loot_id: loot_id.to_string(),
        repeat,
        kind: None,
    }
}

fn confirm_response(loot_id: &str) -> Value {
    json!({
        "added": [{"deltaCount": 960, "playerLoot": {"lootId": "CURRENCY_champion", "lootName": "CURRENCY_champion", "count": 12960}}],
        "removed": [{"deltaCount": 1, "playerLoot": {"lootId": loot_id, "lootName": loot_id, "count": 0}}],
        "redeemed": []
    })
}

#[tokio::test]
async fn disenchant_batch_completes_with_response_evidence() {
    let (writes, _session, paths) = service("disenchant_batch_completes");
    let (transport, state) = FakeTransport::new();
    state
        .lock()
        .unwrap()
        .posts
        .push_back(Ok(confirm_response("CHAMPION_RENTAL_90001")));
    let events = Arc::new(Mutex::new(Vec::<LootProgress>::new()));
    let sink = events.clone();
    let progress = move |event: LootProgress| sink.lock().unwrap().push(event);
    let hash = current_plan_hash(
        transport.as_ref(),
        BatchKind::Disenchant,
        &[disenchant_spec("CHAMPION_RENTAL_90001", 1)],
    )
    .await;
    let result = writes
        .craft_loot_batch_with(
            transport.as_ref(),
            "batch-1",
            BatchKind::Disenchant,
            &[disenchant_spec("CHAMPION_RENTAL_90001", 1)],
            Some(&hash),
            &progress,
        )
        .await
        .expect("batch runs");
    assert_eq!(result.state, "completed", "{result:?}");
    assert_eq!(result.items[0].state, "completed");
    assert!(result.unknown_loot_ids.is_empty());
    let state = state.lock().unwrap();
    assert_eq!(state.post_calls.len(), 1);
    let (path, body) = &state.post_calls[0];
    assert_eq!(
        path,
        "/lol-loot/v1/recipes/CHAMPION_RENTAL_disenchant/craft?repeat=1"
    );
    assert_eq!(body, &json!(["CHAMPION_RENTAL_90001"]));
    // Audit log written.
    let audit = std::fs::read_to_string(paths.state.join("loot-audit.jsonl")).unwrap();
    assert!(audit.contains("CHAMPION_RENTAL_90001"));
    assert!(audit.contains("batch-1"));
    // Progress emitted running + completed.
    let events = events.lock().unwrap();
    assert!(events.iter().any(|event| event.state == "completed"));
    let _ = std::fs::remove_dir_all(&paths.local);
}

#[tokio::test]
async fn transport_error_without_readback_change_quarantines_and_blocks_retry() {
    let (writes, _session, paths) = service("quarantine");
    let (transport, state) = FakeTransport::new();
    // First POST times out; the map does not change; readback polls fail so
    // the outcome cannot be proven -> Unknown + quarantine.
    state
        .lock()
        .unwrap()
        .posts
        .push_back(Err(LootTransportError::new(None, "timed out")));
    state.lock().unwrap().readback_failures = 100;
    let progress = |_event: LootProgress| {};
    let hash = current_plan_hash(
        transport.as_ref(),
        BatchKind::Disenchant,
        &[disenchant_spec("CHAMPION_RENTAL_90001", 1)],
    )
    .await;
    let result = writes
        .craft_loot_batch_with(
            transport.as_ref(),
            "batch-2",
            BatchKind::Disenchant,
            &[disenchant_spec("CHAMPION_RENTAL_90001", 1)],
            Some(&hash),
            &progress,
        )
        .await
        .expect("batch returns an unknown result");
    assert_eq!(result.state, "unknown", "{result:?}");
    assert_eq!(result.unknown_loot_ids, vec!["CHAMPION_RENTAL_90001"]);
    // A new batch id must still be blocked by the per-loot quarantine.
    {
        let mut guard = state.lock().unwrap();
        guard.readback_failures = 0;
        guard.readback_remaining = 0;
        guard
            .posts
            .push_back(Ok(confirm_response("CHAMPION_RENTAL_90001")));
    }
    let blocked = writes
        .craft_loot_batch_with(
            transport.as_ref(),
            "batch-3",
            BatchKind::Disenchant,
            &[disenchant_spec("CHAMPION_RENTAL_90001", 1)],
            None,
            &progress,
        )
        .await;
    match blocked {
        Err(CoreError::Loot(code, _)) => assert_eq!(code, LOOT_OUTCOME_UNKNOWN),
        other => panic!("expected quarantine rejection, got {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&paths.local);
}

#[tokio::test]
async fn http_4xx_without_effect_removes_guard() {
    let (writes, _session, paths) = service("http_4xx");
    let (transport, state) = FakeTransport::new();
    state
        .lock()
        .unwrap()
        .posts
        .push_back(Err(LootTransportError::new(
            Some(400),
            "LCU HTTP error: HTTP status client error (400 Bad Request)",
        )));
    let progress = |_event: LootProgress| {};
    let hash = current_plan_hash(
        transport.as_ref(),
        BatchKind::Disenchant,
        &[disenchant_spec("CHAMPION_RENTAL_90001", 1)],
    )
    .await;
    let result = writes
        .craft_loot_batch_with(
            transport.as_ref(),
            "batch-4",
            BatchKind::Disenchant,
            &[disenchant_spec("CHAMPION_RENTAL_90001", 1)],
            Some(&hash),
            &progress,
        )
        .await
        .expect("batch returns failed");
    assert_eq!(result.state, "failed", "{result:?}");
    assert_eq!(result.items[0].state, "failed");
    // The operation can be retried with the same batch id (guard removed).
    state
        .lock()
        .unwrap()
        .posts
        .push_back(Ok(confirm_response("CHAMPION_RENTAL_90001")));
    let retry = writes
        .craft_loot_batch_with(
            transport.as_ref(),
            "batch-4",
            BatchKind::Disenchant,
            &[disenchant_spec("CHAMPION_RENTAL_90001", 1)],
            Some(&hash),
            &progress,
        )
        .await
        .expect("retry allowed");
    assert_eq!(retry.state, "completed", "{retry:?}");
    let _ = std::fs::remove_dir_all(&paths.local);
}

#[tokio::test]
async fn stale_preview_hash_is_rejected_before_any_post() {
    let (writes, _session, paths) = service("stale_preview");
    let (transport, state) = FakeTransport::new();
    let plan = loot::plan_from_transport(
        transport.as_ref(),
        BatchKind::Disenchant,
        &[disenchant_spec("CHAMPION_RENTAL_90001", 1)],
        &[],
    )
    .await
    .unwrap();
    assert!(plan.can_execute, "{:?}", plan.rejected);
    // Mutate the item's count so the plan hash no longer matches.
    state.lock().unwrap().map["CHAMPION_RENTAL_90001"]["count"] = json!(5);
    let progress = |_event: LootProgress| {};
    let rejected = writes
        .craft_loot_batch_with(
            transport.as_ref(),
            "batch-5",
            BatchKind::Disenchant,
            &[disenchant_spec("CHAMPION_RENTAL_90001", 1)],
            Some(&plan.plan_hash),
            &progress,
        )
        .await;
    match rejected {
        Err(CoreError::Loot(code, _)) => assert_eq!(code, LOOT_STALE_PREVIEW),
        other => panic!("expected stale preview rejection, got {other:?}"),
    }
    assert!(
        state.lock().unwrap().post_calls.is_empty(),
        "no POST before stale rejection"
    );
    let _ = std::fs::remove_dir_all(&paths.local);
}

#[tokio::test]
async fn batch_validation_rejects_duplicates_and_mixed_kinds() {
    let (writes, _session, paths) = service("batch_validation");
    let (transport, _state) = FakeTransport::new();
    let progress = |_event: LootProgress| {};
    let dup = writes
        .craft_loot_batch_with(
            transport.as_ref(),
            "batch-6",
            BatchKind::Disenchant,
            &[
                disenchant_spec("CHAMPION_RENTAL_90001", 1),
                disenchant_spec("CHAMPION_RENTAL_90001", 1),
            ],
            None,
            &progress,
        )
        .await;
    match dup {
        Err(CoreError::Loot(code, _)) => assert_eq!(code, LOOT_DUPLICATE_ITEM),
        other => panic!("expected duplicate rejection, got {other:?}"),
    }
    let mixed = writes
        .craft_loot_batch_with(
            transport.as_ref(),
            "batch-7",
            BatchKind::Disenchant,
            &[LootCraftSpec {
                loot_id: "CHAMPION_RENTAL_90001".into(),
                repeat: 1,
                kind: Some("open".into()),
            }],
            None,
            &progress,
        )
        .await;
    match mixed {
        Err(CoreError::Loot(code, _)) => assert_eq!(code, LOOT_MIXED_BATCH),
        other => panic!("expected mixed rejection, got {other:?}"),
    }
    let too_many: Vec<LootCraftSpec> = (0..51)
        .map(|index| disenchant_spec(&format!("CHAMPION_RENTAL_{index}"), 1))
        .collect();
    let large = writes
        .craft_loot_batch_with(
            transport.as_ref(),
            "batch-8",
            BatchKind::Disenchant,
            &too_many,
            None,
            &progress,
        )
        .await;
    match large {
        Err(CoreError::Loot(code, _)) => assert_eq!(code, LOOT_BATCH_TOO_LARGE),
        other => panic!("expected too-large rejection, got {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&paths.local);
}

#[tokio::test]
async fn concurrent_second_batch_is_busy() {
    let (writes, _session, paths) = service("concurrent");
    let (transport, _state) = FakeTransport::new();
    // Hold the batch lock manually to simulate a running batch.
    let held = writes.loot_lock_for_test().lock().await;
    let progress = |_event: LootProgress| {};
    let busy = writes
        .craft_loot_batch_with(
            transport.as_ref(),
            "batch-9",
            BatchKind::Disenchant,
            &[disenchant_spec("CHAMPION_RENTAL_90001", 1)],
            None,
            &progress,
        )
        .await;
    drop(held);
    match busy {
        Err(CoreError::Loot(code, _)) => assert_eq!(code, LOOT_BUSY),
        other => panic!("expected busy rejection, got {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&paths.local);
}

#[tokio::test]
async fn stop_is_cooperative_between_items() {
    let (writes, _session, paths) = service("stop_is");
    let (transport, state) = FakeTransport::new();
    // Two items; after the first completes the stop request is honoured.
    state
        .lock()
        .unwrap()
        .posts
        .push_back(Ok(confirm_response("CHAMPION_RENTAL_90001")));
    let writes = Arc::new(writes);
    let stop_writes = Arc::clone(&writes);
    let progress = move |event: LootProgress| {
        if event.state == "completed" {
            stop_writes.stop_loot_batch("batch-10");
        }
    };
    let specs = [
        disenchant_spec("CHAMPION_RENTAL_90001", 1),
        disenchant_spec("CHAMPION_SKIN_RENTAL_90003", 1),
    ];
    let hash = current_plan_hash(transport.as_ref(), BatchKind::Disenchant, &specs).await;
    let result = writes
        .craft_loot_batch_with(
            transport.as_ref(),
            "batch-10",
            BatchKind::Disenchant,
            &specs,
            Some(&hash),
            &progress,
        )
        .await
        .expect("batch stops");
    assert!(result.stopped_early, "{result:?}");
    assert_eq!(result.state, "stopped");
    assert_eq!(result.items.len(), 1);
    assert_eq!(state.lock().unwrap().post_calls.len(), 1);
    let _ = std::fs::remove_dir_all(&paths.local);
}

#[tokio::test]
async fn reroll_batch_posts_one_craft_per_three_shards() {
    let (writes, _session, paths) = service("reroll_batch");
    let (transport, state) = FakeTransport::new();
    {
        let mut guard = state.lock().unwrap();
        // Three champion shard ids + three skin shard ids in the map; each has
        // a valid REROLL recipe for its family.
        let base_champion = guard.map["CHAMPION_RENTAL_90001"].clone();
        let base_recipe = guard.recipes["champion_rental_90001"].clone();
        let base_skin = guard.map["CHAMPION_SKIN_RENTAL_90003"].clone();
        let base_skin_recipe = guard.recipes["skin_rental_90003"].clone();
        for id in [
            "CHAMPION_RENTAL_90001",
            "CHAMPION_RENTAL_90002",
            "CHAMPION_RENTAL_90004",
        ] {
            let mut item = base_champion.clone();
            item["lootId"] = json!(id);
            item["lootName"] = json!(id);
            item["count"] = json!(1);
            guard.map[id] = item;
            let mut recipes = base_recipe.clone();
            for index in 0..3 {
                recipes[0]["slots"][index]["lootIds"] = json!([id]);
            }
            recipes[1]["slots"][0]["lootIds"] = json!([id]);
            recipes[2]["slots"][0]["lootIds"] = json!([id]);
            guard.recipes[id] = recipes;
        }
        for id in [
            "CHAMPION_SKIN_RENTAL_90003",
            "CHAMPION_SKIN_RENTAL_90005",
            "CHAMPION_SKIN_RENTAL_90006",
        ] {
            let mut item = base_skin.clone();
            item["lootId"] = json!(id);
            item["lootName"] = json!(id);
            item["count"] = json!(1);
            guard.map[id] = item;
            let mut recipes = base_skin_recipe.clone();
            for entry in recipes.as_array_mut().unwrap() {
                if entry["type"] == "REROLL" {
                    for index in 0..3 {
                        entry["slots"][index]["lootIds"] = json!([id]);
                    }
                }
                if entry["type"] == "DISENCHANT" {
                    entry["slots"][0]["lootIds"] = json!([id]);
                }
                if entry["type"] == "UPGRADE" {
                    entry["slots"][0]["lootIds"] = json!([id]);
                }
            }
            guard.recipes[id] = recipes;
        }
        // Two reroll craft responses: each removes its three shards.
        guard.posts.push_back(Ok(json!({
            "added": [
                {"deltaCount": 1, "playerLoot": {"lootId": "CHAMPION_236", "lootName": "CHAMPION_236"}}
            ],
            "removed": [
                {"deltaCount": 1, "playerLoot": {"lootId": "CHAMPION_RENTAL_90001"}},
                {"deltaCount": 1, "playerLoot": {"lootId": "CHAMPION_RENTAL_90002"}},
                {"deltaCount": 1, "playerLoot": {"lootId": "CHAMPION_RENTAL_90004"}}
            ],
            "redeemed": []
        })));
        guard.posts.push_back(Ok(json!({
            "added": [],
            "removed": [
                {"deltaCount": 1, "playerLoot": {"lootId": "CHAMPION_SKIN_RENTAL_90003"}},
                {"deltaCount": 1, "playerLoot": {"lootId": "CHAMPION_SKIN_RENTAL_90005"}},
                {"deltaCount": 1, "playerLoot": {"lootId": "CHAMPION_SKIN_RENTAL_90006"}}
            ],
            "redeemed": []
        })));
    }
    let specs = [
        disenchant_spec("CHAMPION_RENTAL_90001", 1),
        disenchant_spec("CHAMPION_RENTAL_90002", 1),
        disenchant_spec("CHAMPION_RENTAL_90004", 1),
        disenchant_spec("CHAMPION_SKIN_RENTAL_90003", 1),
        disenchant_spec("CHAMPION_SKIN_RENTAL_90005", 1),
        disenchant_spec("CHAMPION_SKIN_RENTAL_90006", 1),
    ];
    let plan = loot::plan_from_transport(transport.as_ref(), BatchKind::Reroll, &specs, &[])
        .await
        .expect("reroll plan");
    assert!(plan.can_execute, "{:?}", plan.rejected);
    assert_eq!(plan.items.len(), 2);
    let progress = |_event: LootProgress| {};
    let result = writes
        .craft_loot_batch_with(
            transport.as_ref(),
            "batch-reroll",
            BatchKind::Reroll,
            &specs,
            Some(&plan.plan_hash),
            &progress,
        )
        .await
        .expect("reroll batch runs");
    assert_eq!(result.state, "completed", "{result:?}");
    assert_eq!(
        result
            .items
            .iter()
            .filter(|item| item.state == "completed")
            .count(),
        2
    );
    // The random permanent returned by the first craft is reported as a reward.
    assert_eq!(result.items[0].rewards.len(), 1);
    assert_eq!(result.items[0].rewards[0].loot_name, "CHAMPION_236");
    assert_eq!(result.items[0].rewards[0].quantity, 1);
    assert!(result.items[1].rewards.is_empty());
    let state = state.lock().unwrap();
    assert_eq!(state.post_calls.len(), 2);
    assert_eq!(
        state.post_calls[0],
        (
            "/lol-loot/v1/recipes/CHAMPION_reroll/craft?repeat=1".to_string(),
            json!([
                "CHAMPION_RENTAL_90001",
                "CHAMPION_RENTAL_90002",
                "CHAMPION_RENTAL_90004"
            ])
        )
    );
    assert_eq!(
        state.post_calls[1].0,
        "/lol-loot/v1/recipes/SKIN_reroll/craft?repeat=1"
    );
    // Every member's quarantine was cleared after confirmation.
    let quarantine = std::fs::read_to_string(paths.state.join("loot-quarantine.json")).unwrap();
    assert_eq!(quarantine.trim(), "{}");
    let _ = std::fs::remove_dir_all(&paths.local);
}

#[tokio::test]
async fn reroll_owner_only_specs_are_rejected_before_any_post() {
    // Regression: sending only the group owners (one spec per craft instead of
    // three shards) made the batch length not a multiple of three and the
    // backend rejected it with LOOT_INVALID_ITEM before any POST.
    let (writes, _session, paths) = service("reroll-owner-only");
    let (transport, state) = FakeTransport::new();
    let progress = |_event: LootProgress| {};
    let rejected = writes
        .craft_loot_batch_with(
            transport.as_ref(),
            "batch-owner-only",
            BatchKind::Reroll,
            &[
                disenchant_spec("CHAMPION_RENTAL_90001", 1),
                disenchant_spec("CHAMPION_RENTAL_90002", 1),
            ],
            None,
            &progress,
        )
        .await;
    match rejected {
        Err(CoreError::Loot(code, _)) => assert_eq!(code, LOOT_INVALID_ITEM),
        other => panic!("expected invalid-item rejection, got {other:?}"),
    }
    assert!(state.lock().unwrap().post_calls.is_empty());
    let _ = std::fs::remove_dir_all(&paths.local);
}

#[tokio::test]
async fn missing_plan_hash_is_rejected_before_any_post() {
    let (writes, _session, paths) = service("missing-hash");
    let (transport, state) = FakeTransport::new();
    let progress = |_event: LootProgress| {};
    let rejected = writes
        .craft_loot_batch_with(
            transport.as_ref(),
            "batch-11",
            BatchKind::Disenchant,
            &[disenchant_spec("CHAMPION_RENTAL_90001", 1)],
            None,
            &progress,
        )
        .await;
    match rejected {
        Err(CoreError::Loot(code, _)) => assert_eq!(code, LOOT_STALE_PREVIEW),
        other => panic!("expected stale preview rejection, got {other:?}"),
    }
    assert!(state.lock().unwrap().post_calls.is_empty());
    let _ = std::fs::remove_dir_all(&paths.local);
}
