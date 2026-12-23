use std::collections::HashSet;

use crate::loot::{
    CraftEvidence, LootItemResult, LootQuarantine, PlanContext,
    LOOT_BATCH_TOO_LARGE, LOOT_BLOCKED_PHASE, LOOT_BUSY, LOOT_DISABLED, LOOT_DUPLICATE_ITEM,
    LOOT_INVALID_ITEM, LOOT_MIXED_BATCH, LOOT_NOT_ALLOWED, LOOT_OUTCOME_UNKNOWN,
    LOOT_STALE_PREVIEW, LOOT_STALE_STATE, MAX_BATCH_ITEMS, MAX_ITEM_REPEAT,
};
use crate::loot_service::{reconcile_quarantine, QuarantineOutcome};

impl WriteService {
    /// Returns true while a craft batch is running. Used by the exit guard.
    pub fn loot_batch_running(&self) -> bool {
        self.loot_running.load(Ordering::SeqCst)
    }

    /// Requests a cooperative stop: the current item finishes, then the batch
    /// stops before the next item.
    pub fn stop_loot_batch(&self, batch_id: &str) -> bool {
        if !self.loot_running.load(Ordering::SeqCst) {
            return false;
        }
        if let Ok(mut stop) = self.loot_stop.lock() {
            *stop = Some(batch_id.to_string());
            return true;
        }
        false
    }

    fn take_stop(&self, batch_id: &str) -> bool {
        let Ok(mut stop) = self.loot_stop.lock() else {
            return false;
        };
        if stop.as_deref() == Some(batch_id) {
            *stop = None;
            true
        } else {
            false
        }
    }

    fn clear_stop(&self) {
        if let Ok(mut stop) = self.loot_stop.lock() {
            *stop = None;
        }
    }

    /// Loads the quarantine records and reconciles them against a fresh map.
    async fn reconcile_quarantine_with(
        &self,
        map: &serde_json::Map<String, Value>,
        now: i64,
    ) -> Result<(HashSet<String>, HashMap<String, LootQuarantine>), CoreError> {
        let records = self.quarantine.load().map_err(|error| {
            log::error!("loot quarantine store unreadable: {error}");
            CoreError::loot(LOOT_STALE_STATE, format!("隔离记录无法读取：{error}"))
        })?;
        // Guard key namespace uses pid 0 when the session is disconnected; it
        // is stable for the lifetime of this call.
        let now_seconds = now.max(0) as u64;
        let mut remaining = HashMap::new();
        let mut active = HashSet::new();
        let mut changed = false;
        for (loot_id, record) in records {
            match reconcile_quarantine(&record, map, now) {
                QuarantineOutcome::Reconciled => {
                    changed = true;
                    log::info!("loot quarantine reconciled: {loot_id}");
                    // Mark the recorded operation guard completed so the same
                    // operation id replays as completed rather than staying
                    // unknown forever.
                    if let Some(key) = self.guard_key_for(&record.operation_id).await {
                        let request_hash = format!("reconciled:{}", record.plan_hash);
                        self.update_guard_full(
                            &key,
                            &request_hash,
                            Some(&record.plan_hash),
                            true,
                            false,
                            now_seconds,
                        );
                    }
                }
                QuarantineOutcome::Expired => {
                    changed = true;
                    log::info!("loot quarantine expired: {loot_id}");
                }
                QuarantineOutcome::Keep => {
                    active.insert(loot_id.clone());
                    remaining.insert(loot_id, record);
                }
            }
        }
        if changed {
            if let Err(error) = self.quarantine.save(&remaining) {
                // Persist failure must not silently lift the blocks for this
                // process: fail closed and keep the caller from proceeding.
                log::error!("failed to persist loot quarantine: {error}");
                return Err(CoreError::loot(
                    LOOT_STALE_STATE,
                    format!("隔离记录无法写入：{error}"),
                ));
            }
        }
        Ok((active, remaining))
    }

    async fn guard_key_for(&self, operation_id: &str) -> Option<String> {
        let status = self.session.status().await;
        // The live entry point already rejected a disconnected session; a
        // transport-injected call (tests) uses pid 0 as the guard namespace.
        let pid = if status.connected { status.pid } else { 0 };
        // Loot guards use their own namespace so generic `execute()` operation
        // ids can never read or overwrite a loot guard.
        Some(format!("loot:{pid}:{operation_id}"))
    }

    /// Runs a loot craft batch against the live LCU.
    pub async fn craft_loot_batch(
        &self,
        batch_id: &str,
        kind: BatchKind,
        items: &[LootCraftSpec],
        plan_hash: Option<&str>,
        progress: LootProgressSink<'_>,
    ) -> Result<LootBatchResult, CoreError> {
        if !self.session.status().await.connected {
            return Err(CoreError::NotConnected);
        }
        let transport = crate::loot::LiveLootTransport::new(Arc::clone(&self.session));
        self.craft_loot_batch_with(&transport, batch_id, kind, items, plan_hash, progress)
            .await
    }

    /// Transport-injected variant used by tests.
    pub async fn craft_loot_batch_with(
        &self,
        transport: &dyn loot::LootTransport,
        batch_id: &str,
        kind: BatchKind,
        items: &[LootCraftSpec],
        plan_hash: Option<&str>,
        progress: LootProgressSink<'_>,
    ) -> Result<LootBatchResult, CoreError> {
        if batch_id.is_empty()
            || batch_id.len() > 64
            || !batch_id
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || "-_".contains(character))
        {
            return Err(CoreError::InvalidParams("invalid batch id".into()));
        }
        if items.is_empty() {
            return Err(CoreError::loot(LOOT_INVALID_ITEM, "批次为空"));
        }
        if items.len() > MAX_BATCH_ITEMS {
            return Err(CoreError::loot(
                LOOT_BATCH_TOO_LARGE,
                format!("单批最多 {MAX_BATCH_ITEMS} 项"),
            ));
        }
        if let Some(mixed) = loot::mixed_batch_item(kind, items) {
            return Err(CoreError::loot(LOOT_MIXED_BATCH, format!("混批项目：{mixed}")));
        }
        let mut seen = HashSet::new();
        for spec in items {
            if !seen.insert(spec.loot_id.trim().to_string()) {
                return Err(CoreError::loot(LOOT_DUPLICATE_ITEM, "同一批次中物品重复"));
            }
            if spec.repeat == 0 || spec.repeat > MAX_ITEM_REPEAT {
                return Err(CoreError::loot(
                    LOOT_INVALID_ITEM,
                    format!("数量必须在 1..{MAX_ITEM_REPEAT} 之间"),
                ));
            }
            if matches!(kind, BatchKind::Open | BatchKind::Reroll) && spec.repeat != 1 {
                return Err(CoreError::loot(
                    LOOT_INVALID_ITEM,
                    match kind {
                        BatchKind::Open => "开启每次只能选择 1 个宝箱",
                        _ => "三合一每个碎片只计 1 次",
                    },
                ));
            }
        }
        if kind == BatchKind::Reroll && items.len() % 3 != 0 {
            return Err(CoreError::loot(
                LOOT_INVALID_ITEM,
                "三合一需要 3 的倍数个可重随碎片",
            ));
        }
        // Whole-batch lock, never wait: a second batch is rejected at once.
        let _guard = self
            .loot_lock
            .try_lock()
            .map_err(|_| CoreError::loot(LOOT_BUSY, "另一个战利品批次正在执行"))?;
        self.loot_running.store(true, Ordering::SeqCst);
        self.clear_stop();
        let result = self
            .run_loot_batch(transport, batch_id, kind, items, plan_hash, progress)
            .await;
        self.loot_running.store(false, Ordering::SeqCst);
        self.clear_stop();
        result
    }

    async fn run_loot_batch(
        &self,
        transport: &dyn loot::LootTransport,
        batch_id: &str,
        kind: BatchKind,
        items: &[LootCraftSpec],
        expected_plan_hash: Option<&str>,
        progress: LootProgressSink<'_>,
    ) -> Result<LootBatchResult, CoreError> {
        let now = unix_seconds() as i64;
        let initial_map = loot::transport_map(transport)
            .await
            .map_err(|error| CoreError::loot(LOOT_STALE_STATE, format!("读取库存失败：{error}")))?;
        let (quarantined, _records) = self.reconcile_quarantine_with(&initial_map, now).await?;
        if loot::transport_phase(transport).await.is_err() {
            return Err(CoreError::loot(LOOT_BLOCKED_PHASE, "当前游戏阶段不允许操作"));
        }
        let enabled_now = loot::transport_enabled(transport)
            .await
            .map_err(|reason| CoreError::loot(LOOT_STALE_STATE, reason))?;
        if !enabled_now {
            return Err(CoreError::loot(LOOT_DISABLED, "客户端战利品功能未启用"));
        }
        let mut recipes = HashMap::new();
        for spec in items {
            if !loot::valid_identifier(spec.loot_id.trim()) {
                return Err(CoreError::loot(LOOT_INVALID_ITEM, "物品标识非法"));
            }
            let list = loot::transport_recipes(transport, spec.loot_id.trim())
                .await
                .map_err(|error| {
                    CoreError::loot(LOOT_INVALID_ITEM, format!("读取配方失败：{error}"))
                })?;
            recipes.insert(spec.loot_id.trim().to_string(), list);
        }
        let context = PlanContext {
            map: initial_map.clone(),
            recipes,
            phase_allowed: true,
            phase_reason: None,
            enabled: true,
            quarantined: quarantined.clone(),
        };
        let plan = loot::plan_batch(&context, kind, items);
        if !plan.can_execute {
            let first = plan
                .rejected
                .first()
                .map(|entry| (entry.code.clone(), entry.reason.clone()))
                .unwrap_or_else(|| (LOOT_NOT_ALLOWED.to_string(), plan.reason.clone()));
            return Err(CoreError::loot(first.0, first.1));
        }
        // The preview hash is mandatory: a batch without a matching locked
        // preview is rejected before any POST (the hash is the authoritative
        // stale-preview guard).
        let expected = expected_plan_hash.unwrap_or("").trim();
        if expected.is_empty() {
            return Err(CoreError::loot(
                LOOT_STALE_PREVIEW,
                "缺少预览校验值（plan_hash），请先预览并确认",
            ));
        }
        if expected != plan.plan_hash {
            return Err(CoreError::loot(
                LOOT_STALE_PREVIEW,
                "预览已过期：库存或配方发生变化，请刷新后重新确认",
            ));
        }
        let total = plan.items.len();
        let mut results: Vec<LootItemResult> = Vec::new();
        let mut unknown_loot_ids: Vec<String> = Vec::new();
        let mut stopped_early = false;
        let mut stop_requested = false;
        let mut last_map = initial_map.clone();
        let mut planned_remaining_consume: HashMap<String, u64> = HashMap::new();
        for entry in &plan.total_consume {
            planned_remaining_consume.insert(entry.loot_name.clone(), entry.quantity);
        }
        for (index, item) in plan.items.iter().enumerate() {
            if self.take_stop(batch_id) {
                stop_requested = true;
                stopped_early = true;
                break;
            }
            progress(LootProgress {
                batch_id: batch_id.to_string(),
                completed: index,
                total,
                current_loot_id: item.loot_id.clone(),
                state: "running".into(),
                detail: String::new(),
            });
            // Per-item recheck before POST: phase, enabled, inventory, recipe.
            if let Err(reason) = loot::transport_phase(transport).await {
                results.push(LootItemResult {
                    loot_id: item.loot_id.clone(),
                    rewards: Vec::new(),
                    recipe_name: item.recipe_name.clone(),
                    repeat: item.repeat,
                    state: "skipped".into(),
                    detail: reason.clone(),
                    count_before: item.count_before,
                    count_after: None,
                });
                progress(LootProgress {
                    batch_id: batch_id.to_string(),
                    completed: index,
                    total,
                    current_loot_id: item.loot_id.clone(),
                    state: "skipped".into(),
                    detail: reason,
                });
                stopped_early = true;
                break;
            }
            let enabled_for_item = match loot::transport_enabled(transport).await {
                Ok(value) => value,
                Err(reason) => {
                    results.push(LootItemResult {
                    loot_id: item.loot_id.clone(),
                    rewards: Vec::new(),
                        recipe_name: item.recipe_name.clone(),
                        repeat: item.repeat,
                        state: "skipped".into(),
                        detail: format!("无法读取战利品启用状态：{reason}"),
                        count_before: item.count_before,
                        count_after: None,
                    });
                    progress(LootProgress {
                        batch_id: batch_id.to_string(),
                        completed: index,
                        total,
                        current_loot_id: item.loot_id.clone(),
                        state: "skipped".into(),
                        detail: format!("无法读取战利品启用状态：{reason}"),
                    });
                    stopped_early = true;
                    break;
                }
            };
            if !enabled_for_item {
                results.push(LootItemResult {
                    loot_id: item.loot_id.clone(),
                    rewards: Vec::new(),
                    recipe_name: item.recipe_name.clone(),
                    repeat: item.repeat,
                    state: "skipped".into(),
                    detail: "客户端战利品功能未启用".into(),
                    count_before: item.count_before,
                    count_after: None,
                });
                progress(LootProgress {
                    batch_id: batch_id.to_string(),
                    completed: index,
                    total,
                    current_loot_id: item.loot_id.clone(),
                    state: "skipped".into(),
                    detail: "客户端战利品功能未启用".into(),
                });
                stopped_early = true;
                break;
            }
            let map_now = match loot::transport_map(transport).await {
                Ok(map) => map,
                Err(error) => {
                    results.push(LootItemResult {
                    loot_id: item.loot_id.clone(),
                    rewards: Vec::new(),
                        recipe_name: item.recipe_name.clone(),
                        repeat: item.repeat,
                        state: "failed".into(),
                        detail: format!("读取库存失败：{error}"),
                        count_before: item.count_before,
                        count_after: None,
                    });
                    progress(LootProgress {
                        batch_id: batch_id.to_string(),
                        completed: index,
                        total,
                        current_loot_id: item.loot_id.clone(),
                        state: "failed".into(),
                        detail: format!("读取库存失败：{error}"),
                    });
                    stopped_early = true;
                    break;
                }
            };
            let list_now = match loot::transport_recipes(transport, &item.loot_id).await {
                Ok(list) => list,
                Err(error) => {
                    results.push(LootItemResult {
                    loot_id: item.loot_id.clone(),
                    rewards: Vec::new(),
                        recipe_name: item.recipe_name.clone(),
                        repeat: item.repeat,
                        state: "failed".into(),
                        detail: format!("读取配方失败：{error}"),
                        count_before: item.count_before,
                        count_after: None,
                    });
                    progress(LootProgress {
                        batch_id: batch_id.to_string(),
                        completed: index,
                        total,
                        current_loot_id: item.loot_id.clone(),
                        state: "failed".into(),
                        detail: format!("读取配方失败：{error}"),
                    });
                    stopped_early = true;
                    break;
                }
            };
            let mut item_recipes = HashMap::new();
            item_recipes.insert(item.loot_id.clone(), list_now);
            if kind == BatchKind::Reroll {
                for member in &item.group_loot_ids {
                    if item_recipes.contains_key(member) {
                        continue;
                    }
                    match loot::transport_recipes(transport, member).await {
                        Ok(list) => {
                            item_recipes.insert(member.clone(), list);
                        }
                        Err(error) => {
                            results.push(LootItemResult {
                    loot_id: item.loot_id.clone(),
                    rewards: Vec::new(),
                                recipe_name: item.recipe_name.clone(),
                                repeat: item.repeat,
                                state: "failed".into(),
                                detail: format!("读取配方失败：{error}"),
                                count_before: item.count_before,
                                count_after: None,
                            });
                            progress(LootProgress {
                                batch_id: batch_id.to_string(),
                                completed: index,
                                total,
                                current_loot_id: item.loot_id.clone(),
                                state: "failed".into(),
                                detail: format!("读取配方失败：{error}"),
                            });
                            stopped_early = true;
                            break;
                        }
                    }
                }
                if stopped_early {
                    break;
                }
            }
            let (item_quarantine, _) = self
                .reconcile_quarantine_with(&map_now, unix_seconds() as i64)
                .await?;
            let item_context = PlanContext {
                map: map_now.clone(),
                recipes: item_recipes,
                phase_allowed: true,
                phase_reason: None,
                enabled: true,
                quarantined: item_quarantine,
            };
            let item_specs: Vec<LootCraftSpec> = if kind == BatchKind::Reroll {
                item.group_loot_ids
                    .iter()
                    .map(|member| LootCraftSpec::new(member, 1))
                    .collect()
            } else {
                vec![LootCraftSpec::new(&item.loot_id, item.repeat)]
            };
            let item_plan = loot::plan_batch(&item_context, kind, &item_specs);
            let Some(current_item) = item_plan.items.first() else {
                let (code, reason) = item_plan
                    .rejected
                    .first()
                    .map(|entry| (entry.code.clone(), entry.reason.clone()))
                    .unwrap_or_else(|| {
                        (LOOT_NOT_ALLOWED.to_string(), item_plan.reason.clone())
                    });
                results.push(LootItemResult {
                    loot_id: item.loot_id.clone(),
                    rewards: Vec::new(),
                    recipe_name: item.recipe_name.clone(),
                    repeat: item.repeat,
                    state: "skipped".into(),
                    detail: format!("{code}: {reason}"),
                    count_before: item.count_before,
                    count_after: map_now
                        .get(&item.loot_id)
                        .and_then(|entry| entry.get("count"))
                        .and_then(Value::as_u64),
                });
                progress(LootProgress {
                    batch_id: batch_id.to_string(),
                    completed: index,
                    total,
                    current_loot_id: item.loot_id.clone(),
                    state: "skipped".into(),
                    detail: format!("{code}: {reason}"),
                });
                stopped_early = true;
                break;
            };
            // Essence / currency must still cover this item's planned share.
            let wallet_now = loot::LootWallet::from_map(&map_now);
            let mut shortage: Option<String> = None;
            for consume in &current_item.consume {
                if consume.loot_name.starts_with("CURRENCY_")
                    || consume.loot_name == loot::OPEN_KEY_LOOT_ID
                {
                    let required = planned_remaining_consume
                        .get(&consume.loot_name)
                        .copied()
                        .unwrap_or(0);
                    let balance = wallet_now.balance(&consume.loot_name);
                    if balance < required {
                        shortage = Some(format!(
                            "{}不足：当前 {}，需要 {}",
                            loot::known_loot_name(&consume.loot_name).unwrap_or("货币"),
                            balance,
                            required
                        ));
                        break;
                    }
                }
            }
            if let Some(reason) = shortage {
                results.push(LootItemResult {
                    loot_id: item.loot_id.clone(),
                    rewards: Vec::new(),
                    recipe_name: item.recipe_name.clone(),
                    repeat: item.repeat,
                    state: "skipped".into(),
                    detail: reason.clone(),
                    count_before: item.count_before,
                    count_after: current_item.count_before.into(),
                });
                progress(LootProgress {
                    batch_id: batch_id.to_string(),
                    completed: index,
                    total,
                    current_loot_id: item.loot_id.clone(),
                    state: "skipped".into(),
                    detail: reason,
                });
                stopped_early = true;
                break;
            }
            // Any recipe/count change for this item since the locked preview
            // is rejected as stale (never silently re-plan with a new recipe
            // name or body).
            if current_item.item_hash != item.item_hash {
                return Err(CoreError::loot(
                    LOOT_STALE_PREVIEW,
                    "预览已过期：库存或配方发生变化，请刷新后重新确认",
                ));
            }
            let count_before = current_item.count_before;
            let operation_id =
                loot::loot_operation_id(batch_id, &item.loot_id, &current_item.recipe_name);
            let path = format!(
                "/lol-loot/v1/recipes/{}/craft?repeat={}",
                current_item.recipe_name, current_item.repeat
            );
            let body = Value::Array(
                current_item
                    .craft_body
                    .iter()
                    .map(|entry| Value::String(entry.clone()))
                    .collect(),
            );
            let guard_key = match self.guard_key_for(&operation_id).await {
                Some(key) => key,
                None => return Err(CoreError::NotConnected),
            };
            let request_hash = request_hash("POST", &path, Some(&body));
            let now_guard = unix_seconds();
            {
                let mut guards = self
                    .guards
                    .lock()
                    .map_err(|_| CoreError::InvalidState("write guard lock poisoned".into()))?;
                if let Some(record) = guards.get(&guard_key) {
                    let same_plan =
                        record.plan_hash.as_deref() == Some(current_item.item_hash.as_str());
                    if !same_plan || record.request_hash != request_hash {
                        return Err(CoreError::OperationConflict(
                            "operation id was used for a different request".into(),
                        ));
                    }
                    match record.status(now_guard) {
                        GuardStatus::Completed => {
                            results.push(LootItemResult {
                    loot_id: item.loot_id.clone(),
                    rewards: Vec::new(),
                                recipe_name: current_item.recipe_name.clone(),
                                repeat: item.repeat,
                                state: "completed".into(),
                                detail: "重复请求：已执行过，跳过".into(),
                                count_before,
                                count_after: None,
                            });
                            continue;
                        }
                        GuardStatus::Pending => {
                            return Err(CoreError::Deferred("loot write is in progress".into()));
                        }
                        GuardStatus::Unknown => {
                            return Err(CoreError::loot(
                                LOOT_OUTCOME_UNKNOWN,
                                "上次操作结果未知",
                            ));
                        }
                    }
                }
                if guards.len() >= MAX_GUARDS {
                    if let Some(oldest) = guards
                        .iter()
                        .filter(|(_, record)| record.status(now_guard) == GuardStatus::Completed)
                        .min_by_key(|(_, record)| record.updated_at)
                        .map(|(key, _)| key.clone())
                    {
                        guards.remove(&oldest);
                    } else {
                        return Err(CoreError::Deferred("write guard capacity reached".into()));
                    }
                }
                guards.insert(
                    guard_key.clone(),
                    GuardRecord {
                        request_hash: request_hash.clone(),
                        plan_hash: Some(current_item.item_hash.clone()),
                        completed: false,
                        pending: true,
                        updated_at: now_guard,
                    },
                );
                if let Err(error) = persist_locked(&self.path, &guards) {
                    guards.remove(&guard_key);
                    return Err(error);
                }
                // Crash safety: persist the per-lootId quarantine BEFORE the
                // POST, so a crash between request and response still blocks a
                // new batch for the same loot id after restart. If it cannot be
                // persisted, do not send the craft at all (fail closed).
                if let Err(error) =
                    self.add_quarantine_checked(current_item, &operation_id, &wallet_now)
                {
                    guards.remove(&guard_key);
                    if let Err(save_error) = persist_locked(&self.path, &guards) {
                        log::warn!("failed to persist guard rollback: {save_error}");
                    }
                    return Err(CoreError::loot(
                        LOOT_STALE_STATE,
                        format!("隔离记录无法写入：{error}"),
                    ));
                }
                // Reroll consumes several shards at once: also quarantine the
                // other two members so a crash cannot be bypassed by crafting
                // with one of them as the owner.
                if kind == BatchKind::Reroll {
                    for member in &current_item.group_loot_ids {
                        if member == &current_item.loot_id {
                            continue;
                        }
                        let mut member_item = current_item.clone();
                        member_item.loot_id = member.clone();
                        member_item.recipe_name = current_item.recipe_name.clone();
                        member_item.consume = vec![loot::ConsumeView {
                            loot_name: member.clone(),
                            quantity: 1,
                        }];
                        member_item.count_before = map_now
                            .get(member)
                            .and_then(|entry| entry.get("count"))
                            .and_then(Value::as_u64)
                            .unwrap_or(0);
                        if let Err(error) =
                            self.add_quarantine_checked(&member_item, &operation_id, &wallet_now)
                        {
                            guards.remove(&guard_key);
                            let _ = persist_locked(&self.path, &guards);
                            return Err(CoreError::loot(
                                LOOT_STALE_STATE,
                                format!("隔离记录无法写入：{error}"),
                            ));
                        }
                    }
                }
            }
            // POST, then judge: response is primary evidence; readback is the
            // fallback when the response is missing or inconclusive.
            let response = transport.post_json(&path, &body).await;
            let mut confirmed = false;
            let mut detail;
            let mut had_error = false;
            let mut explicit_4xx = false;
            let mut _transport_message = String::new();
            let mut rewards: Vec<loot::ConsumeView> = Vec::new();
            match &response {
                Ok(value) if kind == BatchKind::Reroll => {
                    rewards = loot::response_rewards(value);
                    // Reroll consumes the three named shards; the random result
                    // is not predictable, so the response confirms when every
                    // consumed shard is reported as removed (or the added
                    // result appears). Use the removed side only.
                    let evidence_repeat = 1;
                    let _ = evidence_repeat;
                    match loot::verify_craft_response(
                        value,
                        &current_item.consume,
                        &[],
                        current_item.repeat,
                    ) {
                        CraftEvidence::Confirmed => {
                            confirmed = true;
                            detail = "响应确认".to_string();
                        }
                        CraftEvidence::Contradicted(reason) => {
                            detail = format!("响应与预期不符：{reason}");
                        }
                        CraftEvidence::Inconclusive(reason) => {
                            detail = format!("响应无法判定：{reason}");
                        }
                    }
                }
                Ok(value) => {
                    rewards = loot::response_rewards(value);
                    match loot::verify_craft_response(
                        value,
                        &current_item.consume,
                        &current_item.produce,
                        current_item.repeat,
                    ) {
                        CraftEvidence::Confirmed => {
                            confirmed = true;
                            detail = "响应确认".to_string();
                        }
                        CraftEvidence::Contradicted(reason) => {
                            detail = format!("响应与预期不符：{reason}");
                        }
                        CraftEvidence::Inconclusive(reason) => {
                            detail = format!("响应无法判定：{reason}");
                        }
                    }
                }
                Err(error) => {
                    had_error = true;
                    explicit_4xx = error.is_explicit_4xx();
                    _transport_message = error.message.clone();
                    detail = format!("请求失败：{error}");
                }
            }
            // Readback fallback: only when there is no HTTP response at all or
            // the response could not be evaluated (missing/parse
            // inconclusive). A 2xx response that contradicts the expected
            // deltas is primary evidence and must not be overridden by an
            // unrelated inventory movement.
            let contradicted = detail.starts_with("响应与预期不符");
            if !confirmed && !contradicted {
                for delay in LOOT_READBACK_DELAYS_MS {
                    transport.sleep_ms(delay).await;
                    if let Ok(after_map) = loot::transport_map(transport).await {
                        if loot::verify_readback(
                            &map_now,
                            &after_map,
                            &current_item.consume,
                            if kind == BatchKind::Reroll {
                                &[]
                            } else {
                                &current_item.produce
                            },
                            current_item.repeat,
                        ) {
                            confirmed = true;
                            detail = format!("{detail}；读回确认已生效");
                            last_map = after_map;
                            break;
                        }
                        if after_map.get(&item.loot_id).and_then(|entry| entry.get("count")).and_then(Value::as_u64)
                            != map_now.get(&item.loot_id).and_then(|entry| entry.get("count")).and_then(Value::as_u64)
                        {
                            // Inventory moved but not in the expected direction:
                            // keep polling (settlement may lag) but never
                            // treat it as confirmed.
                        }
                        last_map = after_map;
                    }
                }
            }
            // After-count: use the latest map we have; when the response
            // alone confirmed the craft no readback loop ran, so refresh the
            // map once (best effort) so the audit records the real after count.
            if confirmed {
                if let Ok(after_map) = loot::transport_map(transport).await {
                    last_map = after_map;
                }
            }
            let count_after = if confirmed {
                Some(
                    last_map
                        .get(&item.loot_id)
                        .and_then(|entry| entry.get("count"))
                        .and_then(Value::as_u64)
                        .unwrap_or(0),
                )
            } else {
                last_map
                    .get(&item.loot_id)
                    .and_then(|entry| entry.get("count"))
                    .and_then(Value::as_u64)
            };
            if confirmed {
                self.clear_quarantine(&item.loot_id);
                for member in &current_item.group_loot_ids {
                    self.clear_quarantine(member);
                }
                self.update_guard_full(
                    &guard_key,
                    &request_hash,
                    Some(&current_item.item_hash),
                    true,
                    false,
                    unix_seconds(),
                );
                results.push(LootItemResult {
                    loot_id: item.loot_id.clone(),
                    // Report what the craft response says was gained: for
                    // reroll / chest opening this is the random reward.
                    rewards,
                    recipe_name: current_item.recipe_name.clone(),
                    repeat: item.repeat,
                    state: "completed".into(),
                    detail: detail.clone(),
                    count_before,
                    count_after,
                });
                self.audit.append(&LootAuditEntry {
                    at: unix_seconds() as i64,
                    batch_id: batch_id.to_string(),
                    loot_id: item.loot_id.clone(),
                    recipe: current_item.recipe_name.clone(),
                    repeat: item.repeat,
                    count_before,
                    count_after,
                    state: "completed".into(),
                    detail: detail.clone(),
                });
            } else if had_error && !explicit_4xx {
                // Transport error without a 4xx status: the outcome is unknown.
                self.update_guard_full(
                    &guard_key,
                    &request_hash,
                    Some(&current_item.item_hash),
                    false,
                    false,
                    unix_seconds(),
                );
                self.add_quarantine(current_item, &operation_id, &wallet_now);
                unknown_loot_ids.push(item.loot_id.clone());
                self.audit.append(&LootAuditEntry {
                    at: unix_seconds() as i64,
                    batch_id: batch_id.to_string(),
                    loot_id: item.loot_id.clone(),
                    recipe: current_item.recipe_name.clone(),
                    repeat: item.repeat,
                    count_before,
                    count_after,
                    state: "unknown".into(),
                    detail: format!("{detail}；operation={operation_id}"),
                });
                results.push(LootItemResult {
                    loot_id: item.loot_id.clone(),
                    rewards: Vec::new(),
                    recipe_name: current_item.recipe_name.clone(),
                    repeat: item.repeat,
                    state: "unknown".into(),
                    detail: format!("{detail}；结果未知，已隔离"),
                    count_before,
                    count_after,
                });
                self.finish_planned_consume(&mut planned_remaining_consume, current_item);
                progress(LootProgress {
                    batch_id: batch_id.to_string(),
                    completed: index + 1,
                    total,
                    current_loot_id: item.loot_id.clone(),
                    state: "unknown".into(),
                    detail: format!("{detail}；结果未知，已隔离"),
                });
                stopped_early = true;
                break;
            } else if had_error && explicit_4xx {
                // Explicit HTTP 4xx rejection with no readback effect: drop the
                // guard (a 4xx is the only response that proves nothing ran)
                // and lift the pending quarantine marker.
                self.clear_guard(&guard_key);
                self.clear_quarantine(&item.loot_id);
                results.push(LootItemResult {
                    loot_id: item.loot_id.clone(),
                    rewards: Vec::new(),
                    recipe_name: current_item.recipe_name.clone(),
                    repeat: item.repeat,
                    state: "failed".into(),
                    detail: detail.clone(),
                    count_before,
                    count_after,
                });
                self.audit.append(&LootAuditEntry {
                    at: unix_seconds() as i64,
                    batch_id: batch_id.to_string(),
                    loot_id: item.loot_id.clone(),
                    recipe: current_item.recipe_name.clone(),
                    repeat: item.repeat,
                    count_before,
                    count_after,
                    state: "failed".into(),
                    detail: detail.clone(),
                });
                stopped_early = true;
                break;
            } else {
                // The server answered 2xx (or a 5xx error) but the result could
                // not be proven: keep the guard as unknown and quarantine.
                self.update_guard_full(
                    &guard_key,
                    &request_hash,
                    Some(&current_item.item_hash),
                    false,
                    false,
                    unix_seconds(),
                );
                self.add_quarantine(current_item, &operation_id, &wallet_now);
                unknown_loot_ids.push(item.loot_id.clone());
                self.audit.append(&LootAuditEntry {
                    at: unix_seconds() as i64,
                    batch_id: batch_id.to_string(),
                    loot_id: item.loot_id.clone(),
                    recipe: current_item.recipe_name.clone(),
                    repeat: item.repeat,
                    count_before,
                    count_after,
                    state: "unknown".into(),
                    detail: format!("{detail}；operation={operation_id}"),
                });
                results.push(LootItemResult {
                    loot_id: item.loot_id.clone(),
                    rewards: Vec::new(),
                    recipe_name: current_item.recipe_name.clone(),
                    repeat: item.repeat,
                    state: "unknown".into(),
                    detail: format!("{detail}；结果无法确认，已隔离"),
                    count_before,
                    count_after,
                });
                self.finish_planned_consume(&mut planned_remaining_consume, current_item);
                progress(LootProgress {
                    batch_id: batch_id.to_string(),
                    completed: index + 1,
                    total,
                    current_loot_id: item.loot_id.clone(),
                    state: "unknown".into(),
                    detail: format!("{detail}；结果无法确认，已隔离"),
                });
                stopped_early = true;
                break;
            }
            self.finish_planned_consume(&mut planned_remaining_consume, current_item);
            progress(LootProgress {
                batch_id: batch_id.to_string(),
                completed: index + 1,
                total,
                current_loot_id: item.loot_id.clone(),
                state: "completed".into(),
                detail: detail.clone(),
            });
        }
        let completed_count = results
            .iter()
            .filter(|entry| entry.state == "completed")
            .count();
        let state = if unknown_loot_ids.is_empty() && !stopped_early && completed_count == total {
            "completed"
        } else if !unknown_loot_ids.is_empty() {
            "unknown"
        } else if stop_requested {
            "stopped"
        } else if completed_count > 0 {
            "partial"
        } else {
            "failed"
        };
        let detail = match state {
            "completed" => format!("已完成 {completed_count}/{total} 项"),
            "unknown" => format!(
                "已完成 {completed_count}/{total} 项，{} 项结果未知已隔离",
                unknown_loot_ids.len()
            ),
            "stopped" if completed_count == total => {
                format!("已完成 {completed_count}/{total} 项（停止请求在最后一项后生效）")
            }
            "stopped" => format!("已按请求停止：完成 {completed_count}/{total} 项"),
            "partial" => format!("完成 {completed_count}/{total} 项后中止"),
            _ => format!("未完成任何项目（完成 {completed_count}/{total}）"),
        };
        self.audit.append(&LootAuditEntry {
            at: unix_seconds() as i64,
            batch_id: batch_id.to_string(),
            loot_id: String::new(),
            recipe: String::new(),
            repeat: 0,
            count_before: 0,
            count_after: None,
            state: format!("batch-{state}"),
            detail: detail.clone(),
        });
        progress(LootProgress {
            batch_id: batch_id.to_string(),
            completed: completed_count,
            total,
            current_loot_id: String::new(),
            state: state.to_string(),
            detail: detail.clone(),
        });
        Ok(LootBatchResult {
            batch_id: batch_id.to_string(),
            kind: kind.as_str().to_string(),
            state: state.to_string(),
            items: results,
            stopped_early,
            plan_hash: plan.plan_hash.clone(),
            detail,
            unknown_loot_ids,
        })
    }

    fn finish_planned_consume(
        &self,
        planned_remaining_consume: &mut HashMap<String, u64>,
        item: &loot::PlanItem,
    ) {
        for entry in &item.consume {
            if let Some(remaining) = planned_remaining_consume.get_mut(&entry.loot_name) {
                *remaining = remaining
                    .saturating_sub(entry.quantity.saturating_mul(item.repeat as u64));
            }
        }
    }

    fn clear_quarantine(&self, loot_id: &str) {
        if let Ok(mut records) = self.quarantine.load() {
            if records.remove(loot_id).is_some() {
                if let Err(error) = self.quarantine.save(&records) {
                    log::warn!("failed to persist loot quarantine clear: {error}");
                }
            }
        }
    }

    fn add_quarantine(
        &self,
        item: &loot::PlanItem,
        operation_id: &str,
        wallet_before: &loot::LootWallet,
    ) {
        if let Err(error) = self.add_quarantine_checked(item, operation_id, wallet_before) {
            log::warn!("failed to persist loot quarantine: {error}");
        }
    }

    /// Persists the pre-POST quarantine record; returns an error instead of
    /// swallowing it so the caller can refuse to send the craft.
    fn add_quarantine_checked(
        &self,
        item: &loot::PlanItem,
        operation_id: &str,
        wallet_before: &loot::LootWallet,
    ) -> Result<(), String> {
        let mut records = self.quarantine.load()?;
        records.insert(
            item.loot_id.clone(),
            LootQuarantine {
                loot_id: item.loot_id.clone(),
                recipe_name: item.recipe_name.clone(),
                kind: item.kind.clone(),
                count_before: item.count_before,
                repeat: item.repeat,
                consume: item.consume.clone(),
                produce: item.produce.clone(),
                wallet_before: wallet_before.clone(),
                plan_hash: item.item_hash.clone(),
                operation_id: operation_id.to_string(),
                created_at: unix_seconds() as i64,
            },
        );
        self.quarantine
            .save(&records)
            .map_err(|error| error.to_string())
    }

    /// Exposes the batch lock so an integration test can hold it and observe
    /// the busy rejection deterministically.
    #[doc(hidden)]
    pub fn loot_lock_for_test(&self) -> &tokio::sync::Mutex<()> {
        &self.loot_lock
    }

    /// Reconciles quarantines against a fresh map for the overview/preview.
    pub async fn reconcile_quarantines(
        &self,
        map: &serde_json::Map<String, Value>,
        now: i64,
    ) -> Result<Vec<String>, CoreError> {
        let (active, _) = self.reconcile_quarantine_with(map, now).await?;
        Ok(active.into_iter().collect())
    }
}

