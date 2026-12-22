//! Loot read overview, batch quarantines and audit helpers used by the Tauri
//! commands. The write path lives in `writes.rs` (`craft_loot_batch`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use crate::error::CoreError;
use crate::loot::{
    self, build_item_view, fetch_map, fetch_recipes, read_enabled, read_phase, LootItemView,
    LootOverview, LootWallet, LOOT_BLOCKED_PHASE,
};
use crate::session::SessionManager;

/// Builds the loot overview from the live client: the loot map plus the
/// normalized phase. A blocked or unreadable phase does not fail the read; the
/// page shows the warning and the write path re-checks the phase itself.
pub async fn overview(session: &SessionManager) -> Result<LootOverview, CoreError> {
    let map = fetch_map(session).await?;
    let wallet = LootWallet::from_map(&map);
    let mut items = Vec::with_capacity(map.len());
    for raw in map.values() {
        if let Some(view) = build_item_view(raw) {
            items.push(view);
        }
    }
    items.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| type_rank(&a.loot_type).cmp(&type_rank(&b.loot_type)))
            .then_with(|| a.loot_id.cmp(&b.loot_id))
    });
    let mut warnings = Vec::new();
    let phase = match read_phase(session).await {
        Ok(phase) => phase,
        Err(error) => {
            warnings.push(format!("无法读取对局阶段：{error}"));
            None
        }
    };
    let enabled = match read_enabled(session).await {
        Ok(enabled) => enabled,
        Err(error) => {
            warnings.push(format!("无法读取战利品启用状态：{error}"));
            true
        }
    };
    Ok(LootOverview {
        items,
        wallet,
        warnings,
        connected: true,
        enabled,
        phase,
        quarantined: Vec::new(),
    })
}

fn type_rank(loot_type: &str) -> u8 {
    match loot_type {
        "CURRENCY" => 0,
        "MATERIAL" => 1,
        "CHEST" => 2,
        "CHAMPION_RENTAL" | "SKIN_RENTAL" | "WARDSKIN_RENTAL" | "EMOTE_RENTAL"
        | "STATSTONE_SHARD" => 3,
        _ => 4,
    }
}

/// Loads the loot map and the recipes for every given loot id, returning both
/// so the planner can be used without any further I/O.
pub async fn snapshot_with_recipes(
    session: &SessionManager,
    loot_ids: &[String],
) -> Result<(serde_json::Map<String, Value>, HashMap<String, Vec<Value>>), CoreError> {
    let map = fetch_map(session).await?;
    let mut recipes = HashMap::new();
    let mut seen = HashSet::new();
    for loot_id in loot_ids {
        if !seen.insert(loot_id.as_str()) {
            continue;
        }
        let list = fetch_recipes(session, loot_id).await?;
        recipes.insert(loot_id.clone(), list);
    }
    Ok((map, recipes))
}

/// Finds the displayed item view for a loot id in a map snapshot.
pub fn item_in_map(map: &serde_json::Map<String, Value>, loot_id: &str) -> Option<LootItemView> {
    map.get(loot_id).and_then(build_item_view)
}

/// Persisted per-lootId quarantine store. Written atomically like the write
/// guards so an interrupted write cannot leave a half file.
#[derive(Default, Clone)]
pub struct QuarantineStore {
    path: PathBuf,
}

impl QuarantineStore {
    pub fn new(state_dir: &std::path::Path) -> Self {
        Self {
            path: state_dir.join("loot-quarantine.json"),
        }
    }

    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    /// Loads quarantine records. A missing file is an empty map; an
    /// unreadable or corrupt file is an error so callers fail closed instead
    /// of silently lifting every quarantine.
    pub fn load(&self) -> Result<HashMap<String, loot::LootQuarantine>, String> {
        match std::fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice::<HashMap<String, loot::LootQuarantine>>(&bytes)
                .map_err(|error| format!("quarantine store is corrupt: {error}")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(HashMap::new()),
            Err(error) => Err(format!("quarantine store is unreadable: {error}")),
        }
    }

    pub fn save(&self, records: &HashMap<String, loot::LootQuarantine>) -> Result<(), CoreError> {
        let payload = serde_json::to_vec_pretty(records).map_err(CoreError::json)?;
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(CoreError::io)?;
        }
        let temporary = self.path.with_extension("json.tmp");
        std::fs::write(&temporary, payload).map_err(CoreError::io)?;
        seraphine_platform::atomic_replace_file(&temporary, &self.path).map_err(CoreError::io)
    }
}

/// Reconciles one quarantine record against a fresh map snapshot.
///
/// * The map changed in the expected direction (readback inequality or simply
///   a different count for the shuffled item/currency) — the craft took
///   effect: return `Reconciled` (clear + Completed).
/// * TTL elapsed AND the latest inventory is unchanged from `count_before`:
///   return `Expired` (lift the block).
/// * Otherwise keep the quarantine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuarantineOutcome {
    Reconciled,
    Expired,
    Keep,
}

pub fn reconcile_quarantine(
    record: &loot::LootQuarantine,
    map: &serde_json::Map<String, Value>,
    now: i64,
) -> QuarantineOutcome {
    let count_now = map
        .get(&record.loot_id)
        .and_then(|item| item.get("count"))
        .and_then(Value::as_u64);
    let count_before = record.count_before;
    let repeat = record.repeat.max(1) as u64;
    // Expected direction only: the loot item must have decreased by at least
    // the planned consumption (a missing entry counts as 0), and the produced
    // currency/tracked item must have increased by at least the expected
    // amount. Any unrelated change (e.g. a new shard of the same lootId from
    // a chest) must not clear the quarantine.
    let consumed = count_before.saturating_sub(count_now.unwrap_or(0))
        >= record
            .consume
            .iter()
            .find(|entry| entry.loot_name == record.loot_id)
            .map(|entry| entry.quantity.saturating_mul(repeat))
            .unwrap_or(1);
    if consumed {
        let mut produced_ok = true;
        for entry in &record.produce {
            let expected = entry.quantity.saturating_mul(repeat);
            if entry.loot_name.starts_with("CURRENCY_") {
                let before = record.wallet_before.balance(&entry.loot_name);
                let after = map
                    .get(&entry.loot_name)
                    .and_then(|item| item.get("count"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                if after < before.saturating_add(expected) {
                    produced_ok = false;
                    break;
                }
            }
        }
        if produced_ok {
            return QuarantineOutcome::Reconciled;
        }
    }
    // TTL only lifts the quarantine when the shard itself did not move from
    // its pre-craft count; any movement in either direction keeps it until
    // the operator inspects, except the expected direction handled above.
    if count_now.unwrap_or(0) == count_before
        && now.saturating_sub(record.created_at) >= loot::QUARANTINE_TTL_SECONDS
    {
        return QuarantineOutcome::Expired;
    }
    QuarantineOutcome::Keep
}

/// A compact JSON line appended to the local audit log.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LootAuditEntry {
    pub at: i64,
    pub batch_id: String,
    pub loot_id: String,
    pub recipe: String,
    pub repeat: u32,
    pub count_before: u64,
    pub count_after: Option<u64>,
    pub state: String,
    pub detail: String,
}

/// Append-only JSONL audit log with a size cap; when the cap is exceeded the
/// current file rotates to `.1` and a new file starts.
pub struct LootAuditLog {
    path: PathBuf,
    max_bytes: u64,
}

impl LootAuditLog {
    pub fn new(state_dir: &std::path::Path) -> Self {
        Self {
            path: state_dir.join("loot-audit.jsonl"),
            max_bytes: 2 * 1024 * 1024,
        }
    }

    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    pub fn append(&self, entry: &LootAuditEntry) {
        let Ok(mut line) = serde_json::to_string(entry) else {
            return;
        };
        line.push('\n');
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(metadata) = std::fs::metadata(&self.path) {
            if metadata.len() + line.len() as u64 > self.max_bytes {
                let rotated = self.path.with_extension("jsonl.1");
                let _ = std::fs::rename(&self.path, &rotated);
            }
        }
        use std::io::Write;
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        {
            let _ = file.write_all(line.as_bytes());
        }
    }
}

/// Best-effort loot-aware block: reads `/lol-loot/v1/enabled` once and returns
/// whether the client is in a phase where crafting is unsafe.
pub async fn phase_block_reason(session: &SessionManager) -> Option<String> {
    match read_phase(session).await {
        Ok(_) => None,
        Err(error) => Some(match error {
            CoreError::Loot(_, detail) => detail,
            other => format!("{other}"),
        }),
    }
}

/// Convenience: checks whether the client reports a phase allow-list error
/// code (used by tests and the command layer).
pub fn is_blocked_phase(error: &CoreError) -> bool {
    matches!(error, CoreError::Loot(code, _) if code == LOOT_BLOCKED_PHASE)
}

/// Public helper for merging `ConsumeView` lists by loot name (tests use it).
pub fn merge_views(entries: &[loot::ConsumeView]) -> Vec<loot::ConsumeView> {
    let mut out: Vec<loot::ConsumeView> = Vec::new();
    for entry in entries {
        if let Some(existing) = out
            .iter_mut()
            .find(|item| item.loot_name == entry.loot_name)
        {
            existing.quantity = existing.quantity.saturating_add(entry.quantity);
        } else {
            out.push(entry.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn record() -> loot::LootQuarantine {
        loot::LootQuarantine {
            loot_id: "CHAMPION_RENTAL_90001".into(),
            recipe_name: "CHAMPION_RENTAL_disenchant".into(),
            kind: "disenchant".into(),
            count_before: 1,
            repeat: 1,
            consume: vec![loot::ConsumeView {
                loot_name: "CHAMPION_RENTAL_90001".into(),
                quantity: 1,
            }],
            produce: vec![loot::ConsumeView {
                loot_name: "CURRENCY_champion".into(),
                quantity: 960,
            }],
            wallet_before: loot::LootWallet {
                champion: 12000,
                cosmetic: 500,
                mythic: 0,
                key: 0,
            },
            plan_hash: "hash".into(),
            operation_id: "loot:b:abc".into(),
            created_at: 1000,
        }
    }

    #[test]
    fn reconcile_clears_when_inventory_moved_in_expected_direction() {
        // Shard consumed (1 -> 0) and essence produced (12000 -> 12960).
        let mut map = serde_json::Map::new();
        map.insert("CHAMPION_RENTAL_90001".into(), json!({"count": 0}));
        map.insert("CURRENCY_champion".into(), json!({"count": 12960}));
        assert_eq!(
            reconcile_quarantine(&record(), &map, 1001),
            QuarantineOutcome::Reconciled
        );
    }

    #[test]
    fn reconcile_keeps_on_unexpected_or_unrelated_count_change() {
        // Same shard count and no essence gain (e.g. a new shard from a chest
        // would be an increase; an unrelated change must not clear it).
        let mut map = serde_json::Map::new();
        map.insert("CHAMPION_RENTAL_90001".into(), json!({"count": 2}));
        map.insert("CURRENCY_champion".into(), json!({"count": 12000}));
        assert_eq!(
            reconcile_quarantine(&record(), &map, 1001),
            QuarantineOutcome::Keep
        );
        // Consumed but essence missing -> not reconciled.
        let mut map = serde_json::Map::new();
        map.insert("CHAMPION_RENTAL_90001".into(), json!({"count": 0}));
        map.insert("CURRENCY_champion".into(), json!({"count": 12000}));
        assert_eq!(
            reconcile_quarantine(&record(), &map, 1001),
            QuarantineOutcome::Keep
        );
    }

    #[test]
    fn reconcile_keeps_until_ttl_when_inventory_unchanged() {
        let mut map = serde_json::Map::new();
        map.insert("CHAMPION_RENTAL_90001".into(), json!({"count": 1}));
        assert_eq!(
            reconcile_quarantine(&record(), &map, 1100),
            QuarantineOutcome::Keep
        );
        assert_eq!(
            reconcile_quarantine(&record(), &map, 1000 + loot::QUARANTINE_TTL_SECONDS),
            QuarantineOutcome::Expired
        );
    }

    #[test]
    fn merge_views_sums_quantities() {
        let merged = merge_views(&[
            loot::ConsumeView {
                loot_name: "A".into(),
                quantity: 1,
            },
            loot::ConsumeView {
                loot_name: "A".into(),
                quantity: 2,
            },
            loot::ConsumeView {
                loot_name: "B".into(),
                quantity: 3,
            },
        ]);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].quantity, 3);
    }
}
