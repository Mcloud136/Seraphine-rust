import {
  createDarkTheme,
  createLightTheme,
  type BrandVariants,
  type Theme,
} from "@fluentui/react-components";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import type { AppConfig } from "./config";

type Rgb = [number, number, number];

export type SkinId = "grok" | "bat";

export interface SkinDefinition {
  id: SkinId;
  label: string;
  /** Brand base colour used to build the Fluent BrandVariants ramp. */
  brand: string;
  /** Fluent token overrides for the light theme (design.md §13.1). */
  light?: Partial<Theme>;
  /** Fluent token overrides for a skin that renders dark. */
  dark?: Partial<Theme>;
  /** Rendering mode; omitted means light. */
  mode?: "light" | "dark";
  /** Primary button colours; text contrast must stay >= 4.5:1. */
  button: { background: string; foreground: string };
  /** Text colour on tinted brand backgrounds (Badge tint, selected tab). */
  onTint: string;
  /** Deep accent used for links, switches, checkboxes and tab indicators. */
  accentDeep: string;
}

/**
 * Character theme skins. Adding a skin only means adding token data here and
 * a `:root[data-skin="…"]` block in styles.css — components stay untouched.
 */
export const SKINS: Record<SkinId, SkinDefinition> = {
  grok: {
    id: "grok",
    label: "Grok 金发哥特",
    brand: "#C9A227",
    light: {
      colorNeutralBackground2: "#FFFFFF",
      colorNeutralStroke2: "#E8DFD0",
      // Muted is #756A5A: 4.74:1 on the canvas, 4.96:1 on the soft surface.
      colorNeutralForeground3: "#756A5A",
      colorNeutralBackground3: "#FBF7F0",
      colorNeutralForeground1: "#2A2622",
      colorBrandStroke1: "#7A5E0F",
      colorBrandBackground2: "#F2E6C4",
      colorPaletteGreenBackground3: "#1F5238",
      colorPaletteRedBackground3: "#A03040",
      colorPaletteGreenBorder1: "#16402C",
      colorPaletteRedBorder1: "#7A1F2E",
    },
    button: { background: "#7A5E0F", foreground: "#FFF8E1" },
    onTint: "#2A2008",
    accentDeep: "#7A5E0F",
  },
  bat: {
    id: "bat",
    label: "Grok 蝙蝠娘",
    brand: "#8B5CF6",
    mode: "dark",
    dark: {
      colorNeutralBackground1: "#1D192B",
      colorNeutralBackground2: "#1D192B",
      colorNeutralBackground3: "#241F37",
      colorNeutralForeground1: "#F2EEFF",
      colorNeutralForeground2: "#CBC1EE",
      colorNeutralForeground3: "#A89BD6",
      colorNeutralStroke1: "#322A4A",
      colorNeutralStroke2: "#322A4A",
      colorBrandStroke1: "#A78BFA",
      colorBrandBackground2: "#2E2548",
      colorPaletteGreenBackground3: "#7EE2B0",
      colorPaletteRedBackground3: "#FF9DB4",
      colorPaletteGreenBorder1: "#14261F",
      colorPaletteRedBorder1: "#2E1622",
    },
    button: { background: "#7C3AED", foreground: "#FFFFFF" },
    onTint: "#F2EEFF",
    accentDeep: "#A78BFA",
  },
};

export const DEFAULT_SKIN: SkinId = "grok";
const DEFAULT_THEME_RGB: Rgb = [0, 159, 170];
const SKIN_STORAGE_KEY = "seraphine.skin";

export function resolveSkin(config: AppConfig | null): SkinId {
  const raw = config?.theme.skin;
  return raw === "grok" || raw === "bat" ? raw : DEFAULT_SKIN;
}

/** Applies the skin attribute and caches it for the first paint. */
export function applySkin(skin: SkinId): void {
  if (typeof document !== "undefined") {
    document.documentElement.dataset.skin = skin;
  }
  try {
    window.localStorage.setItem(SKIN_STORAGE_KEY, skin);
  } catch {
    // Storage is optional; the attribute above is the source of truth.
  }
}

/**
 * Hands the background back to the CSS variables after the first paint, so a
 * runtime skin switch is never overridden by the inline first-frame colour.
 */
export function clearFirstPaintBackground(): void {
  if (typeof document === "undefined") return;
  document.documentElement.style.background = "";
  document.body.style.background = "";
}

export function cachedSkin(): SkinId {
  try {
    const raw = window.localStorage.getItem(SKIN_STORAGE_KEY);
    return raw === "grok" || raw === "bat" ? raw : DEFAULT_SKIN;
  } catch {
    return DEFAULT_SKIN;
  }
}

function parseColor(value: string): Rgb | null {
  const raw = value.trim().replace(/^#/, "");
  const hex = raw.length === 8 ? raw.slice(2) : raw;
  if (!/^[0-9a-fA-F]{6}$/.test(hex)) return null;
  return [
    Number.parseInt(hex.slice(0, 2), 16),
    Number.parseInt(hex.slice(2, 4), 16),
    Number.parseInt(hex.slice(4, 6), 16),
  ];
}

function mix(from: Rgb, to: Rgb, weight: number): string {
  const channels = from.map((channel, index) =>
    Math.round(channel + (to[index] - channel) * weight),
  );
  return `#${channels
    .map((channel) => channel.toString(16).padStart(2, "0"))
    .join("")}`;
}

export function brandVariants(color: string): BrandVariants {
  const base = parseColor(color) ?? [0, 159, 170];
  const black: Rgb = [0, 0, 0];
  const white: Rgb = [255, 255, 255];
  return {
    10: mix(base, black, 0.85),
    20: mix(base, black, 0.7),
    30: mix(base, black, 0.55),
    40: mix(base, black, 0.4),
    50: mix(base, black, 0.25),
    60: mix(base, black, 0.12),
    70: mix(base, black, 0),
    80: mix(base, white, 0.12),
    90: mix(base, white, 0.24),
    100: mix(base, white, 0.36),
    110: mix(base, white, 0.48),
    120: mix(base, white, 0.6),
    130: mix(base, white, 0.7),
    140: mix(base, white, 0.8),
    150: mix(base, white, 0.9),
    160: mix(base, white, 0.95),
  };
}

/** True when the stored colour is still the shipped default (ARGB or RGB). */
export function isDefaultThemeColor(value: string | undefined): boolean {
  const parsed = parseColor(value ?? "");
  if (!parsed) return true;
  return parsed[0] === DEFAULT_THEME_RGB[0] &&
    parsed[1] === DEFAULT_THEME_RGB[1] &&
    parsed[2] === DEFAULT_THEME_RGB[2];
}

/**
 * Dark mode is not implemented for the skins, so an active skin always renders
 * light. The saved `themeMode` is never modified.
 */
export function usesDarkMode(config: AppConfig | null): boolean {
  if (!config) return false;
  if (resolveSkin(config)) return false;
  return config.theme.themeMode.toLowerCase() === "dark";
}

function withBrandTokens(theme: Theme, skin: SkinDefinition): Theme {
  const button = parseColor(skin.button.background) ?? DEFAULT_THEME_RGB;
  const deep = parseColor(skin.accentDeep) ?? DEFAULT_THEME_RGB;
  const black: Rgb = [0, 0, 0];
  return {
    ...theme,
    // Primary button: only these two tokens carry the button foreground.
    colorBrandBackground: skin.button.background,
    colorBrandBackgroundHover: mix(button, black, 0.08),
    colorBrandBackgroundPressed: mix(button, black, 0.16),
    colorBrandBackgroundSelected: mix(button, black, 0.08),
    colorNeutralForegroundOnBrand: skin.button.foreground,
    colorBrandForegroundInverted: skin.button.foreground,
    // Text on tinted brand backgrounds (Badge tint/outline, selected tab).
    colorBrandForeground1: skin.onTint,
    colorBrandForeground2: skin.onTint,
    colorBrandForeground2Hover: skin.onTint,
    colorBrandForeground2Pressed: skin.onTint,
    // Links, switches, checkboxes and tab indicators.
    colorCompoundBrandBackground: skin.accentDeep,
    colorCompoundBrandBackgroundHover: mix(deep, black, 0.08),
    colorCompoundBrandBackgroundPressed: mix(deep, black, 0.16),
    colorCompoundBrandForeground1: skin.accentDeep,
    colorCompoundBrandForeground1Hover: mix(deep, black, 0.08),
    colorCompoundBrandForeground1Pressed: mix(deep, black, 0.16),
    colorCompoundBrandStroke: skin.accentDeep,
    colorCompoundBrandStrokeHover: mix(deep, black, 0.08),
    colorCompoundBrandStrokePressed: mix(deep, black, 0.16),
    colorBrandForegroundLink: skin.accentDeep,
    colorBrandForegroundLinkHover: mix(deep, black, 0.08),
    colorBrandForegroundLinkPressed: mix(deep, black, 0.16),
    colorBrandForegroundLinkSelected: skin.accentDeep,
    colorBrandStroke1: skin.accentDeep,
    colorBrandStroke2: mix(deep, black, 0.16),
  };
}

export function buildTheme(config: AppConfig | null): Theme {
  const skin = SKINS[config ? resolveSkin(config) : cachedSkin()];
  const dark = skin.mode === "dark";
  const create = dark ? createDarkTheme : createLightTheme;
  const overrides = dark ? skin.dark : skin.light;
  if (!config) {
    // Before the configuration arrives, follow the cached skin so the first
    // paint matches the shell variables instead of the default Fluent theme.
    return withBrandTokens(
      { ...create(brandVariants(skin.brand)), ...overrides },
      skin,
    );
  }
  // A customised brand colour keeps priority over the skin brand; the skin
  // still drives surfaces, text, buttons and decoration tokens.
  const brand = isDefaultThemeColor(config.theme.themeColor)
    ? skin.brand
    : config.theme.themeColor;
  const base = create(brandVariants(brand));
  const themed = withBrandTokens({ ...base, ...overrides }, skin);
  const fonts = config.theme.fontFamilies
    .map((font) => font.trim())
    .filter(Boolean);
  return fonts.length ? { ...themed, fontFamilyBase: fonts.join(", ") } : themed;
}

export function zoomFor(value: string | undefined): number {
  if (!value || value.toLowerCase() === "auto") return 1;
  const zoom = Number(value);
  return Number.isFinite(zoom) && zoom > 0 ? zoom : 1;
}

export async function applyZoom(value: string | undefined): Promise<void> {
  try {
    await getCurrentWebview().setZoom(zoomFor(value));
  } catch {
    // Zoom is cosmetic; ignore failures on platforms without support.
  }
}
