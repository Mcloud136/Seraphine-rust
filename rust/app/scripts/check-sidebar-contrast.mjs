// Guards the sidebar's selected-row contrast, the home card's ambience scrim
// and the rule that paints the selected row. The colours live in CSS custom
// properties, so the stylesheet is parsed here instead of imported.
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const css = readFileSync(path.join(here, "..", "src", "styles.css"), "utf8");

const SKINS = ["miku", "gwen", "star", "grok", "bat"];
const MINIMUM = { miku: 4.5, gwen: 4.5, star: 6, grok: 4.5, bat: 4.5 };
const HOME_MINIMUM = 4.5;

function block(skin) {
  const start = css.indexOf(`:root[data-skin="${skin}"]`);
  if (start < 0) throw new Error(`missing :root[data-skin="${skin}"] block`);
  const open = css.indexOf("{", start);
  return css.slice(open + 1, css.indexOf("}", open));
}

/** The last declaration wins, like the cascade does. */
function variable(skin, name) {
  const matches = [...block(skin).matchAll(new RegExp(`${name}:\\s*([^;]+);`, "g"))];
  if (!matches.length) throw new Error(`missing ${name} in ${skin}`);
  return matches[matches.length - 1][1].trim();
}

/** Body of a plain class rule, so the check follows the stylesheet. */
function ruleBody(selector) {
  const start = css.indexOf(`${selector} {`);
  if (start < 0) throw new Error(`missing ${selector} rule`);
  const open = css.indexOf("{", start);
  return css.slice(open + 1, css.indexOf("}", open));
}

function declaration(selector, property) {
  const match = ruleBody(selector).match(
    new RegExp(`(?:^|;)\\s*${property}:\\s*([^;]+);`),
  );
  if (!match) throw new Error(`missing ${property} in ${selector}`);
  return match[1].trim();
}

function parseColor(value) {
  const hex = value.trim().match(/^#([0-9a-f]{6})$/i);
  if (hex) {
    const raw = hex[1];
    return {
      rgb: [
        Number.parseInt(raw.slice(0, 2), 16),
        Number.parseInt(raw.slice(2, 4), 16),
        Number.parseInt(raw.slice(4, 6), 16),
      ],
      alpha: 1,
    };
  }
  const rgba = value
    .trim()
    .match(/^rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)\s*(?:,\s*([\d.]+)\s*)?\)$/i);
  if (rgba) {
    return {
      rgb: [Number(rgba[1]), Number(rgba[2]), Number(rgba[3])],
      alpha: rgba[4] === undefined ? 1 : Number(rgba[4]),
    };
  }
  return null;
}

/** Every colour stop of a gradient or a plain colour value. */
function stops(value) {
  const found = [...value.matchAll(/#[0-9a-f]{6}\b|rgba?\([^)]*\)/gi)]
    .map((match) => parseColor(match[0]))
    .filter(Boolean);
  if (!found.length) throw new Error(`no colour in "${value}"`);
  return found;
}

function over(fg, bg) {
  return [0, 1, 2].map((i) =>
    Math.round(fg.rgb[i] * fg.alpha + bg[i] * (1 - fg.alpha)),
  );
}

function channel(value) {
  const c = value / 255;
  return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
}

function luminance([r, g, b]) {
  return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b);
}

function contrast(a, b) {
  const light = Math.max(luminance(a), luminance(b));
  const dark = Math.min(luminance(a), luminance(b));
  return (light + 0.05) / (dark + 0.05);
}

/** Worst case for dark text: the lightest surface the row can sit on. */
function lightestSurface(skin) {
  const candidates = [
    ...stops(variable(skin, "--s-sidebar-bg")).map((stop) => stop.rgb),
    parseColor(variable(skin, "--s-bg-canvas")).rgb,
  ];
  return candidates.reduce((best, current) =>
    luminance(current) > luminance(best) ? current : best,
  );
}

function activeRowContrast(skin) {
  const text = parseColor(variable(skin, "--c-nav-item-active-text")).rgb;
  const surface = lightestSurface(skin);
  const backgrounds = stops(variable(skin, "--c-nav-item-active-bg")).map((stop) =>
    over(stop, surface),
  );
  const worst = backgrounds.reduce((best, current) =>
    luminance(current) > luminance(best) ? current : best,
  );
  return contrast(text, worst);
}

/**
 * Home card: the blurred artwork sits under the text at a low opacity and is
 * covered by the scrim. The worst case is a pure black artwork pixel, so the
 * composite is computed here instead of trusting a screenshot.
 */
function homeCardContrast(skin) {
  const surface = parseColor(variable(skin, "--s-bg-surface")).rgb;
  const artOpacity = Number(declaration(".homeAmbientArt", "opacity"));
  if (!Number.isFinite(artOpacity) || artOpacity <= 0 || artOpacity >= 1) {
    throw new Error("unreadable .homeAmbientArt opacity");
  }
  const afterArt = over({ rgb: [0, 0, 0], alpha: artOpacity }, surface);
  const backgrounds = stops(variable(skin, "--s-home-scrim")).map((stop) =>
    over(stop, afterArt),
  );
  const darkest = backgrounds.reduce((best, current) =>
    luminance(current) < luminance(best) ? current : best,
  );
  const texts = [
    parseColor(variable(skin, "--s-text-primary")).rgb,
    parseColor(variable(skin, "--s-text-secondary")).rgb,
  ];
  return Math.min(...texts.map((text) => contrast(text, darkest)));
}

/**
 * The selected row must be painted from the skin token. Fluent sets the label
 * colour on an inner span through a descendant rule, so a colour on the button
 * alone is never inherited; this guards the rule that fixes it.
 */
function selectedRowRule() {
  const rule = /\.sidebarShell\s+\[role=["']?tab["']?\]\[aria-selected=["']?true["']?\][^{}]*\{[^}]*color:\s*var\(--c-nav-item-active-text/;
  return rule.test(css);
}

let failed = false;
for (const skin of SKINS) {
  const ratio = activeRowContrast(skin);
  const minimum = MINIMUM[skin];
  const ok = ratio >= minimum;
  if (!ok) failed = true;
  console.log(
    `${ok ? "ok  " : "FAIL"} ${skin.padEnd(5)} selected row contrast ${ratio.toFixed(2)}:1 (min ${minimum}:1)`,
  );

  const home = homeCardContrast(skin);
  const homeOk = home >= HOME_MINIMUM;
  if (!homeOk) failed = true;
  console.log(
    `${homeOk ? "ok  " : "FAIL"} ${skin.padEnd(5)} home card contrast   ${home.toFixed(2)}:1 (min ${HOME_MINIMUM}:1)`,
  );
}

/**
 * The rail geometry the follower guard (`followerLayout.test.ts`) assumes must
 * be the geometry the stylesheet really paints; otherwise the guard would pass
 * while the character drifts again.
 */
function railGeometry() {
  const selected = css.match(/--s-nav-active-height:\s*(\d+)px/);
  const bleed = css.match(/--s-nav-active-expand:\s*(\d+)px/);
  const resting = css.match(
    /\.sidebarShell \[role="tab"\] \{[\s\S]*?min-height:\s*(\d+)px/,
  );
  const problems = [];
  if (!selected || !bleed || !resting) {
    problems.push("rail geometry variables are missing from styles.css");
    return problems;
  }
  const height = Number(selected[1]);
  const expand = Number(bleed[1]);
  const row = Number(resting[1]);
  // The guard models 179px rows and a 199px selected box.
  if (row !== 40) problems.push(`resting row height is ${row}px, expected 40px`);
  if (height !== 80) problems.push(`selected row height is ${height}px, expected 80px`);
  if (179 + expand * 2 !== 199) {
    problems.push(`selected width would be ${179 + expand * 2}px, expected 199px`);
  }
  return problems;
}


/**
 * A: hover paints no shadow at all (10px radius + faint tint only), and the
 * selected row keeps exactly one small soft shadow.
 */
function hoverShadowRule() {
  const problems = [];
  const match = css.match(
    /\.sidebarShell \[role="tab"\]:not\(\[aria-selected="true"\]\):hover\s*\{([^}]*)\}/,
  );
  if (!match) return ["hover rule is missing"];
  const body = match[1];
  if (!/box-shadow:\s*none/.test(body)) problems.push("hover rule lacks box-shadow: none");
  if (!/border-radius:\s*10px/.test(body)) problems.push("hover rule is not 10px");
  if (!/background:\s*var\(--s-nav-hover\)/.test(body)) {
    problems.push("hover rule lacks the faint --s-nav-hover tint");
  }
  if (/0 0 22px/.test(css)) problems.push("the wide second glow is still present");
  if (!/box-shadow:\s*0 6px 16px -10px/.test(css)) {
    problems.push("selected row is missing the single 0 6px 16px -10px shadow");
  }
  return problems;
}

/** B: settings grid is auto-fill 320px and drops to one column below 960. */
function settingsGridRule() {
  const problems = [];
  if (!/main \[data-settings-grid\][\s\S]*?repeat\(auto-fill, minmax\(320px, 1fr\)\)/.test(css)) {
    problems.push("settings grid is not repeat(auto-fill, minmax(320px, 1fr))");
  }
  if (!/@media \(max-width: 959px\)[\s\S]*?data-settings-grid[\s\S]*?minmax\(0, 1fr\)/.test(css)) {
    problems.push("settings grid has no single-column rule below 960px");
  }
  return problems;
}

const geometryProblems = railGeometry();
for (const problem of geometryProblems) console.log(`FAIL ${problem}`);
if (geometryProblems.length) failed = true;

const interactionProblems = [...hoverShadowRule(), ...settingsGridRule()];
for (const problem of interactionProblems) console.log(`FAIL ${problem}`);
if (interactionProblems.length) failed = true;
console.log(
  `${interactionProblems.length ? "FAIL" : "ok  "} hover shadow / settings grid rules`,
);

const ruleOk = selectedRowRule();
if (!ruleOk) failed = true;
console.log(
  `${ruleOk ? "ok  " : "FAIL"} selected row colour rule points at --c-nav-item-active-text`,
);

if (failed) {
  console.error("sidebar / home contrast guard failed");
  process.exit(1);
}
console.log("sidebar selected row and home card contrast are within the required ratios");
