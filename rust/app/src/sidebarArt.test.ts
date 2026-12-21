import { describe, expect, it } from "vitest";
import {
  SIDEBAR_NAV_IDS,
  emptySidebarNav,
  homeArtPath,
  resolveSlots,
  type SidebarAssetIndex,
} from "./sidebarArt";

function index(partial: Partial<SidebarAssetIndex>): SidebarAssetIndex {
  return {
    skin: "gwen",
    source: "scan",
    sidebarBackground: null,
    backgrounds: [],
    nav: {},
    shared: [],
    hero: null,
    idle: null,
    ...partial,
  };
}

describe("sidebar artwork slots", () => {
  it("keeps every navigation id in the sidebar order", () => {
    expect(SIDEBAR_NAV_IDS).toEqual([
      "home",
      "search",
      "gameinfo",
      "tft",
      "opgg",
      "functions",
      "auxiliary",
      "loot",
      "settings",
    ]);
  });

  it("returns empty slots without an index", () => {
    const slots = resolveSlots(null);
    expect(slots.source).toBe("none");
    expect(slots.sidebarBackground).toBeNull();
    expect(slots.nav).toEqual(
      emptySidebarNav({ rest: null, follower: null, background: null }),
    );
  });

  it("uses the first candidate for the row and the second for the follower", () => {
    const slots = resolveSlots(
      index({
        nav: {
          home: {
            rest: "candidates/gwen/home/a.png",
            follower: "candidates/gwen/home/b.png",
            background: null,
          },
        },
      }),
    );
    expect(slots.nav.home.rest).toBe("candidates/gwen/home/a.png");
    expect(slots.nav.home.follower).toBe("candidates/gwen/home/b.png");
  });

  it("falls back to the same picture when a row has one candidate", () => {
    const slots = resolveSlots(
      index({
        nav: { home: { rest: "only.png", follower: null, background: null } },
      }),
    );
    expect(slots.nav.home.follower).toBe("only.png");
  });

  it("keeps the per-row backdrop and the skin backdrop", () => {
    const slots = resolveSlots(
      index({
        source: "curated",
        sidebarBackground: "skins/miku/sidebar.jpg",
        nav: {
          home: { rest: "a.png", follower: "b.png", background: "home.jpg" },
        },
      }),
    );
    expect(slots.sidebarBackground).toBe("skins/miku/sidebar.jpg");
    expect(slots.nav.home.background).toBe("home.jpg");
    expect(slots.nav.search.background).toBeNull();
  });

  it("fills rows without their own folder from the shared pool", () => {
    const slots = resolveSlots(
      index({
        nav: { home: { rest: "own.png", follower: null, background: null } },
        shared: ["s1.png", "s2.png"],
      }),
    );
    expect(slots.nav.home.rest).toBe("own.png");
    expect(slots.nav.search.rest).toBe("s1.png");
    expect(slots.nav.gameinfo.rest).toBe("s2.png");
    expect(slots.nav.tft.rest).toBe("s1.png");
    expect(slots.nav.opgg.rest).toBe("s2.png");
    expect(slots.nav.functions.rest).toBe("s1.png");
    expect(slots.nav.auxiliary.rest).toBe("s2.png");
    expect(slots.nav.loot.rest).toBe("s1.png");
    expect(slots.nav.settings.rest).toBe("s2.png");
    expect(slots.nav.search.follower).toBe("s1.png");
  });

  it("keeps the curated hero and idle slots", () => {
    const slots = resolveSlots(
      index({ hero: "skins/miku/hero.png", idle: "skins/miku/idle.png" }),
    );
    expect(slots.hero).toBe("skins/miku/hero.png");
    expect(slots.idle).toBe("skins/miku/idle.png");
    // An index from an older backend simply has no home slot.
    expect(resolveSlots(null).hero).toBeNull();
    expect(resolveSlots(null).idle).toBeNull();
  });
});

describe("home illustration priority", () => {
  const homeRow = {
    rest: "candidates/gwen/home/gwen-home-1.png",
    follower: "candidates/gwen/home/gwen-home-2.png",
    background: null,
  };

  it("prefers the curated hero slot over everything else", () => {
    expect(
      homeArtPath(
        index({
          hero: "skins/miku/hero.png",
          idle: "skins/miku/idle.png",
          nav: { home: homeRow },
        }),
      ),
    ).toBe("skins/miku/hero.png");
  });

  it("falls back to the idle slot before the home row", () => {
    expect(
      homeArtPath(index({ idle: "skins/miku/idle.png", nav: { home: homeRow } })),
    ).toBe("skins/miku/idle.png");
  });

  it("uses the home row character when no curated slot exists", () => {
    expect(homeArtPath(index({ nav: { home: homeRow } }))).toBe(
      "candidates/gwen/home/gwen-home-2.png",
    );
    // A row with only the resting picture still resolves.
    expect(
      homeArtPath(
        index({
          nav: {
            home: { rest: "only.png", follower: null, background: null },
          },
        }),
      ),
    ).toBe("only.png");
  });

  it("resolves to nothing when the index has no art at all", () => {
    expect(homeArtPath(index({}))).toBeNull();
    expect(homeArtPath(null)).toBeNull();
  });

  it("tolerates an index without the fields", () => {
    const legacy = {
      skin: "gwen",
      source: "scan",
      sidebarBackground: null,
      backgrounds: [],
      nav: {},
      shared: [],
    } as SidebarAssetIndex;
    expect(homeArtPath(legacy)).toBeNull();
  });
});
