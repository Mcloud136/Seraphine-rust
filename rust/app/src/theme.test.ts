import { describe, expect, it } from "vitest";
import {
  DEFAULT_SKIN,
  SKINS,
  applySkin,
  buildTheme,
  cachedSkin,
  isDefaultThemeColor,
  resolveSkin,
  usesDarkMode,
  type SkinId,
} from "./theme";
import type { AppConfig } from "./config";

function config(theme: Partial<AppConfig["theme"]>): AppConfig {
  return {
    schemaVersion: 1,
    general: {} as AppConfig["general"],
    functions: {} as AppConfig["functions"],
    personalization: {} as AppConfig["personalization"],
    theme: {
      fontFamilies: [],
      themeColor: "#ff009faa",
      themeMode: "Light",
      ...theme,
    } as AppConfig["theme"],
    other: {},
  };
}

describe("resolveSkin", () => {
  it("falls back to the default skin for old configurations", () => {
    expect(DEFAULT_SKIN).toBe("bat");
    expect(resolveSkin(config({}))).toBe(DEFAULT_SKIN);
    expect(resolveSkin(null)).toBe(DEFAULT_SKIN);
  });

  it("accepts the two shipped skins and migrates removed ones", () => {
    expect(resolveSkin(config({ skin: "grok" }))).toBe("grok");
    expect(resolveSkin(config({ skin: "bat" }))).toBe("bat");
    // miku / gwen / star were removed; their configurations fall back.
    expect(resolveSkin(config({ skin: "miku" }))).toBe(DEFAULT_SKIN);
    expect(resolveSkin(config({ skin: "gwen" }))).toBe(DEFAULT_SKIN);
    expect(resolveSkin(config({ skin: "unknown" }))).toBe(DEFAULT_SKIN);
    expect(Object.keys(SKINS)).toHaveLength(2);
  });

  it("registers a brand colour for every skin", () => {
    for (const id of Object.keys(SKINS) as (keyof typeof SKINS)[]) {
      expect(SKINS[id].brand).toMatch(/^#[0-9a-fA-F]{6}$/);
      // The dark skin carries its overrides in `dark`, the others in `light`.
      const overrides = SKINS[id].light ?? SKINS[id].dark;
      expect(overrides?.colorNeutralForeground1).toMatch(/^#[0-9a-fA-F]{6}$/);
    }
  });
});

describe("skin application helpers", () => {
  it("applies the skin attribute and reads it back", () => {
    const store = new Map<string, string>();
    const globals = globalThis as unknown as {
      window?: unknown;
      document?: unknown;
    };
    const previousWindow = globals.window;
    const previousDocument = globals.document;
    const element = { dataset: {} as Record<string, string> };
    globals.window = {
      localStorage: {
        getItem: (key: string) => store.get(key) ?? null,
        setItem: (key: string, value: string) => {
          store.set(key, value);
        },
      },
    };
    globals.document = { documentElement: element };
    try {
      applySkin("grok");
      expect(element.dataset.skin).toBe("grok");
      expect(cachedSkin()).toBe("grok");
      applySkin("bat");
      expect(cachedSkin()).toBe("bat");
      store.clear();
      expect(cachedSkin()).toBe(DEFAULT_SKIN);
    } finally {
      globals.window = previousWindow;
      globals.document = previousDocument;
    }
  });

  it("treats the ARGB default brand colour as the default", () => {
    expect(isDefaultThemeColor("#ff009faa")).toBe(true);
    expect(isDefaultThemeColor("#009faa")).toBe(true);
    expect(isDefaultThemeColor("#123456")).toBe(false);
  });

  it("keeps the primary button on the skin accent with readable text", () => {
    for (const id of Object.keys(SKINS) as SkinId[]) {
      const theme = buildTheme(config({ skin: id }));
      expect(theme.colorBrandBackground).toBe(SKINS[id].button.background);
      expect(theme.colorNeutralForegroundOnBrand).toBe(SKINS[id].button.foreground);
      // Tinted surfaces use the dark on-tint colour, never the button colour.
      expect(theme.colorBrandForeground1).toBe(SKINS[id].onTint);
      expect(theme.colorBrandForeground2).toBe(SKINS[id].onTint);
      expect(theme.colorBrandBackgroundHover).not.toBe(theme.colorBrandBackground);
    }
  });

  it("never renders dark while a skin is active", () => {
    expect(usesDarkMode(config({ themeMode: "Dark", skin: "grok" }))).toBe(false);
    expect(usesDarkMode(config({ themeMode: "Dark", skin: "bat" }))).toBe(false);
  });
});

function luminance(hex: string): number {
  const raw = hex.replace("#", "");
  const value = raw.length === 8 ? raw.slice(2) : raw;
  const channels = [0, 2, 4].map((offset) => {
    const channel = Number.parseInt(value.slice(offset, offset + 2), 16) / 255;
    return channel <= 0.03928
      ? channel / 12.92
      : ((channel + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * channels[0] + 0.7152 * channels[1] + 0.0722 * channels[2];
}

function contrast(a: string, b: string): number {
  const la = luminance(a);
  const lb = luminance(b);
  const hi = Math.max(la, lb);
  const lo = Math.min(la, lb);
  return (hi + 0.05) / (lo + 0.05);
}

describe("skin contrast guarantees", () => {
  const skins = Object.keys(SKINS) as SkinId[];

  it("keeps the primary button text readable", () => {
    for (const id of skins) {
      const theme = buildTheme(config({ skin: id }));
      expect(contrast(theme.colorBrandBackground, theme.colorNeutralForegroundOnBrand)).toBeGreaterThanOrEqual(4.5);
    }
  });

  it("keeps tinted and outlined brand badges readable", () => {
    for (const id of skins) {
      const theme = buildTheme(config({ skin: id }));
      // tint: colourBrandBackground2 background with colourBrandForeground2 text
      expect(contrast(theme.colorBrandBackground2, theme.colorBrandForeground2)).toBeGreaterThanOrEqual(4.5);
      // outline: text sits on the surface
      expect(contrast(theme.colorNeutralBackground2, theme.colorBrandForeground1)).toBeGreaterThanOrEqual(4.5);
    }
  });

  it("keeps links readable on the surface", () => {
    for (const id of skins) {
      const theme = buildTheme(config({ skin: id }));
      expect(contrast(theme.colorNeutralBackground2, theme.colorBrandForegroundLink)).toBeGreaterThanOrEqual(4.5);
      expect(contrast(theme.colorNeutralBackground2, theme.colorBrandForegroundLinkHover)).toBeGreaterThanOrEqual(4.5);
    }
  });

  it("keeps switch/checkbox indicators readable", () => {
    for (const id of skins) {
      const theme = buildTheme(config({ skin: id }));
      const surface = theme.colorNeutralBackground2;
      expect(contrast(surface, theme.colorCompoundBrandBackground)).toBeGreaterThanOrEqual(4.5);
      expect(contrast(surface, theme.colorCompoundBrandStroke)).toBeGreaterThanOrEqual(4.5);
      // checked indicator glyph sits on the compound brand background
      expect(contrast(theme.colorCompoundBrandBackground, theme.colorNeutralForegroundInverted)).toBeGreaterThanOrEqual(4.5);
      expect(contrast(surface, theme.colorCompoundBrandForeground1)).toBeGreaterThanOrEqual(4.5);
    }
  });

  it("keeps the selected tab indicator readable", () => {
    for (const id of skins) {
      const theme = buildTheme(config({ skin: id }));
      expect(contrast(theme.colorNeutralBackground2, theme.colorCompoundBrandForeground1)).toBeGreaterThanOrEqual(4.5);
      expect(contrast(theme.colorBrandBackground2, theme.colorBrandForeground2)).toBeGreaterThanOrEqual(4.5);
    }
  });
});
