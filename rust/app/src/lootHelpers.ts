import type { LootItemView } from "./lootTypes";

export function firstIconPath(item: Pick<LootItemView, "iconPaths">): string | undefined {
  return item.iconPaths?.[0];
}

const TYPE_LABELS: Record<string, string> = {
  CHAMPION_RENTAL: "英雄碎片",
  SKIN_RENTAL: "皮肤碎片",
  WARDSKIN_RENTAL: "守卫皮肤碎片",
  EMOTE_RENTAL: "表情碎片",
  STATSTONE_SHARD: "永恒星碑碎片",
  CHAMPION: "永久英雄",
  SKIN: "永久皮肤",
  WARDSKIN: "永久守卫皮肤",
  EMOTE: "永久表情",
  STATSTONE: "永恒星碑",
  COMPANION: "小小英雄",
  SUMMONERICON: "召唤师图标",
  CHEST: "宝箱",
  MATERIAL: "材料",
  CURRENCY: "货币",
  BOOST: "加成",
  NEXUS_FINISHER: "终结特效",
  TFT_DAMAGE_SKIN: "小小英雄特效",
  TFT_MAP_SKIN: "棋盘皮肤",
  TOURNAMENTLOGO: "赛事标志",
};

const KNOWN_LOOT_NAMES: Record<string, string> = {
  CURRENCY_champion: "蓝色精萃",
  CURRENCY_cosmetic: "橙色精萃",
  CURRENCY_mythic: "神话精萃",
  CURRENCY_event: "活动代币",
  MATERIAL_key: "海克斯科技钥匙",
  CHEST_champion_mastery: "英雄成就宝箱",
};

export function lootTypeLabel(lootType: string): string {
  return TYPE_LABELS[lootType] ?? "未知类型";
}

export function knownLootName(lootId: string): string | undefined {
  return KNOWN_LOOT_NAMES[lootId];
}

export function currencyLabel(lootName: string): string {
  return knownLootName(lootName) ?? "货币";
}

export type ValueDirection = "ge" | "le";

/** Inclusive value comparison used by the loot filter (大于等于 / 小于等于). */
export function compareValue(
  value: number,
  threshold: number,
  direction: ValueDirection,
): boolean {
  return direction === "ge" ? value >= threshold : value <= threshold;
}

/**
 * Selects shard ids matching the disenchant-value condition and the hero/skin
 * type checkboxes. The official `value` field is ignored: the only meaningful
 * number for disenchanting is the essence returned (`disenchantValue`). Hero
 * and skin shards are the only filterable types (permanent items are excluded
 * and checked manually). With neither type checked, both families are included.
 */
export function filterShardIds(
  items: Pick<
    LootItemView,
    "lootId" | "type" | "disenchantValue" | "count" | "disenchantEligible"
  >[],
  threshold: number,
  direction: ValueDirection,
  hero: boolean,
  skin: boolean,
  quarantined: Set<string>,
  limit = 50,
): string[] {
  const noTypeChosen = !hero && !skin;
  const wantHero = hero || noTypeChosen;
  const wantSkin = skin || noTypeChosen;
  return items
    .filter(
      (item) =>
        item.count > 0 &&
        item.disenchantEligible &&
        !quarantined.has(item.lootId),
    )
    .filter(
      (item) =>
        (wantHero && item.type === "CHAMPION_RENTAL") ||
        (wantSkin && item.type === "SKIN_RENTAL"),
    )
    .filter((item) => compareValue(item.disenchantValue, threshold, direction))
    .sort(
      (a, b) =>
        a.disenchantValue - b.disenchantValue ||
        a.lootId.localeCompare(b.lootId),
    )
    .slice(0, limit)
    .map((item) => item.lootId);
}

/** Labels for the batch kinds offered in the loot page. */
export function batchKindLabel(kind: string): string {
  switch (kind) {
    case "disenchant":
      return "分解";
    case "open":
      return "开启";
    case "reroll":
      return "三合一";
    default:
      return "操作";
  }
}

export function recipeTypeLabel(recipeType: string): string {
  switch (recipeType) {
    case "DISENCHANT":
      return "分解";
    case "UPGRADE":
      return "升级";
    case "REROLL":
      return "重随";
    case "OPEN":
      return "开启";
    case "REDEEM":
      return "兑换";
    default:
      return "其他配方";
  }
}

export function progressStateLabel(state: string): string {
  switch (state) {
    case "running":
      return "执行中";
    case "completed":
      return "已完成";
    case "failed":
      return "失败";
    case "unknown":
      return "结果未知";
    case "skipped":
      return "已跳过";
    case "stopped":
      return "已停止";
    case "partial":
      return "部分完成";
    default:
      return "处理中";
  }
}

export interface WalletMeta {
  lootId:
    | "CURRENCY_champion"
    | "CURRENCY_cosmetic"
    | "CURRENCY_mythic"
    | "MATERIAL_key";
  label: string;
  fallbackIcon: string;
}

/** Wallet strip entries shown above the loot list (currencies and keys).
 * Icons are the verified game-data assets served through the LCU endpoint. */
export const WALLET_META: WalletMeta[] = [
  {
    lootId: "CURRENCY_champion",
    label: currencyLabel("CURRENCY_champion"),
    fallbackIcon: "/lol-game-data/assets/ASSETS/Loot/currency_champion.png",
  },
  {
    lootId: "CURRENCY_cosmetic",
    label: currencyLabel("CURRENCY_cosmetic"),
    fallbackIcon: "/lol-game-data/assets/ASSETS/Loot/currency_cosmetic.png",
  },
  {
    lootId: "CURRENCY_mythic",
    label: currencyLabel("CURRENCY_mythic"),
    fallbackIcon: "/lol-game-data/assets/ASSETS/Loot/Mythic_Essence_490px.png",
  },
  {
    lootId: "MATERIAL_key",
    label: knownLootName("MATERIAL_key") ?? "海克斯科技钥匙",
    fallbackIcon: "/lol-game-data/assets/ASSETS/Loot/hextechkey_490x490reward.png",
  },
];
