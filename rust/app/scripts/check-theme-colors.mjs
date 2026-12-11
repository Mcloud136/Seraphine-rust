#!/usr/bin/env node
// Verifies that the gwen palette cannot drift between the sources that matter:
// the first-paint table in index.html, the CSS custom properties, the design
// tokens, the Rust window background, and the design documents. No dependencies.

import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "..");
const repo = path.resolve(root, "..", "..");

const html = readFileSync(path.join(root, "index.html"), "utf8");
const css = readFileSync(path.join(root, "src", "styles.css"), "utf8");
const rust = readFileSync(
  path.join(root, "src-tauri", "src", "main.rs"),
  "utf8",
);
const tokens = JSON.parse(
  readFileSync(path.join(repo, "docs", "design", "tokens.json"), "utf8"),
);
const designDoc = readFileSync(path.join(repo, "docs", "design", "design.md"), "utf8");
const themesDoc = readFileSync(path.join(repo, "docs", "design", "themes.md"), "utf8");

const SKINS = ["miku", "gwen", "star", "grok", "bat"];
const problems = [];
const lower = (value) => String(value).toLowerCase();

/* ---------------- 1) first-paint canvas ------------------------------- */

const inline = new Map();
for (const match of html.matchAll(
  /(miku|gwen|star|grok|bat)\s*:\s*"(#[0-9a-fA-F]{6})"/g,
)) {
  inline.set(match[1], lower(match[2]));
}

const cssColors = new Map();
const blocks = css.split(/:root(?:\[data-skin="([a-z]+)"\])?\s*,?/);
for (let index = 1; index < blocks.length; index += 1) {
  const skin = blocks[index] || "miku";
  const body = blocks[index + 1] ?? "";
  const found = body.match(/--s-bg-canvas:\s*(#[0-9a-fA-F]{6})/);
  if (found) cssColors.set(skin, lower(found[1]));
  index += 1;
}

const tokenColors = new Map();
for (const [id, skin] of Object.entries(tokens.skins)) {
  const value = skin.semantic?.["bg-canvas"]?.value;
  if (typeof value === "string" && value.startsWith("#")) {
    tokenColors.set(id, lower(value));
  }
}

/* ---------------- 2) Rust window background --------------------------- */

const rustColors = new Map();
const fnStart = rust.indexOf("fn skin_window_color");
const fnEnd = rust.indexOf("fn apply_skin_window_color");
const fn = fnStart >= 0 && fnEnd > fnStart ? rust.slice(fnStart, fnEnd) : "";
for (const match of fn.matchAll(
  /(?:"(\w+)"|_)\s*=>\s*\(\s*0x([0-9a-fA-F]{2})\s*,\s*0x([0-9a-fA-F]{2})\s*,\s*0x([0-9a-fA-F]{2})\s*\)/g,
)) {
  rustColors.set(match[1] ?? "miku", lower(`#${match[2]}${match[3]}${match[4]}`));
}

/* ---------------- 3) token coverage against the stylesheet ------------- */

function skinBlock(skin) {
  const start = css.indexOf(`:root[data-skin="${skin}"]`);
  if (start < 0) return "";
  const open = css.indexOf("{", start);
  return css.slice(open + 1, css.indexOf("}", open));
}

function cssValue(block, name) {
  const match = block.match(new RegExp(`${name}:\\s*([^;]+);`));
  return match ? match[1].trim() : null;
}


/* ---------------- 4) retired gwen colours ----------------------------- */

const RETIRED = [
  "#b25e7a",
  "#8e3f5b",
  "#6b4a3a",
  "#fff6ec",
  "#3b2a22",
  "#5a4336",
  "#6b5346",
  "#8a7362",
  "#eedcc8",
  "#dfc6aa",
  "#f3e5d6",
  "#c9975b",
  "#f7e3e8",
  "#e7a9bc",
];

function scanRetired(name, text) {
  const found = RETIRED.filter((hex) => text.toLowerCase().includes(hex));
  if (found.length) {
    problems.push(`${name}: retired gwen colours still present: ${found.join(", ")}`);
  }
}

/* ---------------- checks ---------------------------------------------- */

for (const id of SKINS) {
  const a = inline.get(id);
  const b = cssColors.get(id);
  const c = tokenColors.get(id);
  const d = rustColors.get(id);
  if (!a || !b || !c || !d) {
    problems.push(
      `${id}: missing colour (html=${a ?? "-"} css=${b ?? "-"} tokens=${c ?? "-"} rust=${d ?? "-"})`,
    );
    continue;
  }
  if (a !== b || b !== c || c !== d) {
    problems.push(`${id}: mismatch html=${a} css=${b} tokens=${c} rust=${d}`);
  }
}

/* ---------------- 3b) every semantic token, every skin ------------------ */

// Shadow values only live in tokens.json; the stylesheet keeps one card shadow
// per skin. Everything else must match its `--s-*` variable exactly.
const TOKEN_ONLY = new Set(["shadow-window", "shadow-card", "shadow-dialog"]);
const normalize = (value) =>
  lower(String(value))
    .replace(/\s+/g, "")
    .replace(/([,(.])0\.(\d)/g, "$1.$2");

// Variables a skin block may carry that the theme table deliberately does not:
// sidebar deep customisation (docs/design/sidebar-deep-custom.md) and the
// shared interaction tokens declared once on :root. Everything else must exist
// in tokens.json — the reverse check below fails on any unregistered `--s-*`.
const CSS_ONLY_ALLOWED = new Set([
  "--s-chibi-hair",
  "--s-chibi-hair-2",
  "--s-chibi-skin",
  "--s-chibi-outfit",
  "--s-chibi-outfit-alt",
  "--s-chibi-outfit-2",
  "--s-chibi-accent",
  "--s-chibi-ink",
  "--s-chibi-shadow",
  "--s-chibi-eye",
  "--s-sidebar-bg",
  "--s-sidebar-texture",
  "--s-sidebar-texture-size",
  "--s-sidebar-silhouette",
  "--s-sidebar-silhouette-opacity",
  "--s-sidebar-motif",
  "--s-sidebar-motif-opacity",
  "--s-sidebar-footer",
  "--s-sidebar-scrim",
  "--s-sidebar-glow",
  "--s-home-scrim",
  "--s-ease-out",
  "--s-ease-spring",
  "--s-control-hover",
  "--s-control-active",
  "--s-dialog-scrim",
]);

for (const id of SKINS) {
  const block = skinBlock(id);
  const semantic = tokens.skins[id]?.semantic ?? {};
  const expected = Object.keys(semantic).filter((key) => !TOKEN_ONLY.has(key));
  const verified = [];
  for (const tokenKey of expected) {
    const tokenValue = semantic[tokenKey]?.value;
    const styleValue = cssValue(block, `--s-${tokenKey}`);
    if (!tokenValue || !styleValue) {
      problems.push(`${id} ${tokenKey}: missing (tokens=${tokenValue ?? "-"} css=${styleValue ?? "-"})`);
      continue;
    }
    if (normalize(tokenValue) !== normalize(styleValue)) {
      problems.push(`${id} ${tokenKey}: tokens=${tokenValue} css=${styleValue}`);
      continue;
    }
    verified.push(tokenKey);
  }
  // The verified set must equal the token set exactly: one extra or one
  // missing key fails the guard.
  const verifiedSet = new Set(verified);
  const absent = expected.filter((key) => !verifiedSet.has(key));
  const unexpected = verified.filter((key) => !expected.includes(key));
  if (verified.length !== expected.length || absent.length || unexpected.length) {
    problems.push(
      `${id}: verified ${verified.length}/${expected.length} semantic tokens (absent=${absent.join(",") || "-"} unexpected=${unexpected.join(",") || "-"})`,
    );
  }
  for (const key of ["nav-item-active-text", "nav-item-active-bg"]) {
    const tokenValue = tokens.skins[id]?.component?.[key];
    const cssName = key === "nav-item-active-text" ? "--c-nav-item-active-text" : "--c-nav-item-active-bg";
    const styleValue = cssValue(block, cssName);
    if (!tokenValue || !styleValue || normalize(tokenValue) !== normalize(styleValue)) {
      problems.push(`${id} ${key}: tokens=${tokenValue ?? "-"} css=${styleValue ?? "-"}`);
    }
  }
  // Reverse check: no `--s-*` in the stylesheet may be absent from tokens.json
  // (whitelist above), so a one-sided variable fails in both directions.
  const tokenVars = new Set(Object.keys(semantic).map((key) => `--s-${key}`));
  const cssVars = new Set(
    [...block.matchAll(/(--s-[a-z0-9-]+)\s*:/g)].map((match) => match[1]),
  );
  const unregistered = [...cssVars].filter(
    (name) => !tokenVars.has(name) && !CSS_ONLY_ALLOWED.has(name),
  );
  if (unregistered.length) {
    problems.push(`${id}: unregistered --s-* variables in styles.css: ${unregistered.join(", ")}`);
  }
}

// Every skin carries exactly the same semantic token names as the base skin.
const baseKeys = Object.keys(tokens.skins.miku.semantic ?? {});
for (const id of SKINS) {
  const keys = Object.keys(tokens.skins[id]?.semantic ?? {});
  const missing = baseKeys.filter((key) => !keys.includes(key));
  const extra = keys.filter((key) => !baseKeys.includes(key));
  if (missing.length || extra.length) {
    problems.push(
      `${id}: semantic tokens differ (missing=${missing.join(",") || "-"} extra=${extra.join(",") || "-"})`,
    );
  }
}

// The whole gwen token tree must not carry a retired coffee colour.
const gwenTree = JSON.stringify(tokens.skins.gwen).toLowerCase();
const stale = RETIRED.filter((hex) => gwenTree.includes(hex));
if (stale.length) {
  problems.push(`tokens.json gwen: retired colours still present: ${stale.join(", ")}`);
}

scanRetired("docs/design/design.md", designDoc);
scanRetired("docs/design/themes.md", themesDoc);

if (problems.length > 0) {
  console.error("theme colour sources disagree:");
  for (const problem of problems) console.error(`  - ${problem}`);
  process.exitCode = 1;
} else {
  console.log(
    "theme canvas colours are consistent across index.html, styles.css, tokens.json and main.rs",
  );
  console.log("all semantic tokens match the stylesheet per skin (both directions); no retired colour in the docs");
}
