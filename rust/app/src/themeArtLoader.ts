import { invoke } from "@tauri-apps/api/core";
import { createAssetCache } from "./assetCache";
import type { SkinId } from "./theme";

export type ThemeArtKind = "hero" | "emblem";

/** Files the download script writes into the local theme asset cache. */
const ART_FILES: Record<SkinId, Partial<Record<ThemeArtKind, string>>> = {
  // Both skins ship curated artwork, so the home page never needs a hero file.
  grok: {},
  bat: {},
};

const cache = createAssetCache({
  fetchAsset: (name) => invoke<string>("theme_asset", { name }),
  // Artwork is local; a miss must not be retried aggressively.
  retryDelays: [0],
  failureTtlMs: 30_000,
});

/**
 * Loads themed artwork from the local cache. Returns `undefined` when the
 * artwork is not cached or disabled, so the caller can fall back to the
 * abstract placeholder without surfacing an error.
 */
export function loadThemeArt(
  skin: SkinId,
  kind: ThemeArtKind,
): Promise<string | undefined> {
  const name = ART_FILES[skin]?.[kind];
  if (!name) return Promise.resolve(undefined);
  return cache.load(name).catch(() => undefined);
}
