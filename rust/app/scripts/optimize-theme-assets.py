"""Rebuild the installer theme artwork as size-appropriate WebP.

The UI shows the follower/idle art at 52-64 px and the resting badges at 30-32 px,
so the shipped PNGs (up to 1024x1024) carry far more pixels than the screen can
use. This script re-encodes each slot at 2x-4x its display size and rewrites the
curated manifest, which cuts the bundle from ~32 MiB to a few hundred KiB and
removes the base64/IPC cost of shipping 1.4 MB files.

Usage: python rust/app/scripts/optimize-theme-assets.py
Needs Pillow. Originals stay in %LOCALAPPDATA%\\Seraphine\\app\\theme-assets.
"""
import hashlib
import json
import os
import shutil
from datetime import datetime, timezone

from PIL import Image

CACHE = os.path.join(os.environ["LOCALAPPDATA"], "Seraphine", "app", "theme-assets")
OUT = os.path.join(os.path.dirname(__file__), "..", "src-tauri", "resources", "theme-assets")

SKINS = ("grok", "bat")
# Slot name prefix -> (rendered size in CSS px, 2x-3x target, WebP quality).
SLOTS = {
    "follower-": (192, 90),
    "rest-": (128, 88),
}
BACKGROUND_SIZE = 1024
BACKGROUND_QUALITY = 80


def target(name: str) -> tuple[int, int]:
    if name.startswith("rest-"):
        return SLOTS["rest-"]
    return SLOTS["follower-"]


def encode(src: str, size: int, quality: int) -> tuple[bytes, int, int]:
    with Image.open(src) as image:
        image = image.convert("RGBA")
        image = image.resize((size, size), Image.LANCZOS)
        import io

        buffer = io.BytesIO()
        image.save(buffer, "WEBP", quality=quality, method=6)
        blob = buffer.getvalue()
        return blob, size, size


def rewrite_manifest(skin: str, files: dict[str, dict]) -> dict:
    source = os.path.join(CACHE, "skins", skin, "manifest.json")
    with open(source, encoding="utf-8") as handle:
        manifest = json.load(handle)

    for key in ("nav", "follower"):
        if key in manifest:
            for slot, value in manifest[key].items():
                if isinstance(value, str):
                    manifest[key][slot] = files.get(value, {}).get("file", value)
                elif isinstance(value, dict):
                    for field, name in list(value.items()):
                        if isinstance(name, str):
                            value[field] = files.get(name, {}).get("file", name)
    if "follower" in manifest and isinstance(manifest["follower"].get("poses"), dict):
        manifest["follower"]["poses"] = {
            key: files.get(name, {}).get("file", name)
            for key, name in manifest["follower"]["poses"].items()
        }

    updated = []
    for item in manifest.get("items", []):
        name = item.get("file")
        if name in files:
            meta = files[name]
            item.update(
                {
                    "file": meta["file"],
                    "width": meta["width"],
                    "height": meta["height"],
                    "bytes": meta["bytes"],
                    "md5": meta["md5"],
                    "pngMode": "WEBP",
                    "hasAlpha": True,
                    "sourceFile": name,
                    "note": (item.get("note", "") + "（WebP 重编码）").strip(),
                }
            )
        updated.append(item)
    manifest["items"] = updated
    manifest["generatedAt"] = datetime.now(timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")
    manifest["styleNote"] = (manifest.get("styleNote", "") + " 安装包内的槽位为按显示尺寸重编码的 WebP。").strip()
    return manifest


def main() -> None:
    if os.path.isdir(OUT):
        shutil.rmtree(OUT)
    os.makedirs(os.path.join(OUT, "skins"))
    open(os.path.join(OUT, ".gitkeep"), "w").close()

    before = 0
    after = 0
    report = []
    for skin in SKINS:
        source_dir = os.path.join(CACHE, "skins", skin)
        dest_dir = os.path.join(OUT, "skins", skin)
        os.makedirs(dest_dir)
        files: dict[str, dict] = {}
        for name in sorted(os.listdir(source_dir)):
            if not name.endswith(".png"):
                continue
            size, quality = target(name)
            blob, width, height = encode(os.path.join(source_dir, name), size, quality)
            webp = name[:-4] + ".webp"
            with open(os.path.join(dest_dir, webp), "wb") as handle:
                handle.write(blob)
            files[name] = {
                "file": webp,
                "width": width,
                "height": height,
                "bytes": len(blob),
                "md5": hashlib.md5(blob).hexdigest(),
            }
            before += os.path.getsize(os.path.join(source_dir, name))
            after += len(blob)

        # Window background: a blurred fill, so one 1024px frame is plenty.
        bg_source = (
            os.path.join(source_dir, "window-bg.jpg")
            if os.path.exists(os.path.join(source_dir, "window-bg.jpg"))
            else os.path.join(source_dir, "follower-idle.png")
        )
        with Image.open(bg_source) as image:
            image = image.convert("RGB")
            image = image.resize((BACKGROUND_SIZE, BACKGROUND_SIZE), Image.LANCZOS)
            import io

            buffer = io.BytesIO()
            image.save(buffer, "WEBP", quality=BACKGROUND_QUALITY, method=6)
        with open(os.path.join(dest_dir, "window-bg.webp"), "wb") as handle:
            handle.write(buffer.getvalue())
        before += os.path.getsize(bg_source)
        after += buffer.tell()

        manifest = rewrite_manifest(skin, files)
        manifest["windowBg"] = "window-bg.webp"
        with open(os.path.join(dest_dir, "manifest.json"), "w", encoding="utf-8") as handle:
            json.dump(manifest, handle, ensure_ascii=False, indent=1)
        report.append((skin, len(files), buffer.tell()))

    print(f"before {before / 1048576:.2f} MiB -> after {after / 1048576:.2f} MiB")
    for skin, count, bg in report:
        print(f"  {skin}: {count} slots, background {bg / 1024:.1f} KiB")


if __name__ == "__main__":
    main()
