import { describe, expect, it } from "vitest";
import {
  WALLET_META,
  batchKindLabel,
  compareValue,
  currencyLabel,
  executionSpecs,
  filterShardIds,
  knownLootName,
  lootTypeLabel,
  progressStateLabel,
  recipeTypeLabel,
  rerollConsumedRows,
  rerollFamilySummary,
  rerollRewardSummary,
} from "./lootHelpers";
import type { CraftPlan } from "./lootTypes";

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
    expect(batchKindLabel("open")).toBe("开启");
    expect(batchKindLabel("reroll")).toBe("三合一");
  });

  it("gives every wallet currency a label and a verified game-data icon", () => {
    expect(WALLET_META.map((entry) => entry.lootId)).toEqual([
      "CURRENCY_champion",
      "CURRENCY_cosmetic",
      "CURRENCY_mythic",
      "MATERIAL_key",
    ]);
    expect(WALLET_META.map((entry) => entry.label)).toEqual([
      "蓝色精萃",
      "橙色精萃",
      "神话精萃",
      "海克斯科技钥匙",
    ]);
    for (const entry of WALLET_META) {
      expect(entry.fallbackIcon).toMatch(/^\/lol-game-data\/assets\/ASSETS\/Loot\/.+\.png$/);
    }
  });
});

describe("loot value and type filter", () => {
  const items = [
    { lootId: "H_LOW", type: "CHAMPION_RENTAL", disenchantValue: 450, count: 1, disenchantEligible: true },
    { lootId: "H_MID", type: "CHAMPION_RENTAL", disenchantValue: 1500, count: 2, disenchantEligible: true },
    { lootId: "H_HIGH", type: "CHAMPION_RENTAL", disenchantValue: 3150, count: 1, disenchantEligible: true },
    { lootId: "S_LOW", type: "SKIN_RENTAL", disenchantValue: 900, count: 1, disenchantEligible: true },
    { lootId: "S_MID", type: "SKIN_RENTAL", disenchantValue: 1500, count: 1, disenchantEligible: true },
    { lootId: "S_HIGH", type: "SKIN_RENTAL", disenchantValue: 6900, count: 1, disenchantEligible: true },
    { lootId: "PERM", type: "CHAMPION", disenchantValue: 3150, count: 1, disenchantEligible: false },
    { lootId: "LOCKED", type: "CHAMPION_RENTAL", disenchantValue: 2400, count: 1, disenchantEligible: true },
  ];

  it("uses inclusive value comparisons", () => {
    expect(compareValue(1500, 1500, "ge")).toBe(true);
    expect(compareValue(1500, 1500, "le")).toBe(true);
    expect(compareValue(1499, 1500, "ge")).toBe(false);
    expect(compareValue(1501, 1500, "le")).toBe(false);
  });

  it("filters shards by value and type together", () => {
    const none = new Set<string>();
    expect(filterShardIds(items, 1500, "ge", false, false, none)).toEqual([
      "H_MID",
      "S_MID",
      "LOCKED",
      "H_HIGH",
      "S_HIGH",
    ]);
    expect(filterShardIds(items, 1500, "ge", true, false, none)).toEqual([
      "H_MID",
      "LOCKED",
      "H_HIGH",
    ]);
    expect(filterShardIds(items, 1500, "ge", false, true, none)).toEqual([
      "S_MID",
      "S_HIGH",
    ]);
    expect(filterShardIds(items, 1500, "le", true, true, none)).toEqual([
      "H_LOW",
      "S_LOW",
      "H_MID",
      "S_MID",
    ]);
    expect(filterShardIds(items, 1500, "le", false, true, none)).toEqual([
      "S_LOW",
      "S_MID",
    ]);
  });

  it("ignores the official value and filters by disenchant value only", () => {
    const items = [
      { lootId: "A", type: "CHAMPION_RENTAL", value: 3150, disenchantValue: 630, count: 1, disenchantEligible: true },
      { lootId: "B", type: "CHAMPION_RENTAL", value: 1575, disenchantValue: 1260, count: 1, disenchantEligible: true },
    ] as const;
    expect(filterShardIds([...items], 1000, "ge", true, false, new Set())).toEqual(["B"]);
    expect(filterShardIds([...items], 1000, "le", true, false, new Set())).toEqual(["A"]);
    expect(filterShardIds([...items], 630, "ge", false, false, new Set())).toEqual(["A", "B"]);
  });

  it("excludes quarantined items and respects the limit", () => {
    const quarantined = new Set(["H_MID"]);
    expect(filterShardIds(items, 1500, "ge", true, false, quarantined)).toEqual([
      "LOCKED",
      "H_HIGH",
    ]);
    expect(filterShardIds(items, 0, "ge", false, false, new Set(), 3)).toEqual([
      "H_LOW",
      "S_LOW",
      "H_MID",
    ]);
  });
});

describe("reroll execution and preview helpers", () => {
  const rerollPlan = {
    batchKind: "reroll",
    items: [
      {
        lootId: "H1",
        recipeName: "CHAMPION_reroll",
        repeat: 1,
        groupLootIds: ["H1", "H2", "H3"],
        consume: [],
      },
      {
        lootId: "H4",
        recipeName: "CHAMPION_reroll",
        repeat: 1,
        groupLootIds: ["H4", "H5", "H6"],
        consume: [],
      },
      {
        lootId: "S1",
        recipeName: "SKIN_reroll",
        repeat: 1,
        groupLootIds: ["S1", "S2", "S3"],
        consume: [],
      },
    ],
  } as unknown as Pick<CraftPlan, "batchKind" | "items">;

  it("sends every shard of every group to the batch, not only group owners", () => {
    expect(executionSpecs(rerollPlan)).toEqual([
      { lootId: "H1", repeat: 1 },
      { lootId: "H2", repeat: 1 },
      { lootId: "H3", repeat: 1 },
      { lootId: "H4", repeat: 1 },
      { lootId: "H5", repeat: 1 },
      { lootId: "H6", repeat: 1 },
      { lootId: "S1", repeat: 1 },
      { lootId: "S2", repeat: 1 },
      { lootId: "S3", repeat: 1 },
    ]);
    expect(executionSpecs(rerollPlan).length % 3).toBe(0);
  });

  it("keeps disenchant specs as planned, including repeats", () => {
    const plan = {
      batchKind: "disenchant",
      items: [
        { lootId: "H1", recipeName: "CHAMPION_RENTAL_disenchant", repeat: 2, groupLootIds: [], consume: [] },
      ],
    } as unknown as Pick<CraftPlan, "batchKind" | "items">;
    expect(executionSpecs(plan)).toEqual([{ lootId: "H1", repeat: 2 }]);
  });

  it("summarizes random hero/skin rewards by count", () => {
    expect(rerollRewardSummary(rerollPlan)).toEqual([
      { kind: "hero", label: "随机永久英雄", count: 2 },
      { kind: "skin", label: "随机永久皮肤", count: 1 },
    ]);
  });

  it("groups rerolls into one family block when only one kind is selected", () => {
    const heroOnly = {
      batchKind: "reroll",
      items: [
        { lootId: "H1", recipeName: "CHAMPION_reroll", repeat: 1, groupLootIds: ["H1", "H2", "H3"], consume: [] },
        { lootId: "H4", recipeName: "CHAMPION_reroll", repeat: 1, groupLootIds: ["H4", "H5", "H6"], consume: [] },
      ],
    } as unknown as Pick<CraftPlan, "batchKind" | "items">;
    expect(rerollFamilySummary(heroOnly)).toEqual([
      {
        kind: "hero",
        shardLabel: "英雄碎片",
        rewardLabel: "随机永久英雄",
        shardCount: 6,
        rewardCount: 2,
        lootIds: ["H1", "H2", "H3", "H4", "H5", "H6"],
      },
    ]);
    expect(rerollFamilySummary(rerollPlan)).toEqual([
      {
        kind: "hero",
        shardLabel: "英雄碎片",
        rewardLabel: "随机永久英雄",
        shardCount: 6,
        rewardCount: 2,
        lootIds: ["H1", "H2", "H3", "H4", "H5", "H6"],
      },
      {
        kind: "skin",
        shardLabel: "皮肤碎片",
        rewardLabel: "随机永久皮肤",
        shardCount: 3,
        rewardCount: 1,
        lootIds: ["S1", "S2", "S3"],
      },
    ]);
  });

  it("lists consumed shards with their group index", () => {
    expect(rerollConsumedRows(rerollPlan)).toEqual([
      { lootId: "H1", group: 0 },
      { lootId: "H2", group: 0 },
      { lootId: "H3", group: 0 },
      { lootId: "H4", group: 1 },
      { lootId: "H5", group: 1 },
      { lootId: "H6", group: 1 },
      { lootId: "S1", group: 2 },
      { lootId: "S2", group: 2 },
      { lootId: "S3", group: 2 },
    ]);
  });
});
