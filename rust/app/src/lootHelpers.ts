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

export function lootTypeLabel(lootType: string): string {
  return TYPE_LABELS[lootType] ?? lootType ?? "未知类型";
}

export function currencyLabel(lootName: string): string {
  switch (lootName) {
    case "CURRENCY_champion":
      return "蓝色精粹";
    case "CURRENCY_cosmetic":
      return "橙色精粹";
    case "CURRENCY_mythic":
      return "神话精粹";
    case "CURRENCY_event":
      return "活动代币";
    default:
      return lootName || "货币";
  }
}
