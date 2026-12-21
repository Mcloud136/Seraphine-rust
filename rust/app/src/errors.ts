import { invoke } from "@tauri-apps/api/core";

export const DEFAULT_ERROR = "操作失败，请稍后重试。";

/// Shows a friendly message to the user while the technical detail goes to the
/// application log (via the ui_log command) for diagnosis.
export function friendlyError(
  cause: unknown,
  message: string = DEFAULT_ERROR,
): string {
  const detail =
    cause instanceof Error
      ? `${cause.name}: ${cause.message}`
      : typeof cause === "string"
        ? cause
        : JSON.stringify(cause);
  void invoke("ui_log", { message: detail }).catch(() => undefined);
  if (/NotConnected|not connected|客户端未连接/i.test(detail)) {
    return "请先连接英雄联盟客户端。";
  }
  if (/SummonerNotFound|未找到召唤师/i.test(detail)) {
    return "未找到该玩家，请检查名称后重试。";
  }
  // Loot errors carry a stable machine code (seraphine_core::loot).
  const lootMessages: Record<string, string> = {
    LOOT_BUSY: "另一个战利品批次正在执行，请等待完成后再试。",
    LOOT_STALE_PREVIEW: "库存或配方已变化，预览已过期，请关闭并重新预览确认。",
    LOOT_DISABLED: "客户端当前未启用战利品功能。",
    LOOT_BLOCKED_PHASE: "当前游戏阶段不允许合成或分解，请回到客户端大厅后再试。",
    LOOT_NOT_ALLOWED: "该物品不支持此操作（首期仅支持分解碎片与升级碎片）。",
    LOOT_INSUFFICIENT: "库存或精髓不足。",
    LOOT_DUPLICATE_ITEM: "同一批次中不能重复选择同一物品。",
    LOOT_MIXED_BATCH: "同一批次只能包含分解或升级中的一种操作。",
    LOOT_OUTCOME_UNKNOWN: "该物品上次操作结果未知，正在隔离核对，请稍后刷新。",
    LOOT_BATCH_TOO_LARGE: "单批最多 50 项。",
    LOOT_INVALID_ITEM: "物品或配方数据无效。",
    LOOT_STALE_STATE: "读取实时库存失败，请重试。",
  };
  for (const [code, friendly] of Object.entries(lootMessages)) {
    if (detail.includes(code)) return friendly;
  }
  return message;
}