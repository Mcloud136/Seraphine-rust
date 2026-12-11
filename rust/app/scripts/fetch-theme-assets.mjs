#!/usr/bin/env node
// Downloads the theme artwork listed in theme-assets.sources.json into the
// local cache directory used by the app (never into the repository).
//
// Usage: node rust/app/scripts/fetch-theme-assets.mjs [--force] [--dir <path>]
// Cache: %LOCALAPPDATA%/Seraphine/app/theme-assets (override with --dir).
// The app reads exactly this directory through the `theme_asset` command.

import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const sources = JSON.parse(
  readFileSync(path.join(here, "theme-assets.sources.json"), "utf8"),
);
const force = process.argv.includes("--force");

function cacheDir() {
  const index = process.argv.indexOf("--dir");
  if (index >= 0 && process.argv[index + 1]) return process.argv[index + 1];
  const local =
    process.env.LOCALAPPDATA || path.join(homedir(), "AppData", "Local");
  return path.join(local, "Seraphine", "app", "theme-assets");
}

function md5(buffer) {
  return createHash("md5").update(buffer).digest("hex");
}

function dimensions(buffer) {
  // PNG: IHDR at offset 16.
  if (buffer.length > 24 && buffer.readUInt32BE(0) === 0x89504e47) {
    return { width: buffer.readUInt32BE(16), height: buffer.readUInt32BE(20) };
  }
  // JPEG: scan for SOF markers.
  if (buffer.length > 4 && buffer[0] === 0xff && buffer[1] === 0xd8) {
    let offset = 2;
    while (offset + 9 < buffer.length) {
      if (buffer[offset] !== 0xff) {
        offset += 1;
        continue;
      }
      const marker = buffer[offset + 1];
      const length = buffer.readUInt16BE(offset + 2);
      if (marker >= 0xc0 && marker <= 0xcf && marker !== 0xc4 && marker !== 0xc8) {
        return {
          height: buffer.readUInt16BE(offset + 5),
          width: buffer.readUInt16BE(offset + 7),
        };
      }
      offset += 2 + length;
    }
  }
  return { width: 0, height: 0 };
}

async function fetchBuffer(url, attempts = 3) {
  let lastError;
  for (let attempt = 1; attempt <= attempts; attempt += 1) {
    try {
      const response = await fetch(url, {
        headers: { "user-agent": "seraphine-theme-assets/1.0" },
        signal: AbortSignal.timeout(30_000),
      });
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      return Buffer.from(await response.arrayBuffer());
    } catch (error) {
      lastError = error;
      await new Promise((resolve) => setTimeout(resolve, 500 * attempt));
    }
  }
  throw lastError;
}

async function resolveSafebooru(query) {
  // Only safe-rated posts are acceptable; scan a few pages of the base tag and
  // keep posts that are rating=s, transparent and PNG.
  const base = query.replace(/\+transparent_background/g, "");
  for (let page = 0; page < 6; page += 1) {
    const api = `https://safebooru.org/index.php?page=dapi&s=post&q=index&tags=${encodeURIComponent(
      base,
    )}&limit=100&pid=${page}`;
    const xml = (await fetchBuffer(api)).toString("utf8");
    const posts = [...xml.matchAll(/<post\s+([^>]*?)\/>/g)].map((match) => {
      const attributes = {};
      for (const attribute of match[1].matchAll(/(\w+)="([^"]*)"/g)) {
        attributes[attribute[1]] = attribute[2];
      }
      return attributes;
    });
    if (posts.length === 0) break;
    const usable = posts.filter(
      (post) =>
        post.rating === "s" &&
        String(post.tags || "").split(/\s+/).includes("transparent_background") &&
        String(post.file_url || "").endsWith(".png") &&
        Number(post.width || 0) >= 800 &&
        Number(post.height || 0) >= 800,
    );
    if (usable.length > 0) return usable[0];
  }
  throw new Error("no rating=s transparent PNG found");
}

async function main() {
  let failures = 0;
  const directory = cacheDir();
  mkdirSync(directory, { recursive: true });
  const manifestPath = path.join(directory, "manifest.json");
  const manifest = existsSync(manifestPath)
    ? JSON.parse(readFileSync(manifestPath, "utf8"))
    : { generatedBy: "fetch-theme-assets.mjs", assets: {} };

  for (const asset of sources.assets) {
    const target = path.join(directory, asset.file);
    const known = manifest.assets[asset.id];
    if (!force && known && existsSync(target)) {
      try {
        if (md5(readFileSync(target)) === known.md5) {
          console.log(`skip ${asset.id} (cached)`);
          continue;
        }
      } catch {
        // fall through and re-download
      }
    }
    try {
      let url = asset.url;
      let author = asset.author;
      let rating = asset.rating;
      let postId = null;
      if (url.startsWith("safebooru:")) {
        const post = await resolveSafebooru(url.slice("safebooru:".length));
        url = post.file_url;
        author = post.owner || author;
        rating = post.rating;
        postId = post.id ?? null;
      }
      const buffer = await fetchBuffer(url);
      if (buffer.length > sources.maxBytes) {
        console.warn(`skip ${asset.id}: ${buffer.length} bytes exceeds the budget`);
        continue;
      }
      writeFileSync(target, buffer);
      const size = dimensions(buffer);
      manifest.assets[asset.id] = {
        file: asset.file,
        url,
        source: asset.source,
        author,
        rating,
        postId,
        license: asset.license,
        note: asset.note,
        bytes: buffer.length,
        md5: md5(buffer),
        width: size.width,
        height: size.height,
        fetchedAt: new Date().toISOString(),
      };
      if (buffer.length > 8 * 1024 * 1024) {
        console.warn(
          `${asset.id}: ${buffer.length} bytes (>8MB) — consider a smaller source; no image processing is performed here`,
        );
      }
      console.log(`ok   ${asset.id} -> ${target} (${buffer.length} bytes)`);
    } catch (error) {
      console.error(`fail ${asset.id}: ${error.message ?? error}`);
    }
  }

  writeFileSync(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`);
  console.log(`manifest: ${manifestPath}`);
}

await main();
