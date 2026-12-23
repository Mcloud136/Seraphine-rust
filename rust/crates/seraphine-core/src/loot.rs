//! LCU loot read models, recipe validation and craft batch planning.
//!
//! The player loot map (`/lol-loot/v1/player-loot-map`) is the single source of
//! truth for item counts and currency balances. Recipes are fetched per loot
//! item; only two write profiles are accepted, both verified against a live
//! client:
//!
//! * **Profile D (disenchant)**: one slot holding the shard, `outputs` exactly
//!   `[(disenchantLootName, disenchantValue)]` from the player's loot entry.
//! * **Profile O (open)**: `type == OPEN`, singleOpen false, one slot holding
//!   the chest itself with quantity 1 and an optional second slot holding the
//!   generic hextech key (`MATERIAL_key`, quantity 1). Used for one-click
//!   chest opening.
//! * **Profile R (reroll)**: `type == REROLL`, whitelisted
//!   `CHAMPION_reroll` / `SKIN_reroll`, three slots of quantity 1; the craft
//!   body lists the three selected shard ids in slot order (three shards in,
//!   one random permanent out).
//!
//! Upgrades are deliberately not supported: the permanent-result UPGRADE
//! profile has been removed from both the planner and the batch engine.
//!
//! Everything in this module except `fetch_*` and `overview`/`recipes` is a
//! pure function so the write path can reuse the same validation.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::sync::Arc;

use crate::error::CoreError;
use crate::session::SessionManager;

pub const PLAYER_LOOT_MAP: &str = "/lol-loot/v1/player-loot-map";
pub const LOOT_ENABLED: &str = "/lol-loot/v1/enabled";
pub const GAMEFLOW_PHASE: &str = "/lol-gameflow/v1/gameflow-phase";

pub const LOOT_BUSY: &str = "LOOT_BUSY";
pub const LOOT_STALE_PREVIEW: &str = "LOOT_STALE_PREVIEW";
pub const LOOT_DISABLED: &str = "LOOT_DISABLED";
pub const LOOT_BLOCKED_PHASE: &str = "LOOT_BLOCKED_PHASE";
pub const LOOT_NOT_ALLOWED: &str = "LOOT_NOT_ALLOWED";
pub const LOOT_INSUFFICIENT: &str = "LOOT_INSUFFICIENT";
pub const LOOT_DUPLICATE_ITEM: &str = "LOOT_DUPLICATE_ITEM";
pub const LOOT_MIXED_BATCH: &str = "LOOT_MIXED_BATCH";
pub const LOOT_OUTCOME_UNKNOWN: &str = "LOOT_OUTCOME_UNKNOWN";
pub const LOOT_BATCH_TOO_LARGE: &str = "LOOT_BATCH_TOO_LARGE";
pub const LOOT_INVALID_ITEM: &str = "LOOT_INVALID_ITEM";
pub const LOOT_STALE_STATE: &str = "LOOT_STALE_STATE";

/// Upper bound for one craft batch (per plan revision 2).
pub const MAX_BATCH_ITEMS: usize = 50;
/// Upper bound for a single item repeat inside one batch.
pub const MAX_ITEM_REPEAT: u32 = 50;
/// High-risk threshold: orange essence items or total value >= 10_000.
pub const HIGH_RISK_VALUE: u64 = 10_000;
/// Seconds an Unknown quarantine may be cleared by TTL when the inventory no
/// longer matches the pre-craft snapshot.
pub const QUARANTINE_TTL_SECONDS: i64 = 300;

pub const ASSET_PREFIX_GAME_DATA: &str = "/lol-game-data/assets/";
pub const ASSET_PREFIX_LOOT_ICONS: &str = "/fe/lol-loot/assets/";

/// Reroll recipes confirmed against the live client: type REROLL, three slots
/// of quantity 1, outputs [].
const REROLL_RECIPE_NAMES: [&str; 2] = ["CHAMPION_reroll", "SKIN_reroll"];

/// Loot id of the generic hextech key consumed by two-slot OPEN recipes.
pub const OPEN_KEY_LOOT_ID: &str = "MATERIAL_key";
const ESSENCE_CURRENCY_CHAMPION: &str = "CURRENCY_champion";
const ESSENCE_CURRENCY_COSMETIC: &str = "CURRENCY_cosmetic";
const ESSENCE_CURRENCY_MYTHIC: &str = "CURRENCY_mythic";

/// Item types a disenchant request may touch. Permanent items (CHAMPION, SKIN,
/// EMOTE, WARDSKIN, SUMMONERICON, STATSTONE, COMPANION, ...) are never here,
/// even when the client fills their `disenchantRecipeName` fields.
const DISENCHANT_TYPES: [&str; 5] = [
    "CHAMPION_RENTAL",
    "SKIN_RENTAL",
    "WARDSKIN_RENTAL",
    "EMOTE_RENTAL",
    "STATSTONE_SHARD",
];

/// Tags that forbid disenchanting regardless of the client-provided fields.
const NO_DISENCHANT_TAGS: [&str; 5] = [
    "nodisenchant",
    "no_disenchant",
    "prestige",
    "noreroll",
    "no_reroll",
];

/// Game-flow phases in which a craft is accepted; everything else is blocked.
const ALLOWED_PHASES: [&str; 6] = [
    "Lobby",
    "Matchmaking",
    "ReadyCheck",
    "EndOfGame",
    "PreEndOfGame",
    "WaitingForStats",
];

/// Maximum loot map size accepted from the client.
const MAX_LOOT_ENTRIES: usize = 20_000;

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LootWallet {
    pub champion: u64,
    pub cosmetic: u64,
    pub mythic: u64,
    /// Hextech keys shown in the wallet strip instead of the phase card.
    #[serde(default)]
    pub key: u64,
}

impl LootWallet {
    pub fn from_map(map: &serde_json::Map<String, Value>) -> Self {
        let read = |key: &str| -> u64 {
            map.get(key)
                .and_then(|item| item.get("count"))
                .and_then(Value::as_u64)
                .unwrap_or(0)
        };
        Self {
            champion: read(ESSENCE_CURRENCY_CHAMPION),
            cosmetic: read(ESSENCE_CURRENCY_COSMETIC),
            mythic: read(ESSENCE_CURRENCY_MYTHIC),
            key: read("MATERIAL_key"),
        }
    }

    pub fn balance(&self, currency: &str) -> u64 {
        match currency {
            ESSENCE_CURRENCY_CHAMPION => self.champion,
            ESSENCE_CURRENCY_COSMETIC => self.cosmetic,
            ESSENCE_CURRENCY_MYTHIC => self.mythic,
            OPEN_KEY_LOOT_ID => self.key,
            _ => 0,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LootItemView {
    pub loot_id: String,
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub loot_type: String,
    pub display_category: String,
    pub count: u64,
    pub value: u64,
    pub rarity: String,
    pub tags: Vec<String>,
    pub redeemable_status: String,
    pub item_status: String,
    pub is_rental: bool,
    pub is_new: bool,
    pub tile_path: String,
    pub splash_path: String,
    /// Candidate icon paths the frontend tries in order. The live client
    /// reports currency/chest icons under `/fe/lol-loot/assets/loot_item_icons/`
    /// which its HTTP server does not serve (404); the equivalent game-data
    /// icon at `/lol-game-data/assets/ASSETS/Loot/<file>` is used instead when
    /// the client exposes it. Missing icons fall back to the placeholder.
    pub icon_paths: Vec<String>,
    pub disenchant_recipe_name: String,
    pub disenchant_loot_name: String,
    pub disenchant_value: u64,
    pub store_item_id: i64,
    pub expiry_time: i64,
    pub rental_seconds: i64,
    /// Disenchant profile (single-slot) can be built from the loot entry and
    /// will be confirmed against the live recipe during preview/execute.
    pub disenchant_eligible: bool,
    pub disenchant_reasons: Vec<String>,
    /// OPEN recipe detected during the overview read (single-slot chest).
    #[serde(default)]
    pub open_eligible: bool,
    #[serde(default)]
    pub open_recipe_name: String,
    /// REROLL (三合一) possible: shard category with at least three shards.
    #[serde(default)]
    pub reroll_eligible: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LootOverview {
    pub items: Vec<LootItemView>,
    pub wallet: LootWallet,
    pub warnings: Vec<String>,
    pub connected: bool,
    pub enabled: bool,
    pub phase: Option<String>,
    pub quarantined: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecipeSlotView {
    pub slot_number: i64,
    pub loot_ids: Vec<String>,
    pub quantity: u64,
    pub tags: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecipeOutputView {
    pub loot_name: String,
    pub quantity: u64,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecipeView {
    pub recipe_name: String,
    #[serde(rename = "type")]
    pub recipe_type: String,
    pub crafter_name: String,
    pub single_open: bool,
    pub display_categories: String,
    pub slots: Vec<RecipeSlotView>,
    pub outputs: Vec<RecipeOutputView>,
    /// `disenchant` / `open` / `reroll` / `unsupported` / `read_only`
    pub supported_kind: String,
    pub supported: bool,
    pub reasons: Vec<String>,
    /// Expected single-item consumption (lootId and amount) for a supported
    /// profile. The lootId is always the requested item.
    pub consume: Vec<ConsumeView>,
    pub produce: Vec<ConsumeView>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConsumeView {
    pub loot_name: String,
    pub quantity: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LootRecipes {
    pub loot_id: String,
    pub recipes: Vec<RecipeView>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum BatchKind {
    Disenchant,
    Open,
    Reroll,
}

impl BatchKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Disenchant => "disenchant",
            Self::Open => "open",
            Self::Reroll => "reroll",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "disenchant" | "Disenchant" => Some(Self::Disenchant),
            "open" | "Open" => Some(Self::Open),
            "reroll" | "Reroll" => Some(Self::Reroll),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LootCraftSpec {
    pub loot_id: String,
    #[serde(default = "default_repeat")]
    pub repeat: u32,
    /// Optional per-item kind. When present it must match the batch kind; a
    /// mismatch is rejected as `LOOT_MIXED_BATCH`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

impl LootCraftSpec {
    pub fn new(loot_id: &str, repeat: u32) -> Self {
        Self {
            loot_id: loot_id.to_string(),
            repeat,
            kind: None,
        }
    }
}

fn default_repeat() -> u32 {
    1
}

/// Returns the first item whose explicit kind disagrees with the batch kind.
pub fn mixed_batch_item(kind: BatchKind, specs: &[LootCraftSpec]) -> Option<String> {
    specs.iter().find_map(|spec| match &spec.kind {
        Some(explicit) if BatchKind::parse(explicit) != Some(kind) => Some(spec.loot_id.clone()),
        _ => None,
    })
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlanItem {
    pub loot_id: String,
    pub recipe_name: String,
    pub kind: String,
    pub repeat: u32,
    pub count_before: u64,
    pub max_repeat: u64,
    pub consume: Vec<ConsumeView>,
    pub produce: Vec<ConsumeView>,
    pub recipe_signature: String,
    /// Per-item plan hash included in the guard record and the batch hash.
    pub item_hash: String,
    /// Craft request body: the loot ids of the recipe slots in slot order
    /// (disenchant/open: `[lootId]`; reroll: the three shard ids), which is
    /// what the client's own recipe UI sends.
    pub craft_body: Vec<String>,
    /// Reroll groups: every shard id taking part in the three-in craft.
    #[serde(default)]
    pub group_loot_ids: Vec<String>,
    pub high_risk: bool,
    pub value: u64,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RejectedPlanItem {
    pub loot_id: String,
    pub code: String,
    pub reason: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CraftPlan {
    pub plan_hash: String,
    pub batch_kind: String,
    pub preview_only: bool,
    pub items: Vec<PlanItem>,
    pub rejected: Vec<RejectedPlanItem>,
    pub total_consume: Vec<ConsumeView>,
    pub total_produce: Vec<ConsumeView>,
    pub total_value: u64,
    pub high_risk: bool,
    pub can_execute: bool,
    pub reason: String,
    pub phase: Option<String>,
    pub wallet: LootWallet,
}

/// A persistent per-lootId quarantine record for items whose craft outcome is
/// unknown. It blocks a new batch for the same lootId (even with a different
/// batchId) until reconciliation or TTL clears it.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LootQuarantine {
    pub loot_id: String,
    pub recipe_name: String,
    pub kind: String,
    pub count_before: u64,
    pub repeat: u32,
    pub consume: Vec<ConsumeView>,
    pub produce: Vec<ConsumeView>,
    /// Essence balances at craft time, used to judge whether a later
    /// inventory moved in the expected direction.
    #[serde(default)]
    pub wallet_before: LootWallet,
    pub plan_hash: String,
    pub operation_id: String,
    pub created_at: i64,
}

/// Normalizes the game-flow phase. `null`, empty strings and `"None"` mean the
/// client is idle and allowed; everything else must be in the allowlist.
/// `Err` means the phase could not be determined (blocked).
pub fn normalize_phase(value: &Value) -> Result<Option<String>, String> {
    let phase = match value {
        Value::Null => None,
        Value::String(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
                None
            } else if ALLOWED_PHASES.contains(&trimmed) {
                Some(trimmed.to_string())
            } else {
                return Err(format!("gameflow phase is blocked: {trimmed}"));
            }
        }
        other => return Err(format!("unexpected gameflow phase value: {other}")),
    };
    Ok(phase)
}

/// Parses the loot map response: v1 map `{lootId: item}` or v2
/// `{playerLoot: {lootId: item}}`. An array of items is accepted as well.
pub fn parse_loot_map(value: &Value) -> Result<serde_json::Map<String, Value>, String> {
    let object = match value {
        Value::Object(map) => {
            if let Some(inner) = map.get("playerLoot") {
                match inner {
                    Value::Object(inner) => inner.clone(),
                    _ => return Err("playerLoot must be an object".into()),
                }
            } else {
                map.clone()
            }
        }
        Value::Array(items) => {
            let mut out = serde_json::Map::new();
            for item in items {
                let Some(id) = item.get("lootId").and_then(Value::as_str) else {
                    return Err("loot array entry without lootId".into());
                };
                out.insert(id.to_string(), item.clone());
            }
            out
        }
        _ => return Err("loot map must be an object or array".into()),
    };
    if object.is_empty() {
        return Err("loot map is empty".into());
    }
    if object.len() > MAX_LOOT_ENTRIES {
        return Err("loot map has too many entries".into());
    }
    Ok(object)
}

fn read_string(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn read_u64(value: &Value, key: &str) -> u64 {
    value.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn read_i64(value: &Value, key: &str) -> i64 {
    value
        .get(key)
        .and_then(|inner| inner.as_i64().or_else(|| inner.as_f64().map(|f| f as i64)))
        .unwrap_or(0)
}

fn read_bool(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// Splits the client `tags` string. The live client uses commas; pipes and
/// whitespace-separated lists are tolerated so older fixtures keep working.
pub fn parse_tags(raw: &str) -> Vec<String> {
    raw.split(|c: char| c == ',' || c == '|' || c.is_whitespace())
        .map(|tag| tag.trim())
        .filter(|tag| !tag.is_empty())
        .map(|tag| tag.to_ascii_lowercase())
        .collect()
}

/// Character allowlist for loot ids and recipe names. Rejects path injection
/// and anything that is not a plain identifier.
pub fn valid_identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
}

/// Strict validation of a loot icon path. Only the game-data prefix and the
/// (currently unavailable from the LCU) loot icon prefix are accepted; paths
/// with traversal segments, percent-encoded separators, backslashes, duplicate
/// slashes, query/fragment characters, control characters or non-image
/// extensions are rejected by returning `None`.
pub fn normalize_loot_asset_path(raw: &str) -> Option<String> {
    if raw.is_empty() || raw.len() > 512 || raw.contains('\\') || raw.contains("//") {
        return None;
    }
    if raw.contains('%') || raw.contains('?') || raw.contains('#') {
        return None;
    }
    if raw.chars().any(|c| c.is_control() || c == ' ' || c == '\t') {
        return None;
    }
    let rest = raw
        .strip_prefix(ASSET_PREFIX_GAME_DATA)
        .or_else(|| raw.strip_prefix(ASSET_PREFIX_LOOT_ICONS))?;
    if rest.is_empty() || rest.starts_with('/') {
        return None;
    }
    let mut segments = 0usize;
    for segment in rest.split('/') {
        segments += 1;
        if segments > 16 || segment.is_empty() || segment.len() > 128 {
            return None;
        }
        if segment == "." || segment == ".." || segment.chars().all(|c| c == '.') {
            return None;
        }
        if !segment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        {
            return None;
        }
    }
    let extension = rest
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !matches!(extension.as_str(), "png" | "jpg" | "jpeg" | "webp") {
        return None;
    }
    Some(raw.to_string())
}

/// Official Simplified-Chinese display names for loot entries whose live map
/// carries no `localizedName`/`itemDesc` (currencies, keys and generic chests),
/// read from the zh_CN client loot data (CommunityDragon
/// `zh_cn/v1/loot.json`): 蓝色精萃 / 橙色精萃 / 神话精萃, 海克斯科技钥匙,
/// 英雄成就宝箱.
pub fn known_loot_name(loot_id: &str) -> Option<&'static str> {
    match loot_id {
        "CURRENCY_champion" => Some("蓝色精萃"),
        "CURRENCY_cosmetic" => Some("橙色精萃"),
        "CURRENCY_mythic" => Some("神话精萃"),
        "MATERIAL_key" => Some("海克斯科技钥匙"),
        "CHEST_champion_mastery" => Some("英雄成就宝箱"),
        _ => None,
    }
}

/// Game-data icon paths for the entries whose client tile path points at the
/// `/fe/lol-loot/assets/...` route, which the LCU HTTP server does not serve.
/// All paths were fetched successfully through the LCU asset endpoint.
pub fn known_loot_icon_paths(loot_id: &str) -> &'static [&'static str] {
    match loot_id {
        "CURRENCY_champion" => &[concat!(
            "/lol-game-data/assets/ASSETS/Loot/",
            "currency_champion.png"
        )],
        "CURRENCY_cosmetic" => &[concat!(
            "/lol-game-data/assets/ASSETS/Loot/",
            "currency_cosmetic.png"
        )],
        "CURRENCY_mythic" => &[concat!(
            "/lol-game-data/assets/ASSETS/Loot/",
            "Mythic_Essence_490px.png"
        )],
        "MATERIAL_key" => &[concat!(
            "/lol-game-data/assets/ASSETS/Loot/",
            "hextechkey_490x490reward.png"
        )],
        "CHEST_champion_mastery" => &[concat!(
            "/lol-game-data/assets/ASSETS/Loot/",
            "chest_generic.png"
        )],
        _ => &[],
    }
}

/// Human-readable Chinese label for a loot item type.
pub fn loot_type_label(loot_type: &str) -> &str {
    match loot_type {
        "CHAMPION_RENTAL" => "英雄碎片",
        "SKIN_RENTAL" => "皮肤碎片",
        "WARDSKIN_RENTAL" => "守卫皮肤碎片",
        "EMOTE_RENTAL" => "表情碎片",
        "STATSTONE_SHARD" => "永恒星碑碎片",
        "CHAMPION" => "永久英雄",
        "SKIN" => "永久皮肤",
        "WARDSKIN" => "永久守卫皮肤",
        "EMOTE" => "永久表情",
        "STATSTONE" => "永恒星碑",
        "COMPANION" => "小小英雄",
        "SUMMONERICON" => "召唤师图标",
        "CHEST" => "宝箱",
        "MATERIAL" => "材料",
        "CURRENCY" => "货币",
        "BOOST" => "加成",
        "NEXUS_FINISHER" => "终结特效",
        "TFT_DAMAGE_SKIN" => "小小英雄特效",
        "TFT_MAP_SKIN" => "棋盘皮肤",
        "TOURNAMENTLOGO" => "赛事标志",
        other => other,
    }
}

/// Human-readable Chinese label for a recipe type.
pub fn recipe_type_label(recipe_type: &str) -> &str {
    match recipe_type {
        "DISENCHANT" => "分解",
        "UPGRADE" => "升级",
        "REROLL" => "重随",
        "OPEN" => "开启",
        "REDEEM" => "兑换",
        other => other,
    }
}

fn tag_label(tag: &str) -> &str {
    match tag {
        "nodisenchant" | "no_disenchant" => "禁止分解",
        "prestige" => "至臻",
        "noreroll" | "no_reroll" => "禁止重随",
        other => other,
    }
}

/// Builds the ordered list of icon candidates for a loot item.
///
/// Only paths passing `normalize_loot_asset_path` are kept. Known currency,
/// key and generic chest entries use verified game-data icons first; when the
/// client points at the loot-icon route, the matching game-data loot icon
/// (`/lol-game-data/assets/ASSETS/Loot/<file>`) is tried as a fallback; the
/// reward artwork paths (skin/champion art under `/lol-game-data/assets/`)
/// stay as reported by the client.
pub fn loot_icon_candidates(loot_id: &str, tile_raw: &str, splash_raw: &str) -> Vec<String> {
    let mut paths = Vec::new();
    let mut push = |candidate: String| {
        if !candidate.is_empty() && !paths.contains(&candidate) {
            paths.push(candidate);
        }
    };
    for raw in known_loot_icon_paths(loot_id) {
        if normalize_loot_asset_path(raw).is_some() {
            push((*raw).to_string());
        }
    }
    // Known entries already carry a verified icon: do not append the client's
    // 404 `/fe` paths (which would only log noise and slow the fallback).
    if !known_loot_icon_paths(loot_id).is_empty() {
        return paths;
    }
    for raw in [tile_raw, splash_raw] {
        let Some(clean) = normalize_loot_asset_path(raw) else {
            continue;
        };
        if let Some(rest) = clean.strip_prefix(ASSET_PREFIX_LOOT_ICONS) {
            let file = rest.rsplit('/').next().unwrap_or_default();
            if !file.is_empty() {
                push(format!("{ASSET_PREFIX_GAME_DATA}ASSETS/Loot/{file}"));
            }
            push(clean);
        } else {
            push(clean);
        }
    }
    paths
}

/// Decides whether a permanent / non-disenchantable item type exists.
pub fn is_permanent_type(loot_type: &str) -> bool {
    !DISENCHANT_TYPES.contains(&loot_type)
}

/// Classifies the loot entry for disenchanting from the loot fields alone.
/// The live recipe is still validated during preview/execute; this is the
/// UI-level eligibility and the first rejection line.
pub fn classify_disenchant(item: &LootItemView) -> (bool, Vec<String>) {
    let mut reasons = Vec::new();
    if !DISENCHANT_TYPES.contains(&item.loot_type.as_str()) {
        reasons.push(format!(
            "物品类型「{}」不支持分解",
            loot_type_label(&item.loot_type)
        ));
    }
    if item.disenchant_recipe_name.is_empty() || item.disenchant_recipe_name == "无" {
        reasons.push("客户端未提供分解配方".into());
    }
    if item.disenchant_loot_name.is_empty() || item.disenchant_value == 0 {
        reasons.push("客户端未提供分解产出".into());
    }
    for tag in &item.tags {
        if NO_DISENCHANT_TAGS.contains(&tag.as_str()) {
            reasons.push(format!("含禁止分解标签：{}", tag_label(tag)));
        }
    }
    if item.count == 0 {
        reasons.push("库存数量为 0".into());
    }
    (reasons.is_empty(), reasons)
}

/// Builds the view of one item from the raw loot entry.
pub fn build_item_view(raw: &Value) -> Option<LootItemView> {
    let loot_id = read_string(raw, "lootId");
    if !valid_identifier(&loot_id) {
        return None;
    }
    let tags = parse_tags(&read_string(raw, "tags"));
    let tile_raw = read_string(raw, "tilePath");
    let splash_raw = read_string(raw, "splashPath");
    let tile_path = normalize_loot_asset_path(&tile_raw).unwrap_or_default();
    let splash_path = normalize_loot_asset_path(&splash_raw).unwrap_or_default();
    let icon_paths = loot_icon_candidates(&loot_id, &tile_raw, &splash_raw);
    let known_name = known_loot_name(&loot_id).unwrap_or_default().to_string();
    let mut view = LootItemView {
        loot_id,
        name: {
            let name = read_string(raw, "localizedName");
            if !name.is_empty() {
                name
            } else {
                let fallback = read_string(raw, "itemDesc");
                if !fallback.is_empty() {
                    fallback
                } else {
                    known_name
                }
            }
        },
        description: read_string(raw, "localizedDescription"),
        loot_type: read_string(raw, "type"),
        display_category: read_string(raw, "displayCategories"),
        count: read_u64(raw, "count"),
        value: read_u64(raw, "value"),
        rarity: read_string(raw, "rarity"),
        tags,
        redeemable_status: read_string(raw, "redeemableStatus"),
        item_status: read_string(raw, "itemStatus"),
        is_rental: read_bool(raw, "isRental"),
        is_new: read_bool(raw, "isNew"),
        tile_path,
        splash_path,
        icon_paths,
        disenchant_recipe_name: read_string(raw, "disenchantRecipeName"),
        disenchant_loot_name: read_string(raw, "disenchantLootName"),
        disenchant_value: read_u64(raw, "disenchantValue"),
        store_item_id: read_i64(raw, "storeItemId"),
        expiry_time: read_i64(raw, "expiryTime"),
        rental_seconds: read_i64(raw, "rentalSeconds"),
        disenchant_eligible: false,
        disenchant_reasons: Vec::new(),
        open_eligible: false,
        open_recipe_name: String::new(),
        reroll_eligible: false,
    };
    let (disenchant_eligible, disenchant_reasons) = classify_disenchant(&view);
    view.disenchant_eligible = disenchant_eligible;
    view.disenchant_reasons = disenchant_reasons;
    Some(view)
}

/// Parses the recipe list returned by
/// `GET /lol-loot/v1/recipes/initial-item/{lootId}`.
pub fn parse_recipes(value: &Value) -> Result<Vec<Value>, String> {
    let list = value
        .as_array()
        .ok_or_else(|| "recipe list must be an array".to_string())?;
    if list.len() > 512 {
        return Err("recipe list is too large".into());
    }
    // Every recipe name is later interpolated into the craft URL; reject any
    // recipe whose name fails the identifier allowlist up front.
    for recipe in list {
        let name = read_string(recipe, "recipeName");
        if !valid_identifier(&name) {
            return Err("recipe has an invalid recipeName".into());
        }
    }
    Ok(list.clone())
}

fn recipe_slots(recipe: &Value) -> Vec<RecipeSlotView> {
    recipe
        .get("slots")
        .and_then(Value::as_array)
        .map(|slots| {
            slots
                .iter()
                .map(|slot| RecipeSlotView {
                    slot_number: read_i64(slot, "slotNumber"),
                    loot_ids: slot
                        .get("lootIds")
                        .and_then(Value::as_array)
                        .map(|ids| {
                            ids.iter()
                                .filter_map(Value::as_str)
                                .map(str::to_string)
                                .collect()
                        })
                        .unwrap_or_default(),
                    quantity: read_u64(slot, "quantity"),
                    tags: read_string(slot, "tags"),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn recipe_outputs(recipe: &Value) -> Vec<RecipeOutputView> {
    recipe
        .get("outputs")
        .and_then(Value::as_array)
        .map(|outputs| {
            outputs
                .iter()
                .map(|output| RecipeOutputView {
                    loot_name: read_string(output, "lootName"),
                    quantity: read_u64(output, "quantity"),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Canonical JSON for the plan hash: slots and outputs are sorted so the hash
/// does not depend on the client's array order, and the recipe's volatile
/// presentation fields are excluded.
///
/// Reroll recipes carry the live candidate pool in `slots[].lootIds` and
/// `tags`; every craft changes that pool (the consumed shard and the new
/// permanent champion are added/removed), so those fields are excluded for
/// REROLL recipes and only the slot count and quantities take part in the
/// signature.
pub fn canonical_recipe_signature(recipe: &Value) -> String {
    let recipe_type = read_string(recipe, "type");
    let include_candidates = recipe_type != "REROLL";
    let mut slots = recipe_slots(recipe);
    slots.sort_by_key(|slot| slot.slot_number);
    let mut normalized_slots: Vec<Value> = slots
        .iter()
        .map(|slot| {
            if include_candidates {
                let mut loot_ids = slot.loot_ids.clone();
                loot_ids.sort();
                json!({
                    "slotNumber": slot.slot_number,
                    "lootIds": loot_ids,
                    "quantity": slot.quantity,
                    "tags": slot.tags,
                })
            } else {
                json!({
                    "slotNumber": slot.slot_number,
                    "quantity": slot.quantity,
                })
            }
        })
        .collect();
    normalized_slots.sort_by_key(|slot| slot.to_string());
    let mut outputs = recipe_outputs(recipe);
    outputs.sort_by(|a, b| {
        a.loot_name
            .cmp(&b.loot_name)
            .then(a.quantity.cmp(&b.quantity))
    });
    let normalized_outputs: Vec<Value> = outputs
        .iter()
        .map(|output| json!({"lootName": output.loot_name, "quantity": output.quantity}))
        .collect();
    let canonical = json!({
        "recipeName": read_string(recipe, "recipeName"),
        "type": recipe_type,
        "singleOpen": read_bool(recipe, "singleOpen"),
        "slots": normalized_slots,
        "outputs": normalized_outputs,
    });
    canonical.to_string()
}

/// Validates a live recipe against Profile D (disenchant) for a loot item.
pub fn validate_disenchant_recipe(
    item: &LootItemView,
    recipe: &Value,
    requested_loot_id: &str,
) -> (bool, Vec<String>) {
    let mut reasons = Vec::new();
    let recipe_name = read_string(recipe, "recipeName");
    let recipe_type = read_string(recipe, "type");
    if !valid_identifier(&recipe_name) {
        reasons.push("配方名称含有非法字符".into());
    }
    if !valid_identifier(&item.disenchant_recipe_name) {
        reasons.push("客户端分解配方名称含有非法字符".into());
    }
    if recipe_name != item.disenchant_recipe_name {
        reasons.push("配方名称与客户端分解配方不一致".into());
    }
    if recipe_type != "DISENCHANT" {
        reasons.push(format!(
            "配方类型「{}」不是分解",
            recipe_type_label(&recipe_type)
        ));
    }
    if !is_rental_or_shard_allowed(&item.loot_type) {
        reasons.push(format!(
            "物品类型「{}」不允许分解",
            loot_type_label(&item.loot_type)
        ));
    }
    for tag in &item.tags {
        if NO_DISENCHANT_TAGS.contains(&tag.as_str()) {
            reasons.push(format!("含禁止分解标签：{}", tag_label(tag)));
        }
    }
    if read_bool(recipe, "singleOpen") {
        reasons.push("分解配方不能是 singleOpen".into());
    }
    let slots = recipe_slots(recipe);
    if slots.len() != 1 {
        reasons.push(format!("分解配方槽位数应为 1，实际 {}", slots.len()));
    } else {
        let slot = &slots[0];
        if slot.quantity != 1 {
            reasons.push("分解配方槽位数量应为 1".into());
        }
        if slot.loot_ids.len() != 1 || slot.loot_ids[0] != requested_loot_id {
            reasons.push("分解配方槽位与请求物品不一致".into());
        }
        if slot.loot_ids.first().map(String::as_str) != Some(item.loot_id.as_str()) {
            reasons.push("分解配方槽位与库存物品不一致".into());
        }
    }
    let outputs = recipe_outputs(recipe);
    if outputs.len() != 1
        || outputs[0].loot_name != item.disenchant_loot_name
        || outputs[0].quantity != item.disenchant_value
        || item.disenchant_value == 0
    {
        reasons.push("分解配方产出与客户端字段不一致".into());
    }
    (reasons.is_empty(), reasons)
}

fn is_rental_or_shard_allowed(loot_type: &str) -> bool {
    DISENCHANT_TYPES.contains(&loot_type)
}

/// Returns the items consumed by one open: the chest itself, plus the
/// generic hextech key when the recipe carries a key slot.
pub fn open_recipe_consume(recipe: &Value, loot_id: &str) -> Vec<ConsumeView> {
    let mut consume = vec![ConsumeView {
        loot_name: loot_id.to_string(),
        quantity: 1,
    }];
    let slots = recipe_slots(recipe);
    if slots.len() == 2 {
        if let Some(key) = slots.iter().find(|slot| slot.slot_number == 1) {
            if let Some(name) = key.loot_ids.first() {
                consume.push(ConsumeView {
                    loot_name: name.clone(),
                    quantity: 1,
                });
            }
        }
    }
    consume
}

/// Validates a live recipe against Profile O (open): type OPEN, not
/// singleOpen, slot 0 holding the requested chest with quantity 1, and an
/// optional slot 1 holding the generic hextech key (`MATERIAL_key`) with
/// quantity 1. The client reveals the contents on open (`outputs: []`).
pub fn validate_open_recipe(
    item: &LootItemView,
    recipe: &Value,
    requested_loot_id: &str,
) -> (bool, Vec<String>) {
    let mut reasons = Vec::new();
    let recipe_name = read_string(recipe, "recipeName");
    let recipe_type = read_string(recipe, "type");
    if !valid_identifier(&recipe_name) {
        reasons.push("配方名称含有非法字符".into());
    }
    if recipe_type != "OPEN" {
        reasons.push(format!(
            "配方类型「{}」不是开启",
            recipe_type_label(&recipe_type)
        ));
    }
    if item.loot_type != "CHEST" {
        reasons.push(format!(
            "物品类型「{}」不能开启",
            loot_type_label(&item.loot_type)
        ));
    }
    if read_bool(recipe, "singleOpen") {
        reasons.push("开启配方不能是 singleOpen".into());
    }
    let slots = recipe_slots(recipe);
    if slots.is_empty() || slots.len() > 2 {
        reasons.push(format!(
            "开启配方槽位数应为 1 或 2（宝箱 + 钥匙），实际 {}",
            slots.len()
        ));
    } else {
        let chest_slot = slots.iter().find(|slot| slot.slot_number == 0);
        match chest_slot {
            Some(slot) => {
                if slot.quantity != 1 {
                    reasons.push("开启配方宝箱槽数量应为 1".into());
                }
                if slot.loot_ids.len() != 1
                    || slot.loot_ids[0] != requested_loot_id
                    || slot.loot_ids.first().map(String::as_str) != Some(item.loot_id.as_str())
                {
                    reasons.push("开启配方宝箱槽与请求物品不一致".into());
                }
            }
            None => reasons.push("开启配方缺少宝箱槽（编号 0）".into()),
        }
        if slots.len() == 2 {
            match slots.iter().find(|slot| slot.slot_number == 1) {
                Some(slot) => {
                    if slot.quantity != 1 {
                        reasons.push("开启配方钥匙槽数量应为 1".into());
                    }
                    if slot.loot_ids.len() != 1
                        || slot.loot_ids.first().map(String::as_str) != Some(OPEN_KEY_LOOT_ID)
                    {
                        reasons.push("开启配方钥匙槽不是海克斯科技钥匙".into());
                    }
                }
                None => reasons.push("开启配方缺少钥匙槽（编号 1）".into()),
            }
        }
    }
    (reasons.is_empty(), reasons)
}

/// Validates a live recipe against Profile R (reroll / 三合一): whitelisted
/// recipe name, type REROLL, three slots of quantity 1 whose candidate lists
/// all contain the requested shard (the client lists every eligible shard in
/// each slot), and no declared outputs.
pub fn validate_reroll_recipe(
    item: &LootItemView,
    recipe: &Value,
    requested_loot_id: &str,
) -> (bool, Vec<String>) {
    let mut reasons = Vec::new();
    let recipe_name = read_string(recipe, "recipeName");
    let recipe_type = read_string(recipe, "type");
    if !valid_identifier(&recipe_name) {
        reasons.push("配方名称含有非法字符".into());
    } else if !REROLL_RECIPE_NAMES.contains(&recipe_name.as_str()) {
        reasons.push("重随配方不在已确认白名单内".into());
    }
    if recipe_type != "REROLL" {
        reasons.push(format!(
            "配方类型「{}」不是重随",
            recipe_type_label(&recipe_type)
        ));
    }
    if !is_rental_or_shard_allowed(&item.loot_type) {
        reasons.push(format!(
            "物品类型「{}」不支持重随",
            loot_type_label(&item.loot_type)
        ));
    }
    for tag in &item.tags {
        if NO_DISENCHANT_TAGS.contains(&tag.as_str()) {
            reasons.push(format!("含禁止重随标签：{}", tag_label(tag)));
        }
    }
    let slots = recipe_slots(recipe);
    if slots.len() != 3 {
        reasons.push(format!("重随配方槽位数应为 3，实际 {}", slots.len()));
    } else {
        for slot in &slots {
            if slot.quantity != 1 {
                reasons.push("重随配方槽位数量应为 1".into());
            }
            if !slot.loot_ids.iter().any(|id| id == requested_loot_id) {
                reasons.push("重随配方候选中不含请求物品".into());
            }
        }
    }
    (reasons.is_empty(), reasons)
}

/// Converts the live recipes for one loot item into UI views with support
/// classification.
pub fn build_recipe_views(item: &LootItemView, raw_recipes: &[Value]) -> Vec<RecipeView> {
    raw_recipes
        .iter()
        .map(|recipe| {
            let recipe_name = read_string(recipe, "recipeName");
            let recipe_type = read_string(recipe, "type");
            let slots = recipe_slots(recipe);
            let outputs = recipe_outputs(recipe);
            let mut reasons = Vec::new();
            let (supported_kind, supported, consume, produce) =
                if recipe_type == "DISENCHANT" && recipe_name == item.disenchant_recipe_name {
                    let (ok, why) = validate_disenchant_recipe(item, recipe, &item.loot_id);
                    reasons = why;
                    let consume = vec![ConsumeView {
                        loot_name: item.loot_id.clone(),
                        quantity: 1,
                    }];
                    let produce = if ok {
                        vec![ConsumeView {
                            loot_name: item.disenchant_loot_name.clone(),
                            quantity: item.disenchant_value,
                        }]
                    } else {
                        Vec::new()
                    };
                    ("disenchant", ok, consume, produce)
                } else if recipe_type == "OPEN" {
                    let (ok, why) = validate_open_recipe(item, recipe, &item.loot_id);
                    reasons = why;
                    let consume = if ok {
                        open_recipe_consume(recipe, &item.loot_id)
                    } else {
                        Vec::new()
                    };
                    ("open", ok, consume, Vec::new())
                } else if recipe_type == "REROLL" {
                    let (ok, why) = validate_reroll_recipe(item, recipe, &item.loot_id);
                    reasons = why;
                    let consume = if ok {
                        vec![ConsumeView {
                            loot_name: item.loot_id.clone(),
                            quantity: 1,
                        }]
                    } else {
                        Vec::new()
                    };
                    ("reroll", ok, consume, Vec::new())
                } else {
                    // REDEEM and any unverified family stay read-only. A
                    // DISENCHANT recipe that is not the item's own
                    // `disenchantRecipeName` is never write-eligible either.
                    let (kind, reason) = match recipe_type.as_str() {
                        "REDEEM" | "UPGRADE" => (
                            "read_only",
                            if recipe_type == "UPGRADE" {
                                "升级成品功能已移除，请在客户端操作".to_string()
                            } else {
                                format!(
                                    "{}类配方仅展示，请在客户端操作",
                                    recipe_type_label(&recipe_type)
                                )
                            },
                        ),
                        "DISENCHANT" => (
                            "read_only",
                            "该分解配方与客户端数据不一致，首期仅展示，请在客户端操作".to_string(),
                        ),
                        _ => ("unsupported", format!("未知配方类型：{recipe_type}")),
                    };
                    reasons.push(reason);
                    (kind, false, Vec::new(), Vec::new())
                };
            RecipeView {
                recipe_name,
                recipe_type,
                crafter_name: read_string(recipe, "crafterName"),
                single_open: read_bool(recipe, "singleOpen"),
                display_categories: read_string(recipe, "displayCategories"),
                slots,
                outputs,
                supported_kind: supported_kind.to_string(),
                supported,
                reasons,
                consume,
                produce,
            }
        })
        .collect()
}

/// One item's preflight state used by `plan_batch` (pure, no I/O).
#[derive(Clone, Debug)]
pub struct PlanContext {
    pub map: serde_json::Map<String, Value>,
    /// Raw recipe lists per lootId.
    pub recipes: std::collections::HashMap<String, Vec<Value>>,
    pub phase_allowed: bool,
    pub phase_reason: Option<String>,
    pub enabled: bool,
    /// Loot ids that are quarantined (Unknown outcome) right now.
    pub quarantined: std::collections::HashSet<String>,
}

pub fn find_recipe<'a>(recipes: &'a [Value], name: &str) -> Option<&'a Value> {
    recipes
        .iter()
        .find(|recipe| read_string(recipe, "recipeName") == name)
}

/// Resolved recipe: the item view, the raw live recipe, single-item consume
/// and produce lists, and whether the item is high risk.
type ResolvedRecipe = (
    LootItemView,
    Value,
    Vec<ConsumeView>,
    Vec<ConsumeView>,
    bool,
);

/// Explains why no write profile matched: a recipe family that is deliberately
/// read-only in the first release gets the "operate in the client" wording,
/// and otherwise the caller's default reason is kept.
fn read_only_recipe_reason(recipes: &[Value], default: &str) -> String {
    for recipe in recipes {
        let recipe_type = read_string(recipe, "type");
        if recipe_type == "REDEEM" {
            return format!(
                "{}类配方仅展示，请在客户端操作",
                recipe_type_label(&recipe_type)
            );
        }
    }
    default.to_string()
}

/// Re-validates one item's live recipe for the requested batch kind and
/// returns the recipe plus normalized consume/produce.
fn resolve_item_recipe(
    context: &PlanContext,
    loot_id: &str,
    kind: BatchKind,
) -> Result<ResolvedRecipe, (String, String)> {
    if !valid_identifier(loot_id) {
        return Err((LOOT_INVALID_ITEM.to_string(), "物品标识非法".to_string()));
    }
    let raw = context.map.get(loot_id).ok_or_else(|| {
        (
            LOOT_INVALID_ITEM.to_string(),
            "物品不在实时库存中".to_string(),
        )
    })?;
    let item = build_item_view(raw).ok_or_else(|| {
        (
            LOOT_INVALID_ITEM.to_string(),
            "物品数据无法解析".to_string(),
        )
    })?;
    if item.count == 0 {
        return Err((LOOT_INSUFFICIENT.to_string(), "库存数量为 0".to_string()));
    }
    let recipes = context.recipes.get(loot_id).ok_or_else(|| {
        (
            LOOT_INVALID_ITEM.to_string(),
            "缺少实时配方数据".to_string(),
        )
    })?;
    match kind {
        BatchKind::Disenchant => {
            if !item.disenchant_recipe_name.is_empty() {
                if let Some(recipe) = find_recipe(recipes, &item.disenchant_recipe_name) {
                    let (ok, why) = validate_disenchant_recipe(&item, recipe, loot_id);
                    if ok {
                        let consume = vec![ConsumeView {
                            loot_name: loot_id.to_string(),
                            quantity: 1,
                        }];
                        let produce = vec![ConsumeView {
                            loot_name: item.disenchant_loot_name.clone(),
                            quantity: item.disenchant_value,
                        }];
                        return Ok((item, recipe.clone(), consume, produce, false));
                    }
                    return Err((LOOT_NOT_ALLOWED.to_string(), why.join("；")));
                }
            }
            Err((
                LOOT_NOT_ALLOWED.to_string(),
                read_only_recipe_reason(recipes, "客户端未提供可用的分解配方"),
            ))
        }
        BatchKind::Open => {
            let candidates: Vec<&Value> = recipes
                .iter()
                .filter(|recipe| read_string(recipe, "type") == "OPEN")
                .collect();
            if candidates.is_empty() {
                return Err((
                    LOOT_NOT_ALLOWED.to_string(),
                    read_only_recipe_reason(recipes, "客户端未提供开启配方"),
                ));
            }
            let mut last_reason = String::new();
            let mut valid: Vec<&Value> = Vec::new();
            for recipe in candidates {
                let (ok, why) = validate_open_recipe(&item, recipe, loot_id);
                if ok {
                    valid.push(recipe);
                }
                last_reason = why.join("；");
            }
            if valid.len() > 1 {
                return Err((
                    LOOT_NOT_ALLOWED.to_string(),
                    "存在多个开启配方，无法唯一确定".to_string(),
                ));
            }
            if let Some(recipe) = valid.first().copied() {
                let consume = open_recipe_consume(recipe, loot_id);
                return Ok((item, recipe.clone(), consume, Vec::new(), false));
            }
            Err((LOOT_NOT_ALLOWED.to_string(), last_reason))
        }
        BatchKind::Reroll => {
            let candidates: Vec<&Value> = recipes
                .iter()
                .filter(|recipe| read_string(recipe, "type") == "REROLL")
                .collect();
            if candidates.is_empty() {
                return Err((
                    LOOT_NOT_ALLOWED.to_string(),
                    read_only_recipe_reason(recipes, "客户端未提供重随配方"),
                ));
            }
            let mut last_reason = String::new();
            let mut valid: Vec<&Value> = Vec::new();
            for recipe in candidates {
                let (ok, why) = validate_reroll_recipe(&item, recipe, loot_id);
                if ok {
                    valid.push(recipe);
                }
                last_reason = why.join("；");
            }
            if valid.len() > 1 {
                return Err((
                    LOOT_NOT_ALLOWED.to_string(),
                    "存在多个重随配方，无法唯一确定".to_string(),
                ));
            }
            if let Some(recipe) = valid.first().copied() {
                let consume = vec![ConsumeView {
                    loot_name: loot_id.to_string(),
                    quantity: 1,
                }];
                return Ok((item, recipe.clone(), consume, Vec::new(), false));
            }
            Err((LOOT_NOT_ALLOWED.to_string(), last_reason))
        }
    }
}

/// Normalized recipe signature included in the per-item plan hash.
fn normalized_recipe(recipe: &Value) -> Value {
    serde_json::from_str(&canonical_recipe_signature(recipe)).unwrap_or(Value::Null)
}

/// Pure plan-hash: covers lootId, recipeName, repeat, the item's current
/// count, the normalized recipe signature and single-item consume/produce.
/// The wallet snapshot is intentionally excluded: earlier disenchants in a
/// batch legitimately change the essence balance.
pub fn plan_item_hash(
    loot_id: &str,
    recipe_name: &str,
    repeat: u32,
    count: u64,
    recipe: &Value,
    consume: &[ConsumeView],
    produce: &[ConsumeView],
) -> String {
    let payload = json!({
        "lootId": loot_id,
        "recipeName": recipe_name,
        "repeat": repeat,
        "count": count,
        "recipe": normalized_recipe(recipe),
        "consume": consume.iter().map(|c| json!({"lootName": c.loot_name, "quantity": c.quantity})).collect::<Vec<_>>(),
        "produce": produce.iter().map(|c| json!({"lootName": c.loot_name, "quantity": c.quantity})).collect::<Vec<_>>(),
    });
    let mut hasher = Sha256::new();
    hasher.update(payload.to_string().as_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn plan_hash(items: &[String]) -> String {
    let mut hasher = Sha256::new();
    for item in items {
        hasher.update(item.as_bytes());
        hasher.update(b"\n");
    }
    format!("{:x}", hasher.finalize())
}

fn merge_consume(target: &mut Vec<ConsumeView>, delta: &ConsumeView) {
    if let Some(existing) = target
        .iter_mut()
        .find(|entry| entry.loot_name == delta.loot_name)
    {
        existing.quantity = existing.quantity.saturating_add(delta.quantity);
    } else {
        target.push(ConsumeView {
            loot_name: delta.loot_name.clone(),
            quantity: delta.quantity,
        });
    }
}

/// Plans a reroll (三合一) batch: specs are grouped into sets of three shards of
/// the same family, each group becoming one craft (three shards in, one random
/// permanent out). Every shard must be reroll-eligible with the same recipe.
fn plan_reroll_batch(
    context: &PlanContext,
    specs: &[LootCraftSpec],
    wallet: LootWallet,
    mut plan: CraftPlan,
) -> CraftPlan {
    if specs.len() % 3 != 0 {
        plan.rejected.push(RejectedPlanItem {
            loot_id: String::new(),
            code: LOOT_INSUFFICIENT.into(),
            reason: "三合一需要 3 的倍数个可重随碎片".into(),
        });
        plan.can_execute = false;
        plan.reason = "三合一需要 3 个碎片为一组".into();
        return plan;
    }
    let mut seen = HashSet::new();
    for spec in specs {
        let loot_id = spec.loot_id.trim();
        if !seen.insert(loot_id.to_string()) {
            plan.rejected.push(RejectedPlanItem {
                loot_id: loot_id.to_string(),
                code: LOOT_DUPLICATE_ITEM.into(),
                reason: "同一批次中物品重复".into(),
            });
        } else if spec.repeat != 1 {
            plan.rejected.push(RejectedPlanItem {
                loot_id: loot_id.to_string(),
                code: LOOT_INVALID_ITEM.into(),
                reason: "三合一每个碎片只计 1 次".into(),
            });
        }
    }
    if !plan.rejected.is_empty() {
        plan.can_execute = false;
        plan.reason = "存在无法执行的项目".into();
        return plan;
    }
    let mut item_hashes = Vec::new();
    let mut per_item_fail = false;
    for group in specs.chunks(3) {
        let ids: Vec<String> = group
            .iter()
            .map(|spec| spec.loot_id.trim().to_string())
            .collect();
        let mut resolved: Vec<(LootItemView, Value)> = Vec::new();
        let mut group_reasons: Vec<String> = Vec::new();
        for id in &ids {
            match resolve_item_recipe(context, id, BatchKind::Reroll) {
                Ok((item, recipe, _, _, _)) => resolved.push((item, recipe)),
                Err((code, reason)) => {
                    plan.rejected.push(RejectedPlanItem {
                        loot_id: id.clone(),
                        code,
                        reason: reason.clone(),
                    });
                    group_reasons.push(reason);
                    per_item_fail = true;
                }
            }
        }
        if resolved.len() != 3 {
            continue;
        }
        let recipe_name = read_string(&resolved[0].1, "recipeName");
        if resolved
            .iter()
            .any(|(_, recipe)| read_string(recipe, "recipeName") != recipe_name)
        {
            plan.rejected.push(RejectedPlanItem {
                loot_id: ids[0].clone(),
                code: LOOT_MIXED_BATCH.into(),
                reason: "同一组三合一必须是同一类碎片".into(),
            });
            per_item_fail = true;
            continue;
        }
        let consume: Vec<ConsumeView> = ids
            .iter()
            .map(|id| ConsumeView {
                loot_name: id.clone(),
                quantity: 1,
            })
            .collect();
        let recipe_signature = canonical_recipe_signature(&resolved[0].1);
        let owner = &resolved[0].0;
        let hash = plan_item_hash(
            &owner.loot_id,
            &recipe_name,
            1,
            owner.count,
            &resolved[0].1,
            &consume,
            &[],
        );
        let value: u64 = resolved.iter().map(|(item, _)| item.value).sum();
        let high_risk = value >= HIGH_RISK_VALUE;
        plan.total_value = plan.total_value.saturating_add(value);
        plan.high_risk |= high_risk;
        for entry in &consume {
            merge_consume(&mut plan.total_consume, entry);
        }
        item_hashes.push(hash.clone());
        plan.items.push(PlanItem {
            loot_id: owner.loot_id.clone(),
            recipe_name,
            kind: BatchKind::Reroll.as_str().to_string(),
            repeat: 1,
            count_before: owner.count,
            max_repeat: owner.count,
            consume,
            produce: Vec::new(),
            recipe_signature,
            item_hash: hash,
            craft_body: ids.clone(),
            group_loot_ids: ids,
            high_risk,
            value,
        });
    }
    for item in &plan.items {
        for member in &item.group_loot_ids {
            if context.quarantined.contains(member) {
                plan.rejected.push(RejectedPlanItem {
                    loot_id: member.clone(),
                    code: LOOT_OUTCOME_UNKNOWN.into(),
                    reason: "该物品上次操作结果未知，正在隔离核对".into(),
                });
                per_item_fail = true;
            }
        }
    }
    if !context.enabled {
        plan.rejected.push(RejectedPlanItem {
            loot_id: String::new(),
            code: LOOT_DISABLED.into(),
            reason: "客户端战利品功能未启用".into(),
        });
        per_item_fail = true;
    }
    if !context.phase_allowed {
        plan.rejected.push(RejectedPlanItem {
            loot_id: String::new(),
            code: LOOT_BLOCKED_PHASE.into(),
            reason: context
                .phase_reason
                .clone()
                .unwrap_or_else(|| "当前游戏阶段不允许操作".into()),
        });
        per_item_fail = true;
    }
    plan.can_execute = !per_item_fail && !plan.items.is_empty();
    plan.plan_hash = if per_item_fail {
        String::new()
    } else {
        plan_hash(&item_hashes)
    };
    if plan.can_execute {
        plan.reason = "预览通过，可执行".into();
    } else if plan.reason.is_empty() {
        plan.reason = "存在无法执行的项目".into();
    }
    let _ = wallet;
    plan
}

/// Plans a batch purely from a snapshot: validates every item against its live
/// recipes, enforces uniqueness / homogeneity / limits / affordability, and
/// computes the aggregate plan hash. Never performs I/O and can therefore not
/// trigger a write.
pub fn plan_batch(context: &PlanContext, kind: BatchKind, specs: &[LootCraftSpec]) -> CraftPlan {
    let wallet = LootWallet::from_map(&context.map);
    let mut plan = CraftPlan {
        batch_kind: kind.as_str().to_string(),
        preview_only: true,
        wallet: wallet.clone(),
        ..Default::default()
    };
    if specs.is_empty() {
        plan.reason = "批次为空".into();
        return plan;
    }
    if specs.len() > MAX_BATCH_ITEMS {
        plan.reason = format!("单批最多 {MAX_BATCH_ITEMS} 项");
        return plan;
    }
    for spec in specs {
        if let Some(explicit) = &spec.kind {
            if BatchKind::parse(explicit) != Some(kind) {
                plan.rejected.push(RejectedPlanItem {
                    loot_id: spec.loot_id.trim().to_string(),
                    code: LOOT_MIXED_BATCH.into(),
                    reason: "同一批次只能包含同一种操作".into(),
                });
                plan.reason = "存在混批项目".into();
                return plan;
            }
        }
    }
    if kind == BatchKind::Reroll {
        return plan_reroll_batch(context, specs, wallet, plan);
    }
    let mut seen = std::collections::HashSet::new();
    let mut item_hashes = Vec::new();
    let mut per_item_fail = false;
    for spec in specs {
        let loot_id = spec.loot_id.trim();
        if !seen.insert(loot_id.to_string()) {
            plan.rejected.push(RejectedPlanItem {
                loot_id: loot_id.to_string(),
                code: LOOT_DUPLICATE_ITEM.into(),
                reason: "同一批次中物品重复".into(),
            });
            per_item_fail = true;
            continue;
        }
        if spec.repeat == 0 || spec.repeat > MAX_ITEM_REPEAT {
            plan.rejected.push(RejectedPlanItem {
                loot_id: loot_id.to_string(),
                code: LOOT_INVALID_ITEM.into(),
                reason: format!("数量必须在 1..{MAX_ITEM_REPEAT} 之间"),
            });
            per_item_fail = true;
            continue;
        }
        // Upgrades are one shard per request: the live client answers
        // repeat>1 with HTTP 500. Opening is single-item too; reroll counts
        // each selected shard once.
        if matches!(kind, BatchKind::Open | BatchKind::Reroll) && spec.repeat != 1 {
            plan.rejected.push(RejectedPlanItem {
                loot_id: loot_id.to_string(),
                code: LOOT_INVALID_ITEM.into(),
                reason: match kind {
                    BatchKind::Open => "开启每次只能选择 1 个宝箱".into(),
                    _ => "三合一每个碎片只计 1 次".into(),
                },
            });
            per_item_fail = true;
            continue;
        }
        match resolve_item_recipe(context, loot_id, kind) {
            Ok((item, recipe, consume, produce, _)) => {
                if item.count < spec.repeat as u64 {
                    plan.rejected.push(RejectedPlanItem {
                        loot_id: loot_id.to_string(),
                        code: LOOT_INSUFFICIENT.into(),
                        reason: format!("库存 {} 件，不足 {}", item.count, spec.repeat),
                    });
                    per_item_fail = true;
                    continue;
                }
                let recipe_name = read_string(&recipe, "recipeName");
                let hash = plan_item_hash(
                    loot_id,
                    &recipe_name,
                    spec.repeat,
                    item.count,
                    &recipe,
                    &consume,
                    &produce,
                );
                item_hashes.push(hash.clone());
                let recipe_signature = canonical_recipe_signature(&recipe);
                let high_risk = item.value.saturating_mul(spec.repeat as u64) >= HIGH_RISK_VALUE
                    || matches!(kind, BatchKind::Disenchant if item.disenchant_loot_name == ESSENCE_CURRENCY_COSMETIC);
                plan.total_value = plan
                    .total_value
                    .saturating_add(item.value.saturating_mul(spec.repeat as u64));
                for entry in &consume {
                    let mut scaled = entry.clone();
                    scaled.quantity = scaled.quantity.saturating_mul(spec.repeat as u64);
                    merge_consume(&mut plan.total_consume, &scaled);
                }
                for entry in &produce {
                    let mut scaled = entry.clone();
                    scaled.quantity = scaled.quantity.saturating_mul(spec.repeat as u64);
                    merge_consume(&mut plan.total_produce, &scaled);
                }
                plan.high_risk |= high_risk;
                let craft_body = match kind {
                    BatchKind::Disenchant => vec![loot_id.to_string()],
                    BatchKind::Open => consume.iter().map(|c| c.loot_name.clone()).collect(),
                    BatchKind::Reroll => Vec::new(),
                };
                plan.items.push(PlanItem {
                    loot_id: loot_id.to_string(),
                    recipe_name,
                    kind: kind.as_str().to_string(),
                    repeat: spec.repeat,
                    count_before: item.count,
                    max_repeat: item.count,
                    consume,
                    produce,
                    recipe_signature,
                    item_hash: hash,
                    craft_body,
                    group_loot_ids: Vec::new(),
                    high_risk,
                    value: item.value,
                });
            }
            Err((code, reason)) => {
                plan.rejected.push(RejectedPlanItem {
                    loot_id: loot_id.to_string(),
                    code,
                    reason,
                });
                per_item_fail = true;
            }
        }
    }
    // Affordability across the whole batch: shard counts per lootId are unique
    // already, so only currency consumption aggregates.
    for entry in &plan.total_consume {
        if entry.loot_name.starts_with("CURRENCY_") || entry.loot_name == OPEN_KEY_LOOT_ID {
            let balance = wallet.balance(&entry.loot_name);
            if balance < entry.quantity {
                plan.rejected.push(RejectedPlanItem {
                    loot_id: entry.loot_name.clone(),
                    code: LOOT_INSUFFICIENT.into(),
                    reason: format!(
                        "{}不足：当前 {}，需要 {}",
                        known_loot_name(&entry.loot_name).unwrap_or("货币"),
                        balance,
                        entry.quantity
                    ),
                });
                per_item_fail = true;
            }
        }
    }
    if !context.enabled {
        plan.rejected.push(RejectedPlanItem {
            loot_id: String::new(),
            code: LOOT_DISABLED.into(),
            reason: "客户端战利品功能未启用".into(),
        });
        per_item_fail = true;
    }
    if !context.phase_allowed {
        plan.rejected.push(RejectedPlanItem {
            loot_id: String::new(),
            code: LOOT_BLOCKED_PHASE.into(),
            reason: context
                .phase_reason
                .clone()
                .unwrap_or_else(|| "当前游戏阶段不允许操作".into()),
        });
        per_item_fail = true;
    }
    for item in &plan.items {
        if context.quarantined.contains(&item.loot_id) {
            plan.rejected.push(RejectedPlanItem {
                loot_id: item.loot_id.clone(),
                code: LOOT_OUTCOME_UNKNOWN.into(),
                reason: "该物品上次操作结果未知，正在隔离核对".into(),
            });
            per_item_fail = true;
        }
    }
    // Batch-level high risk: the summed value of all items also crosses the
    // threshold, not only individual items.
    if plan.total_value >= HIGH_RISK_VALUE {
        plan.high_risk = true;
    }
    plan.can_execute = !per_item_fail && !plan.items.is_empty();
    plan.plan_hash = if per_item_fail {
        String::new()
    } else {
        plan_hash(&item_hashes)
    };
    if plan.can_execute {
        plan.reason = "预览通过，可执行".into();
    } else if plan.reason.is_empty() {
        plan.reason = if plan.rejected.is_empty() {
            "没有可执行的项目".into()
        } else {
            "存在无法执行的项目".into()
        };
    }
    plan
}

/// Extracts the loot items reported as gained (`added` / `redeemed`) by a
/// craft response. For reroll and chest opening this is the random permanent
/// reward that was won; the list is merged by loot name in response order.
pub fn response_rewards(response: &Value) -> Vec<ConsumeView> {
    let mut rewards: Vec<ConsumeView> = Vec::new();
    let Some(object) = response.as_object() else {
        return rewards;
    };
    for section in ["added", "redeemed"] {
        let Some(entries) = object.get(section).and_then(Value::as_array) else {
            continue;
        };
        for entry in entries {
            let Some(player_loot) = entry.get("playerLoot") else {
                continue;
            };
            let loot_id = player_loot
                .get("lootId")
                .and_then(Value::as_str)
                .unwrap_or("");
            let loot_name = player_loot
                .get("lootName")
                .and_then(Value::as_str)
                .unwrap_or("");
            let name = if !loot_id.is_empty() {
                loot_id
            } else {
                loot_name
            };
            if name.is_empty() {
                continue;
            }
            let quantity = entry
                .get("deltaCount")
                .and_then(Value::as_i64)
                .map(|delta| delta.unsigned_abs())
                .unwrap_or(0);
            if quantity == 0 {
                continue;
            }
            if let Some(existing) = rewards.iter_mut().find(|item| item.loot_name == name) {
                existing.quantity = existing.quantity.saturating_add(quantity);
            } else {
                rewards.push(ConsumeView {
                    loot_name: name.to_string(),
                    quantity,
                });
            }
        }
    }
    rewards
}

/// Confirms the result of one craft from its HTTP response (primary evidence)
/// by checking that every expected consume/produce delta appears with the
/// right sign and magnitude. Returns `Some(true)` when the response confirms
/// the craft, `Some(false)` when the response clearly contradicts it (or is
/// empty/unparseable), and `None` when the response cannot be evaluated and a
/// readback is required.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CraftEvidence {
    Confirmed,
    Contradicted(String),
    Inconclusive(String),
}

fn delta_total(response: &Value, sections: &[&str], loot_name: &str) -> Option<i64> {
    let mut total = 0i64;
    let mut found = false;
    let prefix = format!("{loot_name}_");
    for section in sections {
        let Some(entries) = response.get(*section).and_then(Value::as_array) else {
            continue;
        };
        for entry in entries {
            let Some(player_loot) = entry.get("playerLoot") else {
                continue;
            };
            let loot_id = player_loot
                .get("lootId")
                .and_then(Value::as_str)
                .unwrap_or("");
            let name = player_loot
                .get("lootName")
                .and_then(Value::as_str)
                .unwrap_or("");
            let matches = loot_id == loot_name
                || name == loot_name
                || (!loot_id.is_empty() && loot_id.starts_with(&prefix));
            if !matches {
                continue;
            }
            if let Some(delta) = entry.get("deltaCount").and_then(Value::as_i64) {
                // `removed` entries carry the consumed magnitude regardless of
                // the sign convention the client uses; added/redeemed carry
                // the produced magnitude.
                total += delta.abs();
                found = true;
            }
        }
    }
    found.then_some(total)
}

/// Checks a successful craft response against the expected deltas.
///
/// The response is `LolLootPlayerLootUpdate { added, removed, redeemed }`
/// with `{deltaCount, playerLoot}` entries. Consumed items are matched in
/// `removed` by magnitude; produced items in `added`/`redeemed` by magnitude.
/// Signs are compared as magnitudes because the wire sign of a `removed`
/// deltaCount is not documented consistently across client versions.
pub fn verify_craft_response(
    response: &Value,
    consume: &[ConsumeView],
    produce: &[ConsumeView],
    repeat: u32,
) -> CraftEvidence {
    if !response.is_object() {
        return CraftEvidence::Inconclusive("响应不是 JSON 对象".into());
    }
    let has_any_section = ["added", "removed", "redeemed"]
        .iter()
        .any(|section| response.get(*section).and_then(Value::as_array).is_some());
    if !has_any_section {
        return CraftEvidence::Inconclusive("响应缺少 added/removed/redeemed 字段".into());
    }
    for entry in consume {
        let expected = entry.quantity as i64 * repeat as i64;
        match delta_total(response, &["removed"], &entry.loot_name) {
            Some(actual) if actual == expected => {}
            Some(actual) => {
                return CraftEvidence::Contradicted(format!(
                    "消耗 {} 预期 {}，响应为 {}",
                    entry.loot_name, expected, actual
                ))
            }
            None => {
                return CraftEvidence::Inconclusive(format!("响应未包含消耗项 {}", entry.loot_name))
            }
        }
    }
    for entry in produce {
        let expected = entry.quantity as i64 * repeat as i64;
        match delta_total(response, &["added", "redeemed"], &entry.loot_name) {
            Some(actual) if actual == expected => {}
            Some(actual) => {
                return CraftEvidence::Contradicted(format!(
                    "产出 {} 预期 {}，响应为 {}",
                    entry.loot_name, expected, actual
                ))
            }
            None => {
                return CraftEvidence::Inconclusive(format!("响应未包含产出项 {}", entry.loot_name))
            }
        }
    }
    CraftEvidence::Confirmed
}

/// Unsigned inequality readback check: the input count must have dropped by at
/// least the expected amount and every produced item / currency must have risen
/// by at least the expected amount. Exact equality is not required because the
/// client can settle other rewards at the same time.
pub fn verify_readback(
    before: &serde_json::Map<String, Value>,
    after: &serde_json::Map<String, Value>,
    consume: &[ConsumeView],
    produce: &[ConsumeView],
    repeat: u32,
) -> bool {
    let count_of = |map: &serde_json::Map<String, Value>, name: &str| -> Option<u64> {
        if let Some(entry) = map.get(name) {
            return entry.get("count").and_then(Value::as_u64);
        }
        // Currency may be reported under wallet-style keys; the map lookup
        // above is authoritative.
        None
    };
    for entry in consume {
        let expected = entry.quantity.saturating_mul(repeat as u64);
        let Some(before_count) = count_of(before, &entry.loot_name) else {
            return false;
        };
        let after_count = count_of(after, &entry.loot_name).unwrap_or(0);
        if before_count < after_count.saturating_add(expected) {
            return false;
        }
    }
    for entry in produce {
        let expected = entry.quantity.saturating_mul(repeat as u64);
        // Permanent rewards (upgrade results such as CHAMPION_107) are
        // delivered to the collection and do not appear in the loot map, so
        // the loot map can only prove the consumption side for them. Every
        // currency and every item the map already tracks must rise.
        let tracked = entry.loot_name.starts_with("CURRENCY_")
            || before.contains_key(&entry.loot_name)
            || after.contains_key(&entry.loot_name);
        if !tracked {
            continue;
        }
        let before_count = count_of(before, &entry.loot_name).unwrap_or(0);
        let Some(after_count) = count_of(after, &entry.loot_name) else {
            return false;
        };
        if after_count < before_count.saturating_add(expected) {
            return false;
        }
    }
    true
}

/// Child operation id: `loot:{batchId}:{sha256(lootId|recipeName)[..16]}`.
/// Bounded to 128 characters and independent of array position.
pub fn loot_operation_id(batch_id: &str, loot_id: &str, recipe_name: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!("{loot_id}|{recipe_name}").as_bytes());
    let digest = format!("{:x}", hasher.finalize());
    format!("loot:{batch_id}:{}", &digest[..16])
}

/// Rebuilds the batch hash from planned items (the same per-item hashes the
/// planner produced).
pub fn compute_plan_hash_for_items(items: &[PlanItem]) -> String {
    let hashes: Vec<String> = items.iter().map(|item| item.item_hash.clone()).collect();
    plan_hash(&hashes)
}

/// Batch execution progress event (`loot://progress`).
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LootProgress {
    pub batch_id: String,
    pub completed: usize,
    pub total: usize,
    pub current_loot_id: String,
    pub state: String,
    pub detail: String,
}

/// Result of one item inside a batch.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LootItemResult {
    pub loot_id: String,
    pub recipe_name: String,
    pub repeat: u32,
    /// completed | failed | unknown | skipped
    pub state: String,
    pub detail: String,
    pub count_before: u64,
    pub count_after: Option<u64>,
    /// Loot gained as reported by the craft response (for reroll and chest
    /// opening this is the random permanent reward that was won).
    #[serde(default)]
    pub rewards: Vec<ConsumeView>,
}

/// Result of a whole batch.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LootBatchResult {
    pub batch_id: String,
    pub kind: String,
    /// completed | partial | stopped | failed | unknown
    pub state: String,
    pub items: Vec<LootItemResult>,
    pub stopped_early: bool,
    pub plan_hash: String,
    pub detail: String,
    pub unknown_loot_ids: Vec<String>,
}

/// Fetches the loot map fresh from the LCU and parses it.
pub async fn fetch_map(
    session: &SessionManager,
) -> Result<serde_json::Map<String, Value>, CoreError> {
    let value = session.lcu_get_fresh(PLAYER_LOOT_MAP).await?;
    parse_loot_map(&value).map_err(|reason| CoreError::loot(LOOT_INVALID_ITEM, reason))
}

/// Fetches a player's recipes for one loot id fresh.
pub async fn fetch_recipes(
    session: &SessionManager,
    loot_id: &str,
) -> Result<Vec<Value>, CoreError> {
    if !valid_identifier(loot_id) {
        return Err(CoreError::loot(LOOT_INVALID_ITEM, "invalid loot id"));
    }
    let path = format!("/lol-loot/v1/recipes/initial-item/{loot_id}");
    let value = session.lcu_get_fresh(&path).await?;
    parse_recipes(&value).map_err(|reason| CoreError::loot(LOOT_INVALID_ITEM, reason))
}

/// Reads the game-flow phase and returns the normalized allowed phase.
pub async fn read_phase(session: &SessionManager) -> Result<Option<String>, CoreError> {
    let value = session
        .lcu_get_fresh(GAMEFLOW_PHASE)
        .await
        .map_err(|error| {
            CoreError::loot(LOOT_BLOCKED_PHASE, format!("无法读取游戏阶段：{error}"))
        })?;
    normalize_phase(&value).map_err(|reason| CoreError::loot(LOOT_BLOCKED_PHASE, reason))
}

/// Reads `/lol-loot/v1/enabled`: explicit false refuses, 404 is tolerated.
pub async fn read_enabled(session: &SessionManager) -> Result<bool, CoreError> {
    match session.lcu_get_fresh(LOOT_ENABLED).await {
        Ok(Value::Bool(false)) => Ok(false),
        Ok(Value::Null) | Ok(_) => Ok(true),
        Err(error) if error.to_string().contains("404") => Ok(true),
        Err(error) => Err(CoreError::loot(
            LOOT_INVALID_ITEM,
            format!("无法读取战利品启用状态：{error}"),
        )),
    }
}

/// Reads the item's recipes and returns the UI items from the loot map.
pub async fn recipes(session: &SessionManager, loot_id: &str) -> Result<LootRecipes, CoreError> {
    if !valid_identifier(loot_id) {
        return Err(CoreError::loot(LOOT_INVALID_ITEM, "invalid loot id"));
    }
    let map = fetch_map(session).await?;
    let raw = map
        .get(loot_id)
        .ok_or_else(|| CoreError::loot(LOOT_INVALID_ITEM, "loot item is not in the live map"))?;
    let item = build_item_view(raw)
        .ok_or_else(|| CoreError::loot(LOOT_INVALID_ITEM, "loot item could not be parsed"))?;
    let raw_recipes = fetch_recipes(session, loot_id).await?;
    let views = build_recipe_views(&item, &raw_recipes);
    Ok(LootRecipes {
        loot_id: loot_id.to_string(),
        recipes: views,
    })
}

/// Error returned by the transport: a typed HTTP status (when the request
/// reached the server) plus a message. Only a genuine 4xx status may be
/// treated as an explicit rejection; everything else is an unknown outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LootTransportError {
    pub status: Option<u16>,
    pub message: String,
}

impl LootTransportError {
    pub fn new(status: Option<u16>, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    pub fn is_explicit_4xx(&self) -> bool {
        matches!(self.status, Some(400..=499))
    }
}

impl std::fmt::Display for LootTransportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

/// Transport used by the batch executor so tests can script outcomes without
/// touching a live client. The production implementation calls the LCU with a
/// fresh read (never the read cache) for every confirmation/readback.
#[async_trait::async_trait]
pub trait LootTransport: Send + Sync {
    async fn get_json(&self, path: &str) -> Result<Value, LootTransportError>;
    async fn post_json(&self, path: &str, body: &Value) -> Result<Value, LootTransportError>;
    async fn sleep_ms(&self, millis: u64);
}

/// Live LCU-backed transport.
pub struct LiveLootTransport {
    session: Arc<SessionManager>,
}

impl LiveLootTransport {
    pub fn new(session: Arc<SessionManager>) -> Self {
        Self { session }
    }
}

#[async_trait::async_trait]
impl LootTransport for LiveLootTransport {
    async fn get_json(&self, path: &str) -> Result<Value, LootTransportError> {
        let lcu = self
            .session
            .lcu()
            .await
            .ok_or_else(|| LootTransportError::new(None, "LCU is not connected"))?;
        lcu.get_json_fresh(path).await.map_err(|error| {
            LootTransportError::new(
                error.status().map(|status| status.as_u16()),
                error.to_string(),
            )
        })
    }

    async fn post_json(&self, path: &str, body: &Value) -> Result<Value, LootTransportError> {
        let lcu = self
            .session
            .lcu()
            .await
            .ok_or_else(|| LootTransportError::new(None, "LCU is not connected"))?;
        lcu.post_json(path, Some(body.clone()))
            .await
            .map_err(|error| {
                LootTransportError::new(
                    error.status().map(|status| status.as_u16()),
                    error.to_string(),
                )
            })
    }

    async fn sleep_ms(&self, millis: u64) {
        tokio::time::sleep(std::time::Duration::from_millis(millis)).await;
    }
}

/// Reads the live recipe list for a loot id through the transport.
pub async fn transport_recipes(
    transport: &dyn LootTransport,
    loot_id: &str,
) -> Result<Vec<Value>, String> {
    let path = format!("/lol-loot/v1/recipes/initial-item/{loot_id}");
    let value = transport
        .get_json(&path)
        .await
        .map_err(|error| error.message)?;
    parse_recipes(&value)
}

/// Reads and normalizes the game-flow phase through the transport. `Err`
/// means the phase could not be determined and the craft must not proceed.
pub async fn transport_phase(transport: &dyn LootTransport) -> Result<Option<String>, String> {
    let value = transport
        .get_json(GAMEFLOW_PHASE)
        .await
        .map_err(|error| error.message)?;
    normalize_phase(&value)
}

/// Reads `/lol-loot/v1/enabled` through the transport: explicit false
/// refuses; a genuine HTTP 404 is tolerated as enabled (the route is
/// optional); any other read failure is an error (fail closed).
pub async fn transport_enabled(transport: &dyn LootTransport) -> Result<bool, String> {
    match transport.get_json(LOOT_ENABLED).await {
        Ok(Value::Bool(false)) => Ok(false),
        Ok(_) => Ok(true),
        Err(error) if error.status == Some(404) => Ok(true),
        Err(error) => Err(error.message),
    }
}

/// Reads and parses the loot map through the transport.
pub async fn transport_map(
    transport: &dyn LootTransport,
) -> Result<serde_json::Map<String, Value>, String> {
    let value = transport
        .get_json(PLAYER_LOOT_MAP)
        .await
        .map_err(|error| error.message)?;
    parse_loot_map(&value)
}

/// Builds the live overview through the transport (used by the Tauri command
/// and tests in place of a real client).
pub async fn overview_from_transport(
    transport: &dyn LootTransport,
    quarantined: &[String],
) -> Result<LootOverview, CoreError> {
    let map = transport_map(transport)
        .await
        .map_err(|error| CoreError::loot(LOOT_STALE_STATE, error))?;
    Ok(build_overview(transport, &map, quarantined).await)
}

/// Builds the overview from an already-fetched map snapshot, so the caller can
/// reconcile quarantines against the exact same snapshot the overview shows.
pub async fn build_overview(
    transport: &dyn LootTransport,
    map: &serde_json::Map<String, Value>,
    quarantined: &[String],
) -> LootOverview {
    let wallet = LootWallet::from_map(map);
    let mut items = Vec::new();
    for raw in map.values() {
        if let Some(view) = build_item_view(raw) {
            items.push(view);
        }
    }
    // Detect OPEN recipes (single-slot chests) and reroll availability from
    // the live recipe list so the page can offer one-click open / 三合一.
    let mut chest_ids: Vec<String> = items
        .iter()
        .filter(|item| item.loot_type == "CHEST")
        .map(|item| item.loot_id.clone())
        .collect();
    chest_ids.truncate(64);
    for loot_id in chest_ids {
        if let Ok(recipes) = transport_recipes(transport, &loot_id).await {
            if let Some(index) = items.iter().position(|item| item.loot_id == loot_id) {
                let item = &items[index];
                if let Some(recipe) = recipes
                    .iter()
                    .find(|recipe| read_string(recipe, "type") == "OPEN")
                {
                    let (ok, _) = validate_open_recipe(item, recipe, &loot_id);
                    if ok {
                        items[index].open_eligible = true;
                        items[index].open_recipe_name = read_string(recipe, "recipeName");
                    }
                }
            }
        }
    }
    let mut reroll_sets: HashSet<String> = HashSet::new();
    let mut shard_ids: Vec<String> = items
        .iter()
        .filter(|item| DISENCHANT_TYPES.contains(&item.loot_type.as_str()))
        .map(|item| item.loot_id.clone())
        .collect();
    shard_ids.truncate(64);
    for loot_id in shard_ids {
        if let Ok(recipes) = transport_recipes(transport, &loot_id).await {
            if let Some(index) = items.iter().position(|item| item.loot_id == loot_id) {
                let item = &items[index];
                if recipes.iter().any(|recipe| {
                    let (ok, _) = validate_reroll_recipe(item, recipe, &loot_id);
                    ok
                }) {
                    reroll_sets.insert(item.loot_type.clone());
                }
            }
        }
    }
    let mut family_counts: std::collections::HashMap<String, u64> =
        std::collections::HashMap::new();
    for item in &items {
        if item.disenchant_eligible {
            *family_counts.entry(item.loot_type.clone()).or_insert(0) += item.count;
        }
    }
    for item in &mut items {
        if reroll_sets.contains(&item.loot_type) && item.disenchant_eligible {
            item.reroll_eligible = family_counts.get(&item.loot_type).copied().unwrap_or(0) >= 3;
        }
    }
    items.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| a.loot_id.cmp(&b.loot_id))
    });
    let mut warnings = Vec::new();
    let phase = match transport_phase(transport).await {
        Ok(phase) => phase,
        Err(reason) => {
            warnings.push(format!("无法读取对局阶段：{reason}"));
            None
        }
    };
    let enabled = match transport_enabled(transport).await {
        Ok(value) => value,
        Err(error) => {
            warnings.push(format!("无法读取战利品启用状态：{error}"));
            false
        }
    };
    LootOverview {
        items,
        wallet,
        warnings,
        connected: true,
        enabled,
        phase,
        quarantined: quarantined.to_vec(),
    }
}

/// Builds the recipes view for one loot id through the transport.
pub async fn recipes_from_transport(
    transport: &dyn LootTransport,
    loot_id: &str,
) -> Result<LootRecipes, CoreError> {
    if !valid_identifier(loot_id) {
        return Err(CoreError::loot(LOOT_INVALID_ITEM, "invalid loot id"));
    }
    let map = transport_map(transport)
        .await
        .map_err(|error| CoreError::loot(LOOT_STALE_STATE, error))?;
    let raw = map
        .get(loot_id)
        .ok_or_else(|| CoreError::loot(LOOT_INVALID_ITEM, "loot item is not in the live map"))?;
    let item = build_item_view(raw)
        .ok_or_else(|| CoreError::loot(LOOT_INVALID_ITEM, "loot item could not be parsed"))?;
    let raw_recipes = transport_recipes(transport, loot_id)
        .await
        .map_err(|error| CoreError::loot(LOOT_INVALID_ITEM, error))?;
    let views = build_recipe_views(&item, &raw_recipes);
    Ok(LootRecipes {
        loot_id: loot_id.to_string(),
        recipes: views,
    })
}

/// Builds a plan from the transport's current snapshot for previews and the
/// write path's preflight.
pub async fn plan_from_transport(
    transport: &dyn LootTransport,
    kind: BatchKind,
    specs: &[LootCraftSpec],
    quarantined: &[String],
) -> Result<CraftPlan, CoreError> {
    let map = transport_map(transport)
        .await
        .map_err(|error| CoreError::loot(LOOT_STALE_STATE, error))?;
    plan_with_map(transport, &map, kind, specs, quarantined).await
}

/// Builds a plan from an already-fetched map snapshot (used by the preview
/// command so quarantine reconciliation and planning share one snapshot).
pub async fn plan_with_map(
    transport: &dyn LootTransport,
    map: &serde_json::Map<String, Value>,
    kind: BatchKind,
    specs: &[LootCraftSpec],
    quarantined: &[String],
) -> Result<CraftPlan, CoreError> {
    let mut recipes = std::collections::HashMap::new();
    let mut failed: Option<(String, String)> = None;
    for spec in specs {
        let loot_id = spec.loot_id.trim().to_string();
        if !valid_identifier(&loot_id) {
            failed = Some((LOOT_INVALID_ITEM.to_string(), "物品标识非法".into()));
            break;
        }
        if recipes.contains_key(&loot_id) {
            continue;
        }
        match transport_recipes(transport, &loot_id).await {
            Ok(list) => {
                recipes.insert(loot_id, list);
            }
            Err(error) => {
                failed = Some((
                    LOOT_INVALID_ITEM.to_string(),
                    format!("读取配方失败：{error}"),
                ));
                break;
            }
        }
    }
    if let Some((code, reason)) = failed {
        return Err(CoreError::loot(code, reason));
    }
    let (phase_allowed, phase_reason) = match transport_phase(transport).await {
        Ok(_) => (true, None),
        Err(reason) => (false, Some(reason)),
    };
    let enabled = match transport_enabled(transport).await {
        Ok(value) => value,
        Err(reason) => return Err(CoreError::loot(LOOT_STALE_STATE, reason)),
    };
    let context = PlanContext {
        map: map.clone(),
        recipes,
        phase_allowed,
        phase_reason,
        enabled,
        quarantined: quarantined.iter().cloned().collect::<HashSet<_>>(),
    };
    Ok(plan_batch(&context, kind, specs))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAP: &str = include_str!("../tests/fixtures/loot/player_loot_map_sanitized.json");
    const RECIPES: &str = include_str!("../tests/fixtures/loot/recipes_sanitized.json");

    fn fixture_map() -> serde_json::Map<String, Value> {
        serde_json::from_str::<Value>(MAP)
            .unwrap()
            .as_object()
            .unwrap()
            .clone()
    }

    fn fixture_recipes() -> Value {
        serde_json::from_str(RECIPES).unwrap()
    }

    #[test]
    fn loot_map_and_recipes_parse_from_fixtures() {
        let map = fixture_map();
        assert!(map.contains_key("CHAMPION_RENTAL_90001"));
        assert_eq!(LootWallet::from_map(&map).champion, 12_000);
        let recipes = fixture_recipes();
        assert!(recipes["champion_rental_90001"].as_array().is_some());
    }

    #[test]
    fn parses_v1_v2_and_array_maps() {
        let map = fixture_map();
        let v2 = json!({"playerLoot": map, "version": "2"});
        assert_eq!(parse_loot_map(&v2).unwrap().len(), map.len());
        let array = json!([{"lootId": "A_1", "count": 1}]);
        assert_eq!(parse_loot_map(&array).unwrap().len(), 1);
        assert!(parse_loot_map(&json!({"playerLoot": 3})).is_err());
        assert!(parse_loot_map(&json!({})).is_err());
        assert!(parse_loot_map(&json!(null)).is_err());
    }

    #[test]
    fn tags_parse_comma_pipe_and_whitespace() {
        assert_eq!(
            parse_tags("prestige, nodisenchant"),
            vec!["prestige", "nodisenchant"]
        );
        assert_eq!(parse_tags("A|B C"), vec!["a", "b", "c"]);
        assert!(parse_tags("").is_empty());
    }

    #[test]
    fn known_entries_get_official_names_and_verified_icons() {
        assert_eq!(known_loot_name("CURRENCY_champion"), Some("蓝色精萃"));
        assert_eq!(known_loot_name("CURRENCY_cosmetic"), Some("橙色精萃"));
        assert_eq!(known_loot_name("CURRENCY_mythic"), Some("神话精萃"));
        assert_eq!(known_loot_name("MATERIAL_key"), Some("海克斯科技钥匙"));
        assert_eq!(
            known_loot_name("CHEST_champion_mastery"),
            Some("英雄成就宝箱")
        );
        assert_eq!(known_loot_name("CHAMPION_RENTAL_90001"), None);

        // The live map carries no localizedName/itemDesc for these entries;
        // the view falls back to the verified Chinese name.
        let mut raw = json!({
            "lootId": "CURRENCY_champion",
            "type": "CURRENCY",
            "count": 12000,
            "localizedName": "",
            "itemDesc": "",
            "tilePath": "/fe/lol-loot/assets/loot_item_icons/currency_champion.png",
            "splashPath": "/fe/lol-loot/assets/loot_item_icons/currency_champion.png"
        });
        let view = build_item_view(&raw).unwrap();
        assert_eq!(view.name, "蓝色精萃");
        // Verified game-data icon comes first, the 404 /fe path stays as a
        // later fallback only.
        assert_eq!(
            view.icon_paths.first().map(String::as_str),
            Some("/lol-game-data/assets/ASSETS/Loot/currency_champion.png")
        );
        assert!(view
            .icon_paths
            .iter()
            .all(|path| normalize_loot_asset_path(path).is_some()));

        raw["lootId"] = json!("MATERIAL_key");
        raw["lootName"] = json!("MATERIAL_key");
        raw["type"] = json!("MATERIAL");
        raw["tilePath"] = json!("/fe/lol-loot/assets/loot_item_icons/material_key.png");
        let key = build_item_view(&raw).unwrap();
        assert_eq!(key.name, "海克斯科技钥匙");
        assert_eq!(
            key.icon_paths.first().map(String::as_str),
            Some("/lol-game-data/assets/ASSETS/Loot/hextechkey_490x490reward.png")
        );

        raw["lootId"] = json!("CHEST_champion_mastery");
        raw["lootName"] = json!("CHEST_champion_mastery");
        raw["type"] = json!("CHEST");
        raw["tilePath"] = json!("/fe/lol-loot/assets/loot_item_icons/chest_champion_mastery.png");
        let chest = build_item_view(&raw).unwrap();
        assert_eq!(chest.name, "英雄成就宝箱");
        assert_eq!(
            chest.icon_paths.first().map(String::as_str),
            Some("/lol-game-data/assets/ASSETS/Loot/chest_generic.png")
        );
        assert!(chest.disenchant_reasons[0].contains("宝箱"));
        assert!(!chest.disenchant_reasons[0].contains("CHEST"));
    }

    #[test]
    fn unidentified_shapes_are_rejected() {
        let map = fixture_map();
        let raw = map.get("CHEST_sample").unwrap();
        let view = build_item_view(raw).unwrap();
        assert!(!view.disenchant_eligible);
    }

    #[test]
    fn disenchant_profile_accepts_rental_and_rejects_permanent() {
        let map = fixture_map();
        let shard = build_item_view(map.get("CHAMPION_RENTAL_90001").unwrap()).unwrap();
        assert!(shard.disenchant_eligible);
        let recipe = &fixture_recipes()["champion_rental_90001"][1];
        let (ok, why) = validate_disenchant_recipe(&shard, recipe, "CHAMPION_RENTAL_90001");
        assert!(ok, "{why:?}");
        let skin = build_item_view(map.get("CHAMPION_SKIN_RENTAL_90003").unwrap()).unwrap();
        let recipe = &fixture_recipes()["skin_rental_90003"][2];
        let (ok, why) = validate_disenchant_recipe(&skin, recipe, "CHAMPION_SKIN_RENTAL_90003");
        assert!(ok, "{why:?}");
    }

    #[test]
    fn unknown_and_read_only_recipe_types_degrade() {
        let map = fixture_map();
        let chest = build_item_view(map.get("CHEST_sample").unwrap()).unwrap();
        let views = build_recipe_views(
            &chest,
            &fixture_recipes()["chest_sample"]
                .as_array()
                .unwrap()
                .clone(),
        );
        // The sanitized chest fixture is a two-slot OPEN recipe (chest + key),
        // which is accepted by the open profile with the key as second
        // consumed item.
        assert_eq!(views[0].supported_kind, "open");
        assert!(views[0].supported);
        assert_eq!(
            views[0]
                .consume
                .iter()
                .map(|c| c.loot_name.as_str())
                .collect::<Vec<_>>(),
            vec!["CHEST_sample", "MATERIAL_key"]
        );
        let mut unknown = views[0].clone();
        unknown.recipe_type = "MADE_UP".into();
        let raw = json!([{"recipeName": "X", "type": "MADE_UP", "slots": [], "outputs": []}]);
        let views = build_recipe_views(&chest, raw.as_array().unwrap());
        assert_eq!(views[0].supported_kind, "unsupported");
        assert!(!views[0].supported);
    }

    #[test]
    fn live_chest_plus_key_open_recipe_is_open_eligible() {
        // Live shape of CHEST_champion_mastery: one OPEN recipe with the chest
        // and a MATERIAL_key slot. This must classify as open, not as an
        // unsupported/non-disenchantable item.
        let map = fixture_map();
        let chest = build_item_view(map.get("CHEST_sample").unwrap()).unwrap();
        let recipe = json!({
            "recipeName": "CHEST_champion_mastery_OPEN",
            "type": "OPEN",
            "crafterName": "open_cm",
            "singleOpen": false,
            "displayCategories": "CHEST",
            "slots": [
                {"lootIds": ["CHEST_sample"], "quantity": 1, "slotNumber": 0, "tags": ""},
                {"lootIds": ["MATERIAL_key"], "quantity": 1, "slotNumber": 1, "tags": ""}
            ],
            "outputs": []
        });
        let (ok, why) = validate_open_recipe(&chest, &recipe, "CHEST_sample");
        assert!(ok, "{why:?}");
        let views = build_recipe_views(&chest, &[recipe]);
        assert_eq!(views[0].supported_kind, "open");
        assert!(views[0].supported);
        assert_eq!(
            views[0]
                .consume
                .iter()
                .map(|c| c.loot_name.as_str())
                .collect::<Vec<_>>(),
            vec!["CHEST_sample", "MATERIAL_key"]
        );
    }

    #[test]
    fn phase_normalization_allows_none_and_blocked_phases() {
        assert_eq!(normalize_phase(&Value::Null).unwrap(), None);
        assert_eq!(normalize_phase(&json!("")).unwrap(), None);
        assert_eq!(normalize_phase(&json!("None")).unwrap(), None);
        assert_eq!(
            normalize_phase(&json!("Lobby")).unwrap(),
            Some("Lobby".into())
        );
        assert!(normalize_phase(&json!("InProgress")).is_err());
        assert!(normalize_phase(&json!(3)).is_err());
    }

    #[test]
    fn plan_batch_builds_disenchant_plan_and_hash_is_wallet_independent() {
        let map = fixture_map();
        let recipes = fixture_recipes();
        let mut recipe_map = std::collections::HashMap::new();
        recipe_map.insert(
            "CHAMPION_RENTAL_90001".to_string(),
            recipes["champion_rental_90001"].as_array().unwrap().clone(),
        );
        let context = PlanContext {
            map: map.clone(),
            recipes: recipe_map.clone(),
            phase_allowed: true,
            phase_reason: None,
            enabled: true,
            quarantined: Default::default(),
        };
        let plan = plan_batch(
            &context,
            BatchKind::Disenchant,
            &[LootCraftSpec::new("CHAMPION_RENTAL_90001", 1)],
        );
        assert!(plan.can_execute, "{:?}", plan.rejected);
        assert_eq!(plan.items[0].recipe_name, "CHAMPION_RENTAL_disenchant");
        assert_eq!(
            plan.total_produce,
            vec![ConsumeView {
                loot_name: "CURRENCY_champion".into(),
                quantity: 960
            }]
        );

        // Changing the wallet must not change the plan hash.
        let mut other_map = map.clone();
        other_map.get_mut("CURRENCY_champion").unwrap()["count"] = json!(999_999);
        let other = plan_batch(
            &PlanContext {
                map: other_map,
                ..context
            },
            BatchKind::Disenchant,
            &[LootCraftSpec::new("CHAMPION_RENTAL_90001", 1)],
        );
        assert_eq!(plan.plan_hash, other.plan_hash);
    }

    #[test]
    fn plan_batch_rejects_duplicates_and_bad_repeat() {
        let map = fixture_map();
        let mut recipe_map = std::collections::HashMap::new();
        recipe_map.insert(
            "CHAMPION_RENTAL_90001".to_string(),
            fixture_recipes()["champion_rental_90001"]
                .as_array()
                .unwrap()
                .clone(),
        );
        let context = PlanContext {
            map,
            recipes: recipe_map,
            phase_allowed: true,
            phase_reason: None,
            enabled: true,
            quarantined: Default::default(),
        };
        let plan = plan_batch(
            &context,
            BatchKind::Disenchant,
            &[
                LootCraftSpec::new("CHAMPION_RENTAL_90001", 1),
                LootCraftSpec::new("CHAMPION_RENTAL_90001", 1),
            ],
        );
        assert!(!plan.can_execute);
        assert!(plan
            .rejected
            .iter()
            .any(|item| item.code == LOOT_DUPLICATE_ITEM));
    }

    #[test]
    fn response_evidence_and_readback_inequality() {
        let response = json!({
            "added": [{"deltaCount": 960, "playerLoot": {"lootName": "CURRENCY_champion", "count": 12960}}],
            "removed": [{"deltaCount": -1, "playerLoot": {"lootName": "CHAMPION_RENTAL_90001", "count": 0}}],
            "redeemed": []
        });
        let consume = vec![ConsumeView {
            loot_name: "CHAMPION_RENTAL_90001".into(),
            quantity: 1,
        }];
        let produce = vec![ConsumeView {
            loot_name: "CURRENCY_champion".into(),
            quantity: 960,
        }];
        assert_eq!(
            verify_craft_response(&response, &consume, &produce, 1),
            CraftEvidence::Confirmed
        );
        let wrong = json!({"added": [], "removed": [], "redeemed": []});
        assert!(matches!(
            verify_craft_response(&wrong, &consume, &produce, 1),
            CraftEvidence::Inconclusive(_)
        ));

        let before = fixture_map();
        let mut after = before.clone();
        after.get_mut("CHAMPION_RENTAL_90001").unwrap()["count"] = json!(0);
        after.get_mut("CURRENCY_champion").unwrap()["count"] = json!(12960);
        assert!(verify_readback(&before, &after, &consume, &produce, 1));
        // An additional unrelated gain still counts as success (inequality).
        after.get_mut("CURRENCY_champion").unwrap()["count"] = json!(13960);
        assert!(verify_readback(&before, &after, &consume, &produce, 1));
        // A smaller gain does not.
        after.get_mut("CURRENCY_champion").unwrap()["count"] = json!(12001);
        assert!(!verify_readback(&before, &after, &consume, &produce, 1));
    }

    #[test]
    fn loot_asset_paths_reject_traversal_and_accept_known_prefixes() {
        assert!(normalize_loot_asset_path(
            "/lol-game-data/assets/ASSETS/Loot/currency_champion.png"
        )
        .is_some());
        assert!(normalize_loot_asset_path(
            "/fe/lol-loot/assets/loot_item_icons/currency_champion.png"
        )
        .is_some());
        for bad in [
            "/lol-game-data/assets/../secret.png",
            "/lol-game-data/assets/..%2fsecret.png",
            "/lol-game-data/assets/a\\b.png",
            "/lol-game-data/assets//a.png",
            "/lol-game-data/assets/a.png?x=1",
            "/lol-game-data/assets/a.png#frag",
            "/lol-game-data/assets/script.js",
            "https://example.com/a.png",
            "/other/prefix/a.png",
        ] {
            assert!(normalize_loot_asset_path(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn hostile_recipe_name_is_rejected_and_never_validated() {
        let raw: Value = serde_json::from_str(include_str!(
            "../tests/fixtures/loot/negative/recipe_hostile_name.json"
        ))
        .unwrap();
        let recipes = parse_recipes(&raw);
        assert!(recipes.is_err(), "hostile recipeName must fail parsing");
        // Even bypassing parse_recipes, the validator rejects it.
        let map = fixture_map();
        let shard = build_item_view(map.get("CHAMPION_RENTAL_90001").unwrap()).unwrap();
        let recipe = &raw.as_array().unwrap()[0];
        let (ok, _) = validate_disenchant_recipe(&shard, recipe, "CHAMPION_RENTAL_90001");
        assert!(!ok);
    }

    #[test]
    fn permanent_item_with_complete_fields_is_still_rejected() {
        let raw: Value = serde_json::from_str(include_str!(
            "../tests/fixtures/loot/negative/player_loot_map_permanent.json"
        ))
        .unwrap();
        let map = raw.as_object().unwrap();
        let item = build_item_view(map.get("CHAMPION_19").unwrap()).unwrap();
        assert!(!item.disenchant_eligible);
        let mut recipe = fixture_recipes()["champion_rental_90001"][1].clone();
        recipe["recipeName"] = json!("CHAMPION_disenchant");
        recipe["slots"][0]["lootIds"] = json!(["CHAMPION_19"]);
        recipe["outputs"][0]["quantity"] = json!(90);
        let (ok, why) = validate_disenchant_recipe(&item, &recipe, "CHAMPION_19");
        assert!(!ok, "{why:?}");
        assert!(why.iter().any(|reason| reason.contains("类型")));
    }

    #[test]
    fn prestige_and_nodisenchant_tags_reject_disenchant() {
        let map = fixture_map();
        let tagged = build_item_view(map.get("CHAMPION_RENTAL_90002").unwrap()).unwrap();
        assert!(!tagged.disenchant_eligible);
        let recipe = &fixture_recipes()["champion_rental_90001"][1];
        let (ok, why) = validate_disenchant_recipe(&tagged, recipe, "CHAMPION_RENTAL_90002");
        assert!(!ok, "{why:?}");
    }

    #[test]
    fn unknown_recipe_type_and_unknown_item_type_degrade() {
        let raw: Value = serde_json::from_str(include_str!(
            "../tests/fixtures/loot/negative/recipe_unknown_type.json"
        ))
        .unwrap();
        let map = fixture_map();
        let shard = build_item_view(map.get("CHAMPION_RENTAL_90001").unwrap()).unwrap();
        let views = build_recipe_views(&shard, raw.as_array().unwrap());
        assert_eq!(views[0].supported_kind, "unsupported");
        assert!(!views[0].supported);
        let unk: Value = serde_json::from_str(include_str!(
            "../tests/fixtures/loot/negative/player_loot_map_unknown_type.json"
        ))
        .unwrap();
        let item = build_item_view(unk.as_object().unwrap().get("MYSTERY_1").unwrap()).unwrap();
        assert!(!item.disenchant_eligible);
    }

    #[test]
    fn v2_map_fixture_parses_and_owned_shard_is_disenchantable() {
        let raw: Value = serde_json::from_str(include_str!(
            "../tests/fixtures/loot/negative/player_loot_map_v2.json"
        ))
        .unwrap();
        let map = parse_loot_map(&raw).unwrap();
        assert_eq!(map.len(), 7);
        let owned: Value = serde_json::from_str(include_str!(
            "../tests/fixtures/loot/negative/player_loot_map_owned_shard.json"
        ))
        .unwrap();
        let item = build_item_view(
            owned
                .as_object()
                .unwrap()
                .get("CHAMPION_RENTAL_90009")
                .unwrap(),
        )
        .unwrap();
        assert!(item.disenchant_eligible);
        assert_eq!(item.redeemable_status, "ALREADY_OWNED");
    }

    #[test]
    fn batch_total_value_triggers_high_risk_even_when_each_item_is_below() {
        // Five low-value items whose summed value crosses the threshold while
        // no single item does (2100 each, total 10500).
        let mut map = fixture_map();
        let mut recipe_map = std::collections::HashMap::new();
        let template = fixture_recipes()["champion_rental_90001"]
            .as_array()
            .unwrap()
            .clone();
        for index in 0..5 {
            let id = format!("CHAMPION_RENTAL_9100{index}");
            let mut item = map.get("CHAMPION_RENTAL_90001").unwrap().clone();
            item["lootId"] = json!(id);
            item["lootName"] = json!(id);
            item["value"] = json!(2100);
            item["count"] = json!(1);
            map.insert(id.clone(), item);
            let mut list = template.clone();
            list[1]["slots"][0]["lootIds"] = json!([id]);
            recipe_map.insert(id, list);
        }
        let context = PlanContext {
            map,
            recipes: recipe_map,
            phase_allowed: true,
            phase_reason: None,
            enabled: true,
            quarantined: Default::default(),
        };
        let specs: Vec<LootCraftSpec> = (0..5)
            .map(|index| LootCraftSpec::new(&format!("CHAMPION_RENTAL_9100{index}"), 1))
            .collect();
        let plan = plan_batch(&context, BatchKind::Disenchant, &specs);
        assert!(plan.can_execute, "{:?}", plan.rejected);
        assert_eq!(plan.total_value, 10_500);
        assert!(plan.items.iter().all(|item| !item.high_risk));
        assert!(plan.high_risk);
    }

    #[test]
    fn read_only_recipe_family_reason_points_to_the_client() {
        let map = fixture_map();
        let shard = build_item_view(map.get("CHAMPION_RENTAL_90001").unwrap()).unwrap();
        let raw_recipes = json!([{
            "recipeName": "CHAMPION_REDEEM",
            "type": "REDEEM",
            "slots": [],
            "outputs": []
        }]);
        let mut recipe_map = std::collections::HashMap::new();
        recipe_map.insert(
            "CHAMPION_RENTAL_90001".to_string(),
            raw_recipes.as_array().unwrap().clone(),
        );
        let context = PlanContext {
            map,
            recipes: recipe_map,
            phase_allowed: true,
            phase_reason: None,
            enabled: true,
            quarantined: Default::default(),
        };
        let plan = plan_batch(
            &context,
            BatchKind::Disenchant,
            &[LootCraftSpec::new("CHAMPION_RENTAL_90001", 1)],
        );
        assert!(!plan.can_execute);
        let rejected = plan.rejected.first().expect("rejected item");
        assert_eq!(rejected.code, LOOT_NOT_ALLOWED);
        assert!(
            rejected.reason.contains("请在客户端操作"),
            "{}",
            rejected.reason
        );
        let views = build_recipe_views(&shard, raw_recipes.as_array().unwrap());
        assert_eq!(views[0].supported_kind, "read_only");
        assert!(!views[0].supported);
    }

    #[test]
    fn open_repeat_is_capped_to_one_but_disenchant_repeat_is_not() {
        let map = fixture_map();
        let recipes = fixture_recipes();
        let mut recipe_map = std::collections::HashMap::new();
        recipe_map.insert(
            "CHAMPION_RENTAL_90001".to_string(),
            recipes["champion_rental_90001"].as_array().unwrap().clone(),
        );
        let context = PlanContext {
            map,
            recipes: recipe_map,
            phase_allowed: true,
            phase_reason: None,
            enabled: true,
            quarantined: Default::default(),
        };
        let disenchant = plan_batch(
            &context,
            BatchKind::Disenchant,
            &[LootCraftSpec::new("CHAMPION_RENTAL_90001", 2)],
        );
        assert!(!disenchant.can_execute);
        // Two copies requested while the fixture holds one: insufficient, not
        // the repeat cap.
        assert!(disenchant
            .rejected
            .iter()
            .any(|item| item.code == LOOT_INSUFFICIENT));
        let open = plan_batch(
            &context,
            BatchKind::Open,
            &[LootCraftSpec::new("CHEST_sample", 2)],
        );
        assert!(open
            .rejected
            .iter()
            .any(|item| item.code == LOOT_INVALID_ITEM));
    }

    #[test]
    fn open_profile_accepts_single_slot_chest_and_rejects_multi_slot() {
        let mut map = fixture_map();
        let mut chest = map.get("CHEST_sample").unwrap().clone();
        chest["lootId"] = json!("CHEST_live_1");
        chest["lootName"] = json!("CHEST_live_1");
        map.insert("CHEST_live_1".to_string(), chest);
        let item = build_item_view(map.get("CHEST_live_1").unwrap()).unwrap();
        let single = json!([{
            "recipeName": "CHEST_live_1_OPEN",
            "type": "OPEN",
            "singleOpen": false,
            "slots": [{"slotNumber": 0, "lootIds": ["CHEST_live_1"], "quantity": 1, "tags": ""}],
            "outputs": []
        }]);
        let (ok, why) = validate_open_recipe(&item, &single[0], "CHEST_live_1");
        assert!(ok, "{why:?}");
        let views = build_recipe_views(&item, single.as_array().unwrap());
        assert_eq!(views[0].supported_kind, "open");
        assert!(views[0].supported);

        // The two-slot chest+key fixture is accepted and consumes the key.
        let chest_fixture = build_item_view(map.get("CHEST_sample").unwrap()).unwrap();
        let multi = &fixture_recipes()["chest_sample"][0];
        let (ok, why) = validate_open_recipe(&chest_fixture, multi, "CHEST_sample");
        assert!(ok, "{why:?}");
        let key_plan = plan_batch(
            &PlanContext {
                map: map.clone(),
                recipes: {
                    let mut map = std::collections::HashMap::new();
                    map.insert(
                        "CHEST_sample".to_string(),
                        fixture_recipes()["chest_sample"]
                            .as_array()
                            .unwrap()
                            .clone(),
                    );
                    map
                },
                phase_allowed: true,
                phase_reason: None,
                enabled: true,
                quarantined: Default::default(),
            },
            BatchKind::Open,
            &[LootCraftSpec::new("CHEST_sample", 1)],
        );
        assert!(key_plan.can_execute, "{:?}", key_plan.rejected);
        assert_eq!(
            key_plan.items[0].craft_body,
            vec!["CHEST_sample".to_string(), "MATERIAL_key".to_string()]
        );
        // A key slot with anything other than the generic key is rejected.
        let mut bad_key = multi.clone();
        bad_key["slots"][1]["lootIds"] = json!(["CHAMPION_RENTAL_90001"]);
        let (ok, why) = validate_open_recipe(&chest_fixture, &bad_key, "CHEST_sample");
        assert!(!ok);
        assert!(why.iter().any(|reason| reason.contains("钥匙")));
        // A three-slot open recipe is rejected.
        let mut three = multi.clone();
        three["slots"]
            .as_array_mut()
            .unwrap()
            .push(json!({"slotNumber": 2, "lootIds": ["X"], "quantity": 1, "tags": ""}));
        let (ok, why) = validate_open_recipe(&chest_fixture, &three, "CHEST_sample");
        assert!(!ok);
        assert!(why.iter().any(|reason| reason.contains("槽位数")));

        // A non-chest item is never open-eligible.
        let shard = build_item_view(map.get("CHAMPION_RENTAL_90001").unwrap()).unwrap();
        let (ok, _) = validate_open_recipe(&shard, &single[0], "CHAMPION_RENTAL_90001");
        assert!(!ok);

        let mut recipe_map = std::collections::HashMap::new();
        recipe_map.insert(
            "CHEST_live_1".to_string(),
            single.as_array().unwrap().clone(),
        );
        let context = PlanContext {
            map: map.clone(),
            recipes: recipe_map,
            phase_allowed: true,
            phase_reason: None,
            enabled: true,
            quarantined: Default::default(),
        };
        let plan = plan_batch(
            &context,
            BatchKind::Open,
            &[LootCraftSpec::new("CHEST_live_1", 1)],
        );
        assert!(plan.can_execute, "{:?}", plan.rejected);
        assert_eq!(plan.items[0].recipe_name, "CHEST_live_1_OPEN");
        assert_eq!(plan.items[0].craft_body, vec!["CHEST_live_1".to_string()]);

        // Two-slot open consumes the key; without keys the plan is rejected.
        let mut map_two = map.clone();
        map_two.remove("MATERIAL_key");
        let mut recipes_two = std::collections::HashMap::new();
        recipes_two.insert(
            "CHEST_sample".to_string(),
            fixture_recipes()["chest_sample"]
                .as_array()
                .unwrap()
                .clone(),
        );
        let no_key = plan_batch(
            &PlanContext {
                map: map_two.clone(),
                recipes: recipes_two.clone(),
                phase_allowed: true,
                phase_reason: None,
                enabled: true,
                quarantined: Default::default(),
            },
            BatchKind::Open,
            &[LootCraftSpec::new("CHEST_sample", 1)],
        );
        assert!(!no_key.can_execute);
        assert!(no_key
            .rejected
            .iter()
            .any(|item| item.code == LOOT_INSUFFICIENT && item.reason.contains("海克斯科技钥匙")));
        // With keys the same two-slot open plan succeeds.
        let with_key = plan_batch(
            &PlanContext {
                map,
                recipes: recipes_two,
                phase_allowed: true,
                phase_reason: None,
                enabled: true,
                quarantined: Default::default(),
            },
            BatchKind::Open,
            &[LootCraftSpec::new("CHEST_sample", 1)],
        );
        assert!(with_key.can_execute, "{:?}", with_key.rejected);
    }

    #[test]
    fn reroll_profile_groups_three_shards_and_rejects_partial_groups() {
        let map = fixture_map();
        let recipes = fixture_recipes();
        let mut recipe_map = std::collections::HashMap::new();
        for id in [
            "CHAMPION_RENTAL_90001",
            "CHAMPION_RENTAL_90002",
            "CHAMPION_SKIN_RENTAL_90003",
        ] {
            let key = if id == "CHAMPION_SKIN_RENTAL_90003" {
                "skin_rental_90003"
            } else {
                "champion_rental_90001"
            };
            let mut list = recipes[key].as_array().unwrap().clone();
            if id == "CHAMPION_RENTAL_90002" {
                // Make the second shard a valid reroll candidate for the same
                // champion recipe.
                list[0]["slots"][0]["lootIds"] = json!(["CHAMPION_RENTAL_90002"]);
                list[0]["slots"][1]["lootIds"] = json!(["CHAMPION_RENTAL_90002"]);
                list[0]["slots"][2]["lootIds"] = json!(["CHAMPION_RENTAL_90002"]);
                list[1]["slots"][0]["lootIds"] = json!(["CHAMPION_RENTAL_90002"]);
                list[1]["outputs"][0]["quantity"] = json!(630);
                list[2]["slots"][0]["lootIds"] = json!(["CHAMPION_RENTAL_90002"]);
            }
            recipe_map.insert(id.to_string(), list);
        }
        let context = PlanContext {
            map,
            recipes: recipe_map.clone(),
            phase_allowed: true,
            phase_reason: None,
            enabled: true,
            quarantined: Default::default(),
        };
        // Partial group rejected.
        let partial = plan_batch(
            &context,
            BatchKind::Reroll,
            &[
                LootCraftSpec::new("CHAMPION_RENTAL_90001", 1),
                LootCraftSpec::new("CHAMPION_RENTAL_90002", 1),
            ],
        );
        assert!(!partial.can_execute);
        assert!(partial.reason.contains("3"));

        let plan = plan_batch(
            &context,
            BatchKind::Reroll,
            &[
                LootCraftSpec::new("CHAMPION_RENTAL_90001", 1),
                LootCraftSpec::new("CHAMPION_RENTAL_90002", 1),
                LootCraftSpec::new("CHAMPION_RENTAL_90001", 1),
            ],
        );
        assert!(!plan.can_execute, "duplicate within group must fail");

        // Three copies of the same shard with count 1 are rejected, so build a
        // three-shard map.
        let mut map2 = fixture_map();
        for (index, id) in ["CHAMPION_RENTAL_91001", "CHAMPION_RENTAL_91002"]
            .iter()
            .enumerate()
        {
            let mut item = map2.get("CHAMPION_RENTAL_90001").unwrap().clone();
            item["lootId"] = json!(id);
            item["lootName"] = json!(id);
            map2.insert(id.to_string(), item);
            let mut list = recipes["champion_rental_90001"].as_array().unwrap().clone();
            for slot in 0..3 {
                list[0]["slots"][slot]["lootIds"] = json!([id]);
            }
            for slot in 0..1 {
                list[2]["slots"][slot]["lootIds"] = json!([id]);
            }
            recipe_map.insert(id.to_string(), list);
            let _ = index;
        }
        let context2 = PlanContext {
            map: map2,
            recipes: recipe_map,
            phase_allowed: true,
            phase_reason: None,
            enabled: true,
            quarantined: Default::default(),
        };
        let plan = plan_batch(
            &context2,
            BatchKind::Reroll,
            &[
                LootCraftSpec::new("CHAMPION_RENTAL_90001", 1),
                LootCraftSpec::new("CHAMPION_RENTAL_91001", 1),
                LootCraftSpec::new("CHAMPION_RENTAL_91002", 1),
            ],
        );
        assert!(plan.can_execute, "{:?}", plan.rejected);
        assert_eq!(plan.items.len(), 1);
        assert_eq!(
            plan.items[0].craft_body,
            vec![
                "CHAMPION_RENTAL_90001".to_string(),
                "CHAMPION_RENTAL_91001".to_string(),
                "CHAMPION_RENTAL_91002".to_string()
            ]
        );
        assert_eq!(plan.total_consume.len(), 3);
    }

    #[test]
    fn reroll_recipe_requires_whitelist_and_three_slots() {
        let map = fixture_map();
        let shard = build_item_view(map.get("CHAMPION_RENTAL_90001").unwrap()).unwrap();
        let recipe = &fixture_recipes()["champion_rental_90001"][0];
        let (ok, why) = validate_reroll_recipe(&shard, recipe, "CHAMPION_RENTAL_90001");
        assert!(ok, "{why:?}");
        let mut evil = recipe.clone();
        evil["recipeName"] = json!("EVIL_reroll");
        let (ok, _) = validate_reroll_recipe(&shard, &evil, "CHAMPION_RENTAL_90001");
        assert!(!ok);
        let mut two_slots = recipe.clone();
        two_slots["slots"].as_array_mut().unwrap().pop();
        let (ok, why) = validate_reroll_recipe(&shard, &two_slots, "CHAMPION_RENTAL_90001");
        assert!(!ok);
        assert!(why.iter().any(|reason| reason.contains("3")));
        let tagged = build_item_view(map.get("CHAMPION_RENTAL_90002").unwrap()).unwrap();
        let (ok, _) = validate_reroll_recipe(&tagged, recipe, "CHAMPION_RENTAL_90002");
        assert!(!ok, "prestige/noreroll tags block reroll");
    }

    #[test]
    fn disenchant_recipe_with_foreign_name_is_read_only() {
        let map = fixture_map();
        let shard = build_item_view(map.get("CHAMPION_RENTAL_90001").unwrap()).unwrap();
        let raw = json!([{
            "recipeName": "OTHER_disenchant",
            "type": "DISENCHANT",
            "slots": [{"slotNumber": 0, "lootIds": ["CHAMPION_RENTAL_90001"], "quantity": 1, "tags": ""}],
            "outputs": [{"lootName": "CURRENCY_champion", "quantity": 960}]
        }]);
        let views = build_recipe_views(&shard, raw.as_array().unwrap());
        assert_eq!(views[0].supported_kind, "read_only");
        assert!(!views[0].supported);
        assert!(views[0].reasons[0].contains("请在客户端操作"));
    }

    #[test]
    fn reroll_signature_ignores_the_dynamic_candidate_pool() {
        let recipe = &fixture_recipes()["champion_rental_90001"][0];
        let before = canonical_recipe_signature(recipe);
        let mut changed = recipe.clone();
        // A craft changes the live candidate pool (consumed shard removed, new
        // permanent champion added) and its tags.
        changed["slots"][0]["lootIds"] = json!(["CHAMPION_RENTAL_90002", "CHAMPION_236"]);
        changed["slots"][1]["tags"] = json!("Mage,Mid");
        let after = canonical_recipe_signature(&changed);
        assert_eq!(before, after);
        // Slot count / quantity changes still change the signature.
        let mut slots_changed = changed.clone();
        slots_changed["slots"].as_array_mut().unwrap().pop();
        assert_ne!(before, canonical_recipe_signature(&slots_changed));
        // Disenchant signatures still cover lootIds and outputs.
        let disenchant = &fixture_recipes()["champion_rental_90001"][1];
        let mut disenchant_changed = disenchant.clone();
        disenchant_changed["outputs"][0]["quantity"] = json!(630);
        assert_ne!(
            canonical_recipe_signature(disenchant),
            canonical_recipe_signature(&disenchant_changed)
        );
    }

    #[test]
    fn response_rewards_lists_items_gained_by_the_craft() {
        let response = json!({
            "added": [
                {"deltaCount": 1, "playerLoot": {"lootId": "CHAMPION_236", "lootName": "CHAMPION_236"}},
                {"deltaCount": 1, "playerLoot": {"lootId": "CHAMPION_236", "lootName": "CHAMPION_236"}}
            ],
            "removed": [
                {"deltaCount": 1, "playerLoot": {"lootId": "CHAMPION_RENTAL_90001"}}
            ],
            "redeemed": [
                {"deltaCount": -1, "playerLoot": {"lootId": "CHAMPION_902"}}
            ]
        });
        assert_eq!(
            response_rewards(&response),
            vec![
                ConsumeView {
                    loot_name: "CHAMPION_236".into(),
                    quantity: 2
                },
                ConsumeView {
                    loot_name: "CHAMPION_902".into(),
                    quantity: 1
                }
            ]
        );
        assert!(response_rewards(&json!({"added": [], "removed": [], "redeemed": []})).is_empty());
        assert!(response_rewards(&json!("not an object")).is_empty());
    }

    #[test]
    fn operation_id_is_bounded_and_character_safe() {
        let id = loot_operation_id("b-1", "CHAMPION_RENTAL_90001", "CHAMPION_RENTAL_disenchant");
        assert!(id.len() <= 128);
        assert!(id.starts_with("loot:b-1:"));
        assert!(id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c)));
    }
}
