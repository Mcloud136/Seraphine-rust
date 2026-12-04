import { describe, expect, it } from "vitest";
import { augmentLabel, championLabel } from "./format";

describe("championLabel", () => {
  it("keeps normal names", () => {
    expect(championLabel("烬")).toBe("烬");
  });

  it("replaces unresolved champion markers", () => {
    expect(championLabel("@champion_name:202")).toBe("未知英雄 #202");
  });

  it("falls back for empty values", () => {
    expect(championLabel()).toBe("未知英雄");
    expect(championLabel("   ")).toBe("未知英雄");
  });

  it("hides other markers", () => {
    expect(championLabel("@champion:202")).toBe("未知英雄");
  });
});

describe("augmentLabel", () => {
  it("keeps normal names", () => {
    expect(augmentLabel("小丑的匕首")).toBe("小丑的匕首");
  });

  it("replaces unresolved augment markers", () => {
    expect(augmentLabel("@augment_name:12")).toBe("未知强化 #12");
  });

  it("falls back for empty values", () => {
    expect(augmentLabel("")).toBe("未知强化");
  });

  it("hides other markers", () => {
    expect(augmentLabel("@augment:12")).toBe("未知强化");
  });
});
