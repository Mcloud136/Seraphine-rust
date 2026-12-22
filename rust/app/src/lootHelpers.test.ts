import { describe, expect, it } from "vitest";
import {
  WALLET_META,
  batchKindLabel,
  currencyLabel,
  knownLootName,
  lootTypeLabel,
  progressStateLabel,
  recipeTypeLabel,
} from "./lootHelpers";

describe("loot localization", () => {
  it("uses the official zh_CN names instead of raw identifiers", () => {
    expect(knownLootName("CURRENCY_champion")).toBe("蓝色精萃");
    expect(knownLootName("CURRENCY_cosmetic")).toBe("橙色精萃");
    expect(knownLootName("CURRENCY_mythic")).toBe("神话精萃");
    expect(knownLootName("MATERIAL_key")).toBe("海克斯科技钥匙");
    expect(knownLootName("CHEST_champion_mastery")).toBe("英雄成就宝箱");
    expect(knownLootName("CHAMPION_RENTAL_90001")).toBeUndefined();
  });

  it("never surfaces raw loot or recipe identifiers as labels", () => {
    expect(currencyLabel("CURRENCY_champion")).toBe("蓝色精萃");
    expect(currencyLabel("UNKNOWN_CURRENCY")).toBe("货币");
    expect(lootTypeLabel("CHAMPION_RENTAL")).toBe("英雄碎片");
    expect(lootTypeLabel("SKIN_RENTAL")).toBe("皮肤碎片");
    expect(lootTypeLabel("UNKNOWN_TYPE")).toBe("未知类型");
    expect(recipeTypeLabel("DISENCHANT")).toBe("分解");
    expect(recipeTypeLabel("UPGRADE")).toBe("升级");
    expect(recipeTypeLabel("REROLL")).toBe("重随");
    expect(recipeTypeLabel("OPEN")).toBe("开启");
    expect(recipeTypeLabel("MYSTERY")).toBe("其他配方");
    expect(progressStateLabel("completed")).toBe("已完成");
    expect(progressStateLabel("unknown")).toBe("结果未知");
    expect(batchKindLabel("disenchant")).toBe("分解");
    expect(batchKindLabel("upgrade")).toBe("升级");
    expect(batchKindLabel("open")).toBe("开启");
    expect(batchKindLabel("reroll")).toBe("三合一");
  });

  it("gives every wallet currency a label and a verified game-data icon", () => {
    expect(WALLET_META.map((entry) => entry.lootId)).toEqual([
      "CURRENCY_champion",
      "CURRENCY_cosmetic",
      "CURRENCY_mythic",
    ]);
    expect(WALLET_META.map((entry) => entry.label)).toEqual([
      "蓝色精萃",
      "橙色精萃",
      "神话精萃",
    ]);
    for (const entry of WALLET_META) {
      expect(entry.fallbackIcon).toMatch(/^\/lol-game-data\/assets\/ASSETS\/Loot\/.+\.png$/);
    }
  });
});
