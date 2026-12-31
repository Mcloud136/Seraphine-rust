use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use seraphine_automation::write_guard::{confirm_write, validate_write};
use seraphine_lcu::LcuClient;

use crate::error::CoreError;
use crate::loot::{self, BatchKind, LootBatchResult, LootCraftSpec, LootProgress};
use crate::loot_service::{LootAuditEntry, LootAuditLog, QuarantineStore};
use crate::paths::AppPaths;
use crate::session::SessionManager;

const CHAMP_SELECT_SESSION: &str = "/lol-champ-select/v1/session";
const GUARD_RETENTION_SECONDS: u64 = 30 * 24 * 3600;
const PENDING_TIMEOUT_SECONDS: u64 = 120;
const MAX_GUARDS: usize = 256;
/// Backoff between readback polls after a craft whose HTTP response could not
/// confirm the result: about 5 seconds in total, never re-POSTing.
const LOOT_READBACK_DELAYS_MS: [u64; 6] = [150, 250, 500, 1000, 1500, 1500];

#[derive(Clone, Debug, Deserialize, Serialize)]
struct GuardRecord {
    request_hash: String,
    completed: bool,
    #[serde(default)]
    pending: bool,
    updated_at: u64,
    /// Present for loot craft guards: the per-item plan hash. A reused
    /// operation id with a different plan is a conflict, never a replay.
    #[serde(default)]
    plan_hash: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum GuardStatus {
    Pending,
    Completed,
    Unknown,
}

impl GuardRecord {
    fn status(&self, now: u64) -> GuardStatus {
        if self.pending {
            if now.saturating_sub(self.updated_at) <= PENDING_TIMEOUT_SECONDS {
                GuardStatus::Pending
            } else {
                GuardStatus::Unknown
            }
        } else if self.completed {
            GuardStatus::Completed
        } else {
            GuardStatus::Unknown
        }
    }
}

pub struct WriteService {
    session: Arc<SessionManager>,
    guards: Mutex<HashMap<String, GuardRecord>>,
    path: PathBuf,
    quarantine: QuarantineStore,
    audit: LootAuditLog,
    loot_lock: tokio::sync::Mutex<()>,
    loot_running: AtomicBool,
    loot_stop: Mutex<Option<String>>,
}

impl WriteService {
    pub fn new(session: Arc<SessionManager>, paths: &AppPaths) -> Self {
        let path = paths.state.join("write-guards.json");
        let mut guards = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<HashMap<String, GuardRecord>>(&bytes).ok())
            .unwrap_or_default();
        let now = unix_seconds();
        guards.retain(|_, record| {
            !record.completed || now.saturating_sub(record.updated_at) < GUARD_RETENTION_SECONDS
        });
        // A pending record cannot have a live owner after a restart. Keep it
        // as unknown so the same operation id is never written blindly.
        for record in guards.values_mut() {
            if record.pending {
                record.pending = false;
            }
        }
        Self {
            session,
            guards: Mutex::new(guards),
            path,
            quarantine: QuarantineStore::new(&paths.state),
            audit: LootAuditLog::new(&paths.state),
            loot_lock: tokio::sync::Mutex::new(()),
            loot_running: AtomicBool::new(false),
            loot_stop: Mutex::new(None),
        }
    }

    pub async fn execute(
        &self,
        operation_id: &str,
        method: &str,
        path: &str,
        data: Option<Value>,
    ) -> Result<Value, CoreError> {
        if operation_id.is_empty()
            || operation_id.len() > 128
            || !operation_id
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || "-_.:".contains(character))
        {
            return Err(CoreError::InvalidParams("invalid operation id".into()));
        }
        let method = method.to_ascii_uppercase();
        if !allowed(&method, path) {
            return Err(CoreError::InvalidParams(format!(
                "write path is not allowed: {method} {path}"
            )));
        }
        let status = self.session.status().await;
        if !status.connected {
            return Err(CoreError::NotConnected);
        }
        let key = format!("{}:{operation_id}", status.pid);
        let request_hash = request_hash(&method, path, data.as_ref());
        let now = unix_seconds();
        {
            let mut guards = self
                .guards
                .lock()
                .map_err(|_| CoreError::InvalidState("write guard lock poisoned".into()))?;
            if let Some(record) = guards.get(&key) {
                if record.request_hash != request_hash {
                    return Err(CoreError::OperationConflict(
                        "operation id was used for a different request".into(),
                    ));
                }
                match record.status(now) {
                    GuardStatus::Completed => {
                        return Ok(json!({
                            "replayed": true,
                            "state": "completed",
                            "data": Value::Null,
                        }));
                    }
                    GuardStatus::Pending => {
                        return Err(CoreError::Deferred("write is in progress".into()));
                    }
                    GuardStatus::Unknown => {
                        return Err(CoreError::OutcomeUnknown(
                            "previous write outcome is unknown; inspect the client state".into(),
                        ));
                    }
                }
            }
            if guards.len() >= MAX_GUARDS {
                if let Some(oldest) = guards
                    .iter()
                    .filter(|(_, record)| record.status(now) == GuardStatus::Completed)
                    .min_by_key(|(_, record)| record.updated_at)
                    .map(|(key, _)| key.clone())
                {
                    guards.remove(&oldest);
                } else {
                    return Err(CoreError::Deferred("write guard capacity reached".into()));
                }
            }
            guards.insert(
                key.clone(),
                GuardRecord {
                    request_hash: request_hash.clone(),
                    plan_hash: None,
                    completed: false,
                    pending: true,
                    updated_at: now,
                },
            );
            if let Err(error) = persist_locked(&self.path, &guards) {
                guards.remove(&key);
                return Err(error);
            }
        }

        let lcu = match self.session.lcu().await {
            Some(lcu) => lcu,
            None => {
                self.remove_guard(&key);
                return Err(CoreError::NotConnected);
            }
        };
        let guarded = path.starts_with(CHAMP_SELECT_SESSION);
        if guarded {
            let session = match self.session.lcu_get_fresh(CHAMP_SELECT_SESSION).await {
                Ok(session) => session,
                Err(error) => {
                    self.remove_guard(&key);
                    return Err(error);
                }
            };
            if let Err(error) = validate_write(&session, path, data.as_ref()) {
                self.remove_guard(&key);
                return Err(CoreError::InvalidState(error.as_str().to_string()));
            }
        }

        let result = execute_http(&lcu, &method, path, data.clone()).await;
        if guarded {
            let mut confirmation = confirm_once(&self.session, path, data.as_ref()).await;
            // The client sometimes applies champ-select writes a beat after the
            // HTTP response, so re-read before declaring the outcome unknown.
            for _ in 0..2 {
                if confirmation.is_ok() {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(150)).await;
                confirmation = confirm_once(&self.session, path, data.as_ref()).await;
            }
            match confirmation {
                Ok(()) => {
                    let confirmed_after_error = result.is_err();
                    self.update_guard(&key, &request_hash, true, false, now);
                    let mut response = match result {
                        Ok(value) => value,
                        Err(error) => json!({ "writeError": error.to_string() }),
                    };
                    response["replayed"] = Value::Bool(false);
                    response["state"] = Value::String("completed".into());
                    if confirmed_after_error {
                        response["confirmedAfterError"] = Value::Bool(true);
                    }
                    return Ok(response);
                }
                Err(error) => {
                    self.update_guard(&key, &request_hash, false, false, now);
                    let detail = match &result {
                        Ok(_) => String::new(),
                        Err(error) => format!("; request error: {error}"),
                    };
                    return Err(CoreError::OutcomeUnknown(format!(
                        "write confirmation failed: {error}{detail}"
                    )));
                }
            }
        }

        match result {
            Ok(value) => {
                self.update_guard(&key, &request_hash, true, false, now);
                Ok(json!({
                    "replayed": false,
                    "state": "completed",
                    "data": value,
                }))
            }
            Err(error) => {
                self.remove_guard(&key);
                Err(error)
            }
        }
    }

    fn update_guard(&self, key: &str, hash: &str, completed: bool, pending: bool, now: u64) {
        self.update_guard_full(key, hash, None, completed, pending, now);
    }

    fn update_guard_full(
        &self,
        key: &str,
        hash: &str,
        plan_hash: Option<&str>,
        completed: bool,
        pending: bool,
        now: u64,
    ) {
        let Ok(mut guards) = self.guards.lock() else {
            return;
        };
        guards.insert(
            key.to_string(),
            GuardRecord {
                request_hash: hash.to_string(),
                plan_hash: plan_hash.map(str::to_string),
                completed,
                pending,
                updated_at: now,
            },
        );
        if let Err(error) = persist_locked(&self.path, &guards) {
            log::warn!("failed to persist write guard: {error}");
        }
    }

    fn clear_guard(&self, key: &str) {
        self.remove_guard(key);
    }

    fn remove_guard(&self, key: &str) {
        let Ok(mut guards) = self.guards.lock() else {
            return;
        };
        guards.remove(key);
        if let Err(error) = persist_locked(&self.path, &guards) {
            log::warn!("failed to persist write guard removal: {error}");
        }
    }
}

fn persist_locked(path: &Path, guards: &HashMap<String, GuardRecord>) -> Result<(), CoreError> {
    let payload = serde_json::to_vec_pretty(guards).map_err(CoreError::json)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(CoreError::io)?;
    }
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, payload).map_err(CoreError::io)?;
    seraphine_platform::atomic_replace_file(&temporary, path).map_err(CoreError::io)
}

fn request_hash(method: &str, path: &str, data: Option<&Value>) -> String {
    let body = data.map(Value::to_string).unwrap_or_default();
    format!(
        "{:x}",
        Sha256::digest(format!("{method}\n{path}\n{body}").as_bytes())
    )
}

async fn confirm_once(
    session: &SessionManager,
    path: &str,
    data: Option<&Value>,
) -> Result<(), String> {
    match session.lcu_get_fresh(CHAMP_SELECT_SESSION).await {
        Ok(session) => {
            confirm_write(&session, path, data).map_err(|error| error.as_str().to_string())
        }
        Err(error) => Err(error.to_string()),
    }
}

async fn execute_http(
    lcu: &LcuClient,
    method: &str,
    path: &str,
    data: Option<Value>,
) -> Result<Value, CoreError> {
    let result = match method {
        "POST" => lcu.post_json(path, data).await,
        "PUT" => lcu.put_json(path, data).await,
        "PATCH" => lcu.patch_json(path, data).await,
        "DELETE" => lcu.delete(path).await,
        _ => {
            return Err(CoreError::InvalidParams(format!(
                "unsupported write method: {method}"
            )))
        }
    };
    result.map_err(|error| CoreError::Lcu(error.to_string()))
}

fn allowed(method: &str, path: &str) -> bool {
    if !path.starts_with('/') || path.contains("://") || path.contains("..") {
        return false;
    }
    match (method, path) {
        ("POST", "/riotclient/kill-and-restart-ux")
        | ("POST", "/lol-matchmaking/v1/ready-check/accept")
        | ("POST", "/lol-lobby-team-builder/v1/ready-check/accept")
        | ("POST", "/lol-gameflow/v1/reconnect")
        | ("POST", "/lol-lobby/v2/play-again")
        | ("POST", "/lol-spectator/v1/spectate/launch")
        | ("POST", "/lol-summoner/v1/current-summoner/summoner-profile")
        | ("POST", "/lol-challenges/v1/update-player-preferences/")
        | ("PUT", "/lol-chat/v1/me")
        | ("PUT", "/lol-summoner/v1/current-summoner/icon")
        | ("PUT", "/lol-regalia/v2/current-summoner/regalia")
        | ("PATCH", "/lol-champ-select/v1/session/my-selection") => true,
        ("PATCH", value) => action_id(value).is_some(),
        ("POST", value) => {
            if pre_end_complete(value) {
                return true;
            }
            let segments = value.split('/').collect::<Vec<_>>();
            (segments.len() == 7
                && segments[1..4] == ["lol-champ-select", "v1", "session"]
                && matches!(segments[4], "trades" | "swaps")
                && segments[5].parse::<u64>().is_ok()
                && segments[6] == "accept")
                || (segments.len() == 6
                    && segments[1..4] == ["lol-champ-select", "v1", "session"]
                    && matches!(segments[4], "ongoing-trade" | "ongoing-swap")
                    && segments[5].parse::<u64>().is_ok())
        }
        _ => false,
    }
}

const PRE_END_COMPLETE_PREFIX: &str = "/lol-pre-end-of-game/v1/complete/";

/// The post-game progression screens (honor vote, level-up / mission / ranked
/// celebrations) are advanced by `POST /lol-pre-end-of-game/v1/complete/{name}`.
/// Only a single plain sequence name is accepted, so the allowlist can never
/// turn into an arbitrary-endpoint write.
fn pre_end_complete(path: &str) -> bool {
    let Some(name) = path.strip_prefix(PRE_END_COMPLETE_PREFIX) else {
        return false;
    };
    !name.is_empty()
        && name.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
}

fn action_id(path: &str) -> Option<u64> {
    let segments = path.split('/').collect::<Vec<_>>();
    if segments.len() == 6
        && segments[1..4] == ["lol-champ-select", "v1", "session"]
        && segments[4] == "actions"
    {
        segments[5].parse().ok()
    } else {
        None
    }
}

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// Progress callback invoked for each batch event.
pub type LootProgressSink<'a> = &'a (dyn Fn(LootProgress) + Send + Sync);

include!("loot_batch.rs");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_covers_only_expected_writes() {
        assert!(allowed("POST", "/lol-matchmaking/v1/ready-check/accept"));
        assert!(allowed(
            "POST",
            "/lol-lobby-team-builder/v1/ready-check/accept"
        ));
        assert!(allowed("POST", "/lol-lobby/v2/play-again"));
        assert!(allowed("PATCH", "/lol-champ-select/v1/session/actions/42"));
        assert!(allowed(
            "PATCH",
            "/lol-champ-select/v1/session/my-selection"
        ));
        assert!(allowed(
            "POST",
            "/lol-champ-select/v1/session/trades/3/accept"
        ));
        assert!(allowed(
            "POST",
            "/lol-champ-select/v1/session/ongoing-swap/3"
        ));
        assert!(!allowed(
            "PATCH",
            "/lol-champ-select/v1/session/actions/abc"
        ));
        assert!(!allowed(
            "POST",
            "/lol-summoner/v1/current-summoner/summoner-profile/extra"
        ));
        assert!(!allowed(
            "POST",
            "/lol-lobby-team-builder/v1/ready-check/accept/extra"
        ));
        assert!(!allowed(
            "POST",
            "/lol-lobby-team-builder/v1/ready-check/accept/"
        ));
        assert!(!allowed(
            "GET",
            "/lol-lobby-team-builder/v1/ready-check/accept"
        ));
        assert!(!allowed(
            "PUT",
            "/lol-lobby-team-builder/v1/ready-check/accept"
        ));
        assert!(allowed(
            "POST",
            "/lol-pre-end-of-game/v1/complete/honor-vote"
        ));
        assert!(allowed(
            "POST",
            "/lol-pre-end-of-game/v1/complete/ranked-celebration"
        ));
        assert!(!allowed("POST", "/lol-pre-end-of-game/v1/complete/"));
        assert!(!allowed("POST", "/lol-pre-end-of-game/v1/complete/a/b"));
        assert!(!allowed(
            "POST",
            "/lol-pre-end-of-game/v1/complete/../skipped"
        ));
        assert!(!allowed(
            "GET",
            "/lol-pre-end-of-game/v1/complete/honor-vote"
        ));
        assert!(!allowed(
            "POST",
            "/lol-pre-end-of-game/v1/skip-pre-end-of-game"
        ));
        assert!(!allowed("POST", "/lol-lobby/v2/play-again/extra"));
        assert!(!allowed("POST", "/lol-lobby/v2/play-again/"));
        assert!(!allowed("GET", "/lol-lobby/v2/play-again"));
        assert!(!allowed("PUT", "/lol-lobby/v2/play-again"));
        assert!(!allowed("DELETE", "/lol-champ-select/v1/session"));
        assert!(!allowed("GET", "/lol-chat/v1/me"));
        assert!(!allowed("PUT", "/lol-chat/v1/me/../other"));
    }

    #[test]
    fn request_hash_is_stable_and_body_sensitive() {
        let first = request_hash("PATCH", "/x", Some(&json!({"a": 1})));
        let second = request_hash("PATCH", "/x", Some(&json!({"a": 1})));
        let third = request_hash("PATCH", "/x", Some(&json!({"a": 2})));
        assert_eq!(first, second);
        assert_ne!(first, third);
    }

    #[test]
    fn guard_status_distinguishes_pending_completed_and_unknown() {
        let now = 1_000;
        let record = |completed, pending, updated_at| GuardRecord {
            request_hash: "hash".into(),
            plan_hash: None,
            completed,
            pending,
            updated_at,
        };
        assert_eq!(record(false, true, now).status(now), GuardStatus::Pending);
        assert_eq!(
            record(false, true, now).status(now + PENDING_TIMEOUT_SECONDS + 1),
            GuardStatus::Unknown
        );
        assert_eq!(record(true, false, now).status(now), GuardStatus::Completed);
        assert_eq!(record(false, false, now).status(now), GuardStatus::Unknown);
    }
}
