import type { AppConfig } from "./config";

/**
 * In-app animation decision.
 *
 * Product decision (2026-12-11): the 「动画效果」 setting was removed from the
 * settings page and motion is **always on**. The system reduced-motion
 * preference is deliberately ignored: `data-motion` is always `full`. The
 * parsing helpers stay for compatibility with stored configurations and older
 * call sites.
 *
 * The resolved value is published as `data-motion` on the root element; the
 * stylesheet gates every animation and transition on that attribute.
 */

export type AnimationMode = "system" | "always";
export type MotionSetting = "reduce" | "full";

export const REDUCED_MOTION_QUERY = "(prefers-reduced-motion: reduce)";
const ANIMATION_STORAGE_KEY = "seraphine.animationMode";

/** Kept for compatibility: the product decision is always-on motion. */
export function resolveAnimationMode(_raw: unknown): AnimationMode {
  return "always";
}

/**
 * Mode cached by the previous run, so the very first frame already publishes
 * the right `data-motion`. A missing or unreadable cache falls back to the
 * default; the stored configuration stays the source of truth.
 */
export function cachedAnimationMode(): AnimationMode {
  if (typeof window === "undefined") return "always";
  try {
    // Read the stored value to keep the key meaningful, but the decision is
    // always-on regardless of what an old configuration says.
    window.localStorage.getItem(ANIMATION_STORAGE_KEY);
    return "always";
  } catch {
    return "always";
  }
}

/** Caches the mode for the next first frame; storage is optional. */
export function cacheAnimationMode(mode: AnimationMode): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(ANIMATION_STORAGE_KEY, mode);
  } catch {
    // Storage is optional; the attribute on the root element is the truth.
  }
}

/**
 * `always` overrides the system preference; `system` follows it.
 *
 * Only `system` + system-reduce yields `reduce`; every other combination runs
 * the animations, which is exactly what the app did before this switch existed.
 */
export function resolveMotion(
  mode: AnimationMode,
  systemReduced: boolean,
): MotionSetting {
  if (mode === "always") return "full";
  return systemReduced ? "reduce" : "full";
}

/**
 * The setting for a configuration. Since the product decision is always-on,
 * neither the stored mode nor the system preference can turn motion off.
 */
export function motionForConfig(
  _config: AppConfig | null,
  _systemReduced: boolean,
): MotionSetting {
  return "full";
}

/** Reads the system preference once; `false` when it cannot be queried. */
export function readSystemReduced(): boolean {
  if (typeof window === "undefined") return false;
  if (typeof window.matchMedia !== "function") return false;
  try {
    return window.matchMedia(REDUCED_MOTION_QUERY).matches;
  } catch {
    return false;
  }
}

/** Publishes the resolved setting on the root element. */
export function applyMotion(setting: MotionSetting): void {
  if (typeof document === "undefined") return;
  const root = document.documentElement as HTMLElement | undefined;
  if (!root || !root.dataset) return;
  root.dataset.motion = setting;
}

/**
 * Calls `listener` whenever the system preference changes. Returns the
 * unsubscribe function; a platform without `matchMedia` never fires.
 */
export function subscribeSystemReduced(
  listener: (reduced: boolean) => void,
): () => void {
  if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
    return () => undefined;
  }
  let query: MediaQueryList;
  try {
    query = window.matchMedia(REDUCED_MOTION_QUERY);
  } catch {
    return () => undefined;
  }
  const handler = () => listener(query.matches);
  if (typeof query.addEventListener === "function") {
    query.addEventListener("change", handler);
    return () => query.removeEventListener("change", handler);
  }
  // Older WebKit only ships the deprecated listener API.
  const legacy = query as MediaQueryList & {
    addListener?: (callback: () => void) => void;
    removeListener?: (callback: () => void) => void;
  };
  legacy.addListener?.(handler);
  return () => legacy.removeListener?.(handler);
}
