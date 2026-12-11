import { invoke } from "@tauri-apps/api/core";
import type { SkinId } from "./theme";

/**
 * Whole-window background (D v1). Each skin reuses an existing curated asset;
 * paths are relative to the `theme-assets/` root and are verified by the
 * backend like every other sidebar asset.
 */
const WINDOW_BG: Record<SkinId, string> = {
  miku: "skins/miku/follower-idle.png",
  gwen: "gwen-hero.jpg",
  star: "star-hero.jpg",
  grok: "skins/grok/follower-idle.png",
  bat: "skins/bat/window-bg.jpg",
};

let cached: { skin: SkinId; url: string } | null = null;

/**
 * Loads the background once per skin. A missing file never throws: the layer
 * simply stays hidden and the canvas colour shows through.
 */
export async function loadWindowBackground(
  skin: SkinId,
): Promise<string | null> {
  if (cached?.skin === skin) return cached.url;
  try {
    const url = await invoke<string>("sidebar_asset", { rel: WINDOW_BG[skin] });
    cached = { skin, url };
    return url;
  } catch {
    return null;
  }
}

/** Test helper: drops the per-skin background cache. */
export function resetWindowBackground(): void {
  cached = null;
}
