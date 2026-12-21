import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { createAssetCache } from "./assetCache";
import type { SkinId } from "./theme";

/** Navigation ids in sidebar order; the candidate folders use the same ids. */
export const SIDEBAR_NAV_IDS = [
  "home",
  "search",
  "gameinfo",
  "tft",
  "opgg",
  "functions",
  "auxiliary",
  "loot",
  "settings",
] as const;

export type SidebarNavId = (typeof SIDEBAR_NAV_IDS)[number];

/** Payload of the `sidebar_assets` command. Paths are relative to `theme-assets/`. */
export interface SidebarAssetIndex {
  skin: string;
  source: "curated" | "manifest" | "scan" | "none";
  sidebarBackground: string | null;
  backgrounds: string[];
  nav: Record<string, SidebarNavSlotPaths>;
  shared: string[];
  /** Curated `home.hero` slot; absent on an older index. */
  hero?: string | null;
  /** Curated `follower.idle` slot; absent on an older index. */
  idle?: string | null;
}

export interface SidebarNavSlotPaths {
  rest: string | null;
  follower: string | null;
  background: string | null;
}

export interface SidebarNavSlot {
  rest: string | null;
  follower: string | null;
  background: string | null;
}

export interface SidebarSlots {
  source: SidebarAssetIndex["source"];
  sidebarBackground: string | null;
  hero: string | null;
  idle: string | null;
  nav: Record<SidebarNavId, SidebarNavSlot>;
}

/** Resolved artwork: data URLs, `null` where the slot is empty. */
export interface SidebarArt {
  source: SidebarAssetIndex["source"];
  sidebarBackground: string | null;
  hero: string | null;
  idle: string | null;
  /** Resolved home page illustration (see `homeArtPath`). */
  home: string | null;
  nav: Record<SidebarNavId, SidebarNavSlot>;
}

/**
 * Home page illustration, in priority order:
 *
 * 1. the curated `home.hero` slot;
 * 2. the curated `follower.idle` slot;
 * 3. the home row's own character (`nav.home`, curated or candidate) — the
 *    chibi sticker the sidebar shows on the home row;
 * 4. `null`, so the caller falls back to the cached hero image and then to the
 *    abstract placeholder.
 *
 * Every path is verified against the files on disk by the backend, so a stale
 * manifest simply yields `null`.
 */
export function homeArtPath(index: SidebarAssetIndex | null): string | null {
  if (!index) return null;
  const home = index.nav?.home;
  return index.hero ?? index.idle ?? home?.follower ?? home?.rest ?? null;
}

export function emptySidebarNav<T>(value: T): Record<SidebarNavId, T> {
  return {
    home: value,
    search: value,
    gameinfo: value,
    functions: value,
    opgg: value,
    tft: value,
    auxiliary: value,
    loot: value,
    settings: value,
  };
}

function emptySlot(): SidebarNavSlot {
  return { rest: null, follower: null, background: null };
}

/**
 * Turns the asset index into one slot per navigation item.
 *
 * A folder dedicated to the navigation item always wins; the remaining items
 * are filled from the shared pool in order, so two rows never show the same
 * character while the pool is large enough. The pool wraps when it is smaller
 * than the number of empty slots. A row with a single candidate uses the same
 * picture for the resting slot and the follower.
 */
export function resolveSlots(index: SidebarAssetIndex | null): SidebarSlots {
  const slots: SidebarSlots = {
    source: index?.source ?? "none",
    sidebarBackground: index?.sidebarBackground ?? null,
    hero: index?.hero ?? null,
    idle: index?.idle ?? null,
    nav: emptySidebarNav<SidebarNavSlot>(emptySlot()),
  };
  if (!index) return slots;

  // A fresh object per row: `emptySidebarNav` hands out one shared instance.
  const unresolved: SidebarNavId[] = [];
  for (const id of SIDEBAR_NAV_IDS) {
    const own = index.nav?.[id];
    slots.nav[id] = {
      rest: own?.rest ?? null,
      follower: own?.follower ?? own?.rest ?? null,
      background: own?.background ?? null,
    };
    if (!slots.nav[id].rest) unresolved.push(id);
  }
  const shared = index.shared ?? [];
  if (shared.length) {
    unresolved.forEach((id, position) => {
      const rest = shared[position % shared.length];
      slots.nav[id] = { rest, follower: rest, background: slots.nav[id].background };
    });
  }
  return slots;
}

const cache = createAssetCache({
  // The asset protocol streams the file to the webview; the command only
  // validates and canonicalises the path, with the same rules as before.
  fetchAsset: async (rel) =>
    convertFileSrc(await invoke<string>("sidebar_asset_path", { rel })),
  // Artwork is local; a miss must not be retried aggressively.
  retryDelays: [0],
  failureTtlMs: 30_000,
});

const loaded = new Map<SkinId, SidebarArt>();

/**
 * Loads the sidebar artwork of a skin. A missing cache, a broken manifest or an
 * unreadable file never throws: the affected slot simply stays empty and the
 * caller falls back to the abstract chibi placeholder.
 */
export async function loadSidebarArt(skin: SkinId): Promise<SidebarArt> {
  const cached = loaded.get(skin);
  if (cached) return cached;

  let index: SidebarAssetIndex | null = null;
  try {
    index = await invoke<SidebarAssetIndex>("sidebar_assets", { skin });
  } catch {
    index = null;
  }
  const slots = resolveSlots(index);
  const homePath = homeArtPath(index);

  const relative = new Set<string>();
  if (slots.sidebarBackground) relative.add(slots.sidebarBackground);
  if (slots.hero) relative.add(slots.hero);
  if (slots.idle) relative.add(slots.idle);
  if (homePath) relative.add(homePath);
  for (const id of SIDEBAR_NAV_IDS) {
    const slot = slots.nav[id];
    for (const rel of [slot.rest, slot.follower, slot.background]) {
      if (rel) relative.add(rel);
    }
  }
  const urls = new Map<string, string>();
  await Promise.all(
    [...relative].map(async (rel) => {
      try {
        urls.set(rel, await cache.load(rel));
      } catch {
        // Slot stays empty; the placeholder covers it.
      }
    }),
  );

  const art: SidebarArt = {
    source: slots.source,
    sidebarBackground: slots.sidebarBackground
      ? (urls.get(slots.sidebarBackground) ?? null)
      : null,
    hero: slots.hero ? (urls.get(slots.hero) ?? null) : null,
    idle: slots.idle ? (urls.get(slots.idle) ?? null) : null,
    home: homePath ? (urls.get(homePath) ?? null) : null,
    nav: emptySidebarNav<SidebarNavSlot>(emptySlot()),
  };
  for (const id of SIDEBAR_NAV_IDS) {
    const slot = slots.nav[id];
    art.nav[id] = {
      rest: slot.rest ? (urls.get(slot.rest) ?? null) : null,
      follower: slot.follower ? (urls.get(slot.follower) ?? null) : null,
      background: slot.background ? (urls.get(slot.background) ?? null) : null,
    };
  }
  loaded.set(skin, art);
  return art;
}

/** Test helper: drops the in-memory artwork cache. */
export function resetSidebarArt(): void {
  loaded.clear();
  cache.reset();
}
