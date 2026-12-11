import { useEffect, useState } from "react";
import { loadThemeArt, type ThemeArtKind } from "./themeArtLoader";
import type { SkinId } from "./theme";

/**
 * Themed artwork with an abstract inline placeholder fallback. The artwork is
 * read from the local cache only; a missing file or a disabled toggle shows the
 * placeholder and never raises an error.
 *
 * `url` lets a caller hand over an already resolved picture (the curated
 * sidebar slot, for instance). `managed` goes one step further: the caller
 * owns the whole resolution chain, so this component never reads a file — not
 * even while the picture is still being resolved.
 */
export function ThemeArt({
  skin,
  kind,
  enabled,
  placeholder,
  width,
  height,
  radius = 12,
  label,
  url,
  managed = false,
}: {
  skin: SkinId;
  kind: ThemeArtKind;
  enabled: boolean;
  placeholder: React.ReactNode;
  width: number | string;
  height: number | string;
  radius?: number;
  label?: string;
  url?: string;
  managed?: boolean;
}) {
  const [loaded, setLoaded] = useState<string | undefined>(undefined);

  useEffect(() => {
    if (!enabled || managed || url) {
      setLoaded(undefined);
      return;
    }
    let disposed = false;
    void loadThemeArt(skin, kind).then((value) => {
      if (!disposed) setLoaded(value);
    });
    return () => {
      disposed = true;
    };
  }, [skin, kind, enabled, url, managed]);

  const source = url ?? loaded;
  const style = {
    width,
    height,
    borderRadius: radius,
    overflow: "hidden" as const,
    flexShrink: 0,
    background: "var(--s-bg-placeholder)",
  };

  return (
    <div
      style={style}
      role="img"
      aria-label={
        source
          ? (label ?? "主题立绘")
          : label
            ? `${label}（占位）`
            : "占位图"
      }
    >
      {source ? (
        <img
          src={source}
          alt={label ?? ""}
          decoding="async"
          style={{ width: "100%", height: "100%", objectFit: "cover" }}
        />
      ) : (
        <span aria-hidden="true" style={{ display: "contents" }}>
          {placeholder}
        </span>
      )}
    </div>
  );
}
