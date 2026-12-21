use base64::Engine;
use serde_json::{json, Value};

use seraphine_domain::catalog::CatalogBuilder;

use crate::error::CoreError;
use crate::paths::AppPaths;
use crate::session::SessionManager;

const MAX_ASSET_BYTES: usize = 4 * 1024 * 1024;

/// One catalog endpoint together with the snapshot sections it feeds.
///
/// Only the champion roster and the summoner spells are required for the
/// pickers and for OP.GG name resolution. The remaining endpoints are
/// optional: when the client cannot serve one (older builds, mode-specific
/// data, transient startup errors) the refresh keeps the previous section
/// instead of discarding the whole catalog.
struct CatalogEndpoint {
    path: &'static str,
    required: bool,
    sections: &'static [&'static str],
    apply: fn(&mut CatalogBuilder, Value),
}

fn catalog_endpoints() -> [CatalogEndpoint; 8] {
    [
        CatalogEndpoint {
            path: "/lol-game-data/assets/v1/items.json",
            required: false,
            sections: &["items"],
            apply: |builder, value| builder.add_items(value),
        },
        CatalogEndpoint {
            path: "/lol-game-data/assets/v1/summoner-spells.json",
            required: true,
            sections: &["summonerSpells"],
            apply: |builder, value| builder.add_spells(value),
        },
        CatalogEndpoint {
            path: "/lol-game-data/assets/v1/perks.json",
            required: false,
            sections: &["runes"],
            apply: |builder, value| builder.add_runes(value),
        },
        CatalogEndpoint {
            path: "/lol-game-queues/v1/queues",
            required: false,
            sections: &["queues"],
            apply: |builder, value| builder.add_queues(value),
        },
        CatalogEndpoint {
            path: "/lol-game-data/assets/v1/champion-summary.json",
            required: true,
            sections: &["champs", "champAliases"],
            apply: |builder, value| builder.add_champions(value),
        },
        CatalogEndpoint {
            path: "/lol-game-data/assets/v1/skins.json",
            required: false,
            sections: &["championSkins", "skinAugments"],
            apply: |builder, value| builder.add_skins(value),
        },
        CatalogEndpoint {
            path: "/lol-game-data/assets/v1/perkstyles.json",
            required: false,
            sections: &["perks"],
            apply: |builder, value| builder.add_perks(value),
        },
        CatalogEndpoint {
            path: "/lol-game-data/assets/v1/cherry-augments.json",
            required: false,
            sections: &["cherryAugments"],
            apply: |builder, value| builder.add_augments(value),
        },
    ]
}

/// Read-only view of the catalog snapshot produced by the sidecar.
#[derive(Clone, Debug)]
pub struct Catalog {
    snapshot: Value,
}

impl Catalog {
    pub fn empty() -> Self {
        Self {
            snapshot: Value::Object(Default::default()),
        }
    }

    #[cfg(test)]
    pub(crate) fn from_snapshot(snapshot: Value) -> Self {
        Self { snapshot }
    }

    pub fn load(paths: &AppPaths) -> Self {
        for path in [
            paths.state.join("catalog.json"),
            paths.catalog.join("catalog.json"),
        ] {
            if let Ok(bytes) = std::fs::read(path) {
                if bytes.len() <= 64 * 1024 * 1024 {
                    if let Ok(snapshot) = serde_json::from_slice::<Value>(&bytes) {
                        return Self { snapshot };
                    }
                }
            }
        }
        Self::empty()
    }

    /// Rebuilds the catalog from the connected client and stores it in the
    /// app state directory so item/rune icons follow the current game version.
    ///
    /// Optional endpoints degrade to the previously stored section; the refresh
    /// only fails when the champion roster or the summoner spells are missing.
    pub async fn refresh(session: &SessionManager, paths: &AppPaths) -> Result<Self, CoreError> {
        let previous = Self::load(paths);
        let snapshot = build_snapshot(&previous.snapshot, |path| session.lcu_get(path)).await?;
        let payload = serde_json::to_vec(&snapshot).map_err(CoreError::json)?;
        std::fs::create_dir_all(&paths.state).map_err(CoreError::io)?;
        let destination = paths.state.join("catalog.json");
        let temporary = destination.with_extension("json.tmp");
        std::fs::write(&temporary, &payload).map_err(CoreError::io)?;
        seraphine_platform::atomic_replace_file(&temporary, &destination).map_err(CoreError::io)?;
        Ok(Self { snapshot })
    }

    pub fn champion_name(&self, id: u64) -> Option<&str> {
        self.snapshot
            .get("champs")
            .and_then(|champs| champs.get(id.to_string()))
            .and_then(Value::as_str)
    }

    pub fn champion_id_by_alias(&self, alias: &str) -> Option<u64> {
        let key = alias.to_ascii_lowercase();
        self.snapshot
            .get("champAliases")
            .and_then(|aliases| aliases.get(key))
            .and_then(Value::as_u64)
    }

    pub fn augment_name(&self, id: u64) -> Option<&str> {
        self.snapshot
            .get("cherryAugments")
            .and_then(|augments| augments.get(id.to_string()))
            .and_then(|augment| augment.get("nameTRA"))
            .and_then(Value::as_str)
    }

    pub fn asset_path(&self, kind: &str, id: u64) -> Option<&str> {
        match kind {
            "item" => self.entry_path("items", id, "iconPath"),
            "spell" => self.entry_path("summonerSpells", id, "iconPath"),
            "augment" => self.entry_path("cherryAugments", id, "augmentSmallIconPath"),
            "rune" => self.entry_path("runes", id, "icon").or_else(|| {
                self.snapshot
                    .get("perks")
                    .and_then(|perks| perks.get("styles"))
                    .and_then(Value::as_array)
                    .and_then(|styles| {
                        styles
                            .iter()
                            .find(|style| style.get("id").and_then(Value::as_u64) == Some(id))
                    })
                    .and_then(|style| style.get("iconPath"))
                    .and_then(Value::as_str)
            }),
            _ => None,
        }
    }

    fn entry_path(&self, section: &str, id: u64, key: &str) -> Option<&str> {
        self.snapshot
            .get(section)
            .and_then(|entries| entries.get(id.to_string()))
            .and_then(|entry| entry.get(key))
            .and_then(Value::as_str)
    }

    pub fn queue_name(&self, id: u64) -> Option<&str> {
        self.snapshot
            .get("queues")
            .and_then(|queues| queues.get(id.to_string()))
            .and_then(|queue| queue.get("name"))
            .and_then(Value::as_str)
    }

    pub fn snapshot(&self) -> &Value {
        &self.snapshot
    }

    /// Subset the web view needs for names and icons.
    pub fn champion_skins(&self, champion: &str) -> Value {
        self.snapshot
            .get("championSkins")
            .and_then(|skins| skins.get(champion))
            .cloned()
            .unwrap_or_else(|| json!({}))
    }

    pub fn web_snapshot(&self) -> Value {
        let section = |key: &str| self.snapshot.get(key).cloned().unwrap_or(json!({}));
        json!({
            "champions": section("champs"),
            "items": section("items"),
            "spells": web_spells(&self.snapshot),
            "runes": section("runes"),
            "queues": section("queues"),
            "augments": section("cherryAugments"),
            "champAliases": section("champAliases"),
        })
    }
}

/// Fetches every endpoint and assembles a snapshot.
///
/// Required endpoints must answer; optional ones fall back to the section of
/// `previous`, so a client that is still loading (or lacks a mode-specific
/// asset) cannot wipe the pickers.
async fn build_snapshot<F, Fut>(previous: &Value, mut fetch: F) -> Result<Value, CoreError>
where
    F: FnMut(&'static str) -> Fut,
    Fut: std::future::Future<Output = Result<Value, CoreError>>,
{
    let mut builder = CatalogBuilder::default();
    let mut applied = Vec::new();
    let mut reused = Vec::new();
    for endpoint in catalog_endpoints() {
        match fetch(endpoint.path).await {
            Ok(value) => {
                (endpoint.apply)(&mut builder, value);
                applied.push(endpoint);
            }
            Err(error) if endpoint.required => {
                log::warn!("catalog endpoint failed: {}: {error}", endpoint.path);
                return Err(CoreError::Lcu(format!("{}: {error}", endpoint.path)));
            }
            Err(error) => {
                log::warn!("catalog endpoint skipped: {}: {error}", endpoint.path);
                reused.extend_from_slice(endpoint.sections);
            }
        }
    }
    let mut snapshot = builder.build();
    let roster_ready = snapshot
        .get("champs")
        .and_then(Value::as_object)
        .is_some_and(|champs| !champs.is_empty());
    if !roster_ready {
        log::warn!("catalog champion roster is empty");
        return Err(CoreError::InvalidState(
            "catalog champion roster is empty".into(),
        ));
    }
    // The LCU can answer with 204/empty bodies; a required endpoint that parses
    // to nothing must not be stored, otherwise the spell picker stays empty and
    // the retry loop stops.
    if is_empty_section(snapshot.get("summonerSpells").unwrap_or(&Value::Null)) {
        log::warn!("catalog summoner spells are empty");
        return Err(CoreError::InvalidState(
            "catalog summoner spells are empty".into(),
        ));
    }
    if is_empty_section(&web_spells(&snapshot)) {
        log::warn!("catalog summoner spell whitelist is empty");
        return Err(CoreError::InvalidState(
            "catalog summoner spell whitelist is empty".into(),
        ));
    }
    // Optional endpoints that answered with an empty payload must not wipe the
    // section they feed; fall back to the previously stored data instead.
    for endpoint in applied {
        if endpoint.required {
            continue;
        }
        let empty = endpoint
            .sections
            .iter()
            .all(|section| is_empty_section(snapshot.get(*section).unwrap_or(&Value::Null)));
        if empty {
            log::warn!("catalog endpoint returned empty: {}", endpoint.path);
            reused.extend_from_slice(endpoint.sections);
        }
    }
    if let Some(sections) = snapshot.as_object_mut() {
        for section in reused {
            if let Some(previous) = previous
                .get(section)
                .filter(|value| !is_empty_section(value))
            {
                sections.insert(section.to_string(), previous.clone());
            }
        }
    }
    Ok(snapshot)
}

fn is_empty_section(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Array(items) => items.is_empty(),
        Value::Object(map) => map.is_empty(),
        Value::String(text) => text.is_empty(),
        _ => false,
    }
}

/// Summoner spells offered by the picker, matching the legacy whitelist.
/// The client also returns Classic (Jade) and mode-specific variants
/// (Poro King, Arena) that must not appear.
const WEB_SUMMONER_SPELLS: [&str; 12] = [
    "1", "3", "4", "6", "7", "11", "12", "13", "14", "21", "32", "54",
];

fn web_spells(snapshot: &Value) -> Value {
    let Some(spells) = snapshot.get("summonerSpells").and_then(Value::as_object) else {
        return json!({});
    };
    Value::Object(
        spells
            .iter()
            .filter(|(id, _)| WEB_SUMMONER_SPELLS.contains(&id.as_str()))
            .map(|(id, value)| (id.clone(), value.clone()))
            .collect(),
    )
}

/// Encodes bytes as a data URL for the web view.
pub fn data_url(mime: &str, bytes: &[u8]) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    format!("data:{mime};base64,{encoded}")
}

/// Validates an asset path before it is handed to `LcuClient::get_bytes`.
///
/// Only the two read-only asset roots are accepted. The path must be plain:
/// no traversal segments, encoded separators, backslashes, duplicate slashes,
/// queries, fragments or control characters, and the leaf must be an image.
/// The loot module reuses this policy for the icon paths it publishes.
pub fn asset_path_allowed(path: &str) -> bool {
    // Single shared policy with the loot icon validator so the whitelist
    // cannot drift between the two read paths.
    crate::loot::normalize_loot_asset_path(path).is_some()
}

/// Fetches an LCU asset and returns it as a data URL for the web view.
pub async fn asset_data_url(session: &SessionManager, path: &str) -> Result<String, CoreError> {
    if !asset_path_allowed(path) {
        return Err(CoreError::InvalidParams(
            "asset path is outside the game data root".into(),
        ));
    }
    let lcu = session.lcu().await.ok_or(CoreError::NotConnected)?;
    let bytes = lcu
        .get_bytes(path, MAX_ASSET_BYTES)
        .await
        .map_err(|error| CoreError::Lcu(error.to_string()))?;
    if bytes.is_empty() {
        return Err(CoreError::Lcu(format!("empty asset body for {path}")));
    }
    let mime = if path.ends_with(".jpg") || path.ends_with(".jpeg") {
        "image/jpeg"
    } else if path.ends_with(".webp") {
        "image/webp"
    } else {
        "image/png"
    };
    Ok(data_url(mime, &bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHAMPIONS: &str = "/lol-game-data/assets/v1/champion-summary.json";
    const SPELLS: &str = "/lol-game-data/assets/v1/summoner-spells.json";

    fn champions() -> Value {
        json!([{ "id": 202, "name": "Jhin", "alias": "Jhin" }])
    }

    fn spells() -> Value {
        json!([
            { "id": 4, "name": "Flash", "iconPath": "/spells/4.png" },
            { "id": 11, "name": "Smite", "iconPath": "/spells/11.png" },
            { "id": 54, "name": "Placeholder", "iconPath": "/spells/54.png" },
            { "id": 74, "name": "Classic", "iconPath": "/spells/74.png" },
            { "id": 777, "name": "Respawn", "iconPath": "/spells/777.png" }
        ])
    }

    #[tokio::test]
    async fn optional_endpoint_failures_keep_the_core_catalog() {
        let previous = Value::Object(Default::default());
        let snapshot = build_snapshot(&previous, |path| async move {
            match path {
                CHAMPIONS => Ok(champions()),
                SPELLS => Ok(spells()),
                _ => Err(CoreError::Lcu("HTTP 404 Not Found".into())),
            }
        })
        .await
        .expect("optional endpoint failures must not abort the refresh");

        assert_eq!(snapshot["champs"]["202"], "Jhin");
        assert!(snapshot["summonerSpells"].get("4").is_some());
        assert!(snapshot["items"]
            .as_object()
            .is_some_and(|items| items.is_empty()));
    }

    #[tokio::test]
    async fn optional_failure_reuses_the_previous_section() {
        let previous = json!({
            "champs": { "1": "Annie" },
            "items": { "1001": { "iconPath": "/old/1001.png" } },
            "cherryAugments": { "1": { "nameTRA": "Old Augment" } }
        });
        let snapshot = build_snapshot(&previous, |path| async move {
            match path {
                CHAMPIONS => Ok(champions()),
                SPELLS => Ok(spells()),
                "/lol-game-data/assets/v1/items.json"
                | "/lol-game-data/assets/v1/cherry-augments.json" => {
                    Err(CoreError::Lcu("HTTP 500".into()))
                }
                _ => Ok(json!([])),
            }
        })
        .await
        .expect("optional failures must not abort the refresh");

        assert_eq!(snapshot["items"]["1001"]["iconPath"], "/old/1001.png");
        assert_eq!(snapshot["cherryAugments"]["1"]["nameTRA"], "Old Augment");
        assert_eq!(snapshot["champs"]["202"], "Jhin");
        assert!(
            snapshot["champs"].get("1").is_none(),
            "the refreshed roster replaces the previous roster"
        );
    }

    #[tokio::test]
    async fn missing_champion_roster_aborts_the_refresh() {
        let previous = Value::Object(Default::default());
        let result = build_snapshot(&previous, |path| async move {
            match path {
                CHAMPIONS => Err(CoreError::Lcu("HTTP 404 Not Found".into())),
                _ => Ok(json!([])),
            }
        })
        .await;
        let error = result.expect_err("the champion roster is required");
        assert!(error.to_string().contains("champion-summary"));
    }

    #[tokio::test]
    async fn empty_champion_roster_is_not_stored() {
        let previous = Value::Object(Default::default());
        let result = build_snapshot(&previous, |path| async move {
            match path {
                CHAMPIONS => Ok(json!([])),
                SPELLS => Ok(spells()),
                _ => Ok(json!([])),
            }
        })
        .await;
        let error = result.expect_err("an empty roster must not replace the catalog");
        assert!(error.to_string().contains("empty"));
    }

    #[tokio::test]
    async fn empty_spells_is_not_stored() {
        let previous = json!({
            "champs": { "1": "Annie" },
            "summonerSpells": { "4": { "name": "Flash" } }
        });
        for response in [json!([]), Value::Null] {
            let result = build_snapshot(&previous, |path| {
                let response = response.clone();
                async move {
                    match path {
                        CHAMPIONS => Ok(champions()),
                        SPELLS => Ok(response),
                        _ => Ok(json!([])),
                    }
                }
            })
            .await;
            let error = result.expect_err(
                "empty summoner spells must abort instead of reusing the previous section",
            );
            assert!(error.to_string().contains("summoner spell"));
        }
    }

    #[tokio::test]
    async fn spells_outside_the_picker_whitelist_are_not_stored() {
        let result = build_snapshot(&Value::Object(Default::default()), |path| async move {
            match path {
                CHAMPIONS => Ok(champions()),
                SPELLS => Ok(json!([
                    { "id": 74, "name": "Classic" },
                    { "id": 777, "name": "Respawn" },
                    { "id": 2202, "name": "Arena" },
                    { "id": 2203, "name": "Other" }
                ])),
                _ => Ok(json!([])),
            }
        })
        .await;
        let error = result.expect_err("an empty picker whitelist must abort the refresh");
        assert!(error.to_string().contains("whitelist"));
    }

    #[tokio::test]
    async fn empty_optional_payloads_keep_the_previous_section() {
        let previous = json!({
            "items": { "1001": { "iconPath": "/old/1001.png" } },
            "queues": { "420": { "name": "单双排" } },
            "cherryAugments": { "1": { "nameTRA": "旧强化" } }
        });
        for empty in [json!([]), json!({}), Value::Null] {
            let snapshot = build_snapshot(&previous, |path| {
                let empty = empty.clone();
                async move {
                    match path {
                        CHAMPIONS => Ok(champions()),
                        SPELLS => Ok(spells()),
                        "/lol-game-data/assets/v1/items.json"
                        | "/lol-game-queues/v1/queues"
                        | "/lol-game-data/assets/v1/cherry-augments.json" => Ok(empty),
                        _ => Ok(json!([])),
                    }
                }
            })
            .await
            .expect("empty optional payloads must not abort the refresh");

            assert_eq!(snapshot["items"]["1001"]["iconPath"], "/old/1001.png");
            assert_eq!(snapshot["queues"]["420"]["name"], "单双排");
            assert_eq!(snapshot["cherryAugments"]["1"]["nameTRA"], "旧强化");
        }
    }

    #[test]
    fn web_snapshot_excludes_classic_and_mode_spells() {
        let catalog = Catalog {
            snapshot: json!({
                "summonerSpells": {
                    "4": { "name": "闪现" },
                    "32": { "name": "标记" },
                    "54": { "name": "占位" },
                    "74": { "name": "闪现" },
                    "777": { "name": "重生" },
                    "2202": { "name": "闪现" }
                }
            }),
        };
        let spells = catalog.web_snapshot()["spells"]
            .as_object()
            .cloned()
            .unwrap_or_default();
        assert!(spells.contains_key("4"));
        assert!(spells.contains_key("32"));
        assert!(spells.contains_key("54"));
        assert!(!spells.contains_key("74"));
        assert!(!spells.contains_key("777"));
        assert!(!spells.contains_key("2202"));
    }
}
