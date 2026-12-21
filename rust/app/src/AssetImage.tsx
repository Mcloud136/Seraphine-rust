import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { createAssetCache } from "./assetCache";

const assetCache = createAssetCache({
  fetchAsset: (path) => invoke<string>("asset", { path }),
});

/// Drops the negative cache and in-flight table so icons retried after a
/// catalog refresh actually hit the backend again.
export function resetAssetFailures() {
  assetCache.reset();
}

export function AssetImage({
  path,
  size = 40,
  width,
  height,
  radius = 6,
  title,
  fallbackLabel,
  onError,
}: {
  path?: string;
  size?: number;
  width?: number | string;
  height?: number | string;
  radius?: number;
  title?: string;
  /** Rendered as a single initial when the image is missing (picker grid). */
  fallbackLabel?: string;
  /** Called when the backend load fails (after retries), so a caller with
   * several candidate paths can advance to the next one. */
  onError?: () => void;
}) {
  const [url, setUrl] = useState<string | undefined>(() =>
    path ? assetCache.getCached(path) : undefined,
  );

  useEffect(() => {
    const cached = path ? assetCache.getCached(path) : undefined;
    // Clear the previous image immediately when the path changes so a failed
    // load cannot pair an old picture with a new title.
    setUrl(cached);
    if (!path || cached) {
      return;
    }
    let disposed = false;
    void assetCache.load(path).then(
      (value) => {
        if (!disposed) setUrl(value);
      },
      () => {
        if (!disposed) onError?.();
      },
    );
    return () => {
      disposed = true;
    };
  }, [path]);

  const style = {
    width: width ?? size,
    height: height ?? size,
    borderRadius: radius,
    flexShrink: 0,
  };
  return url ? (
    <img
      src={url}
      alt={title ?? ""}
      title={title}
      style={{ ...style, objectFit: "cover" }}
    />
  ) : (
    <div
      style={{
        ...style,
        background: "var(--s-bg-placeholder)",
        display: "grid",
        placeItems: "center",
        color: "var(--s-text-secondary)",
        // Documented role `tileLabel`: body 14 for the 32px+ picker tiles,
        // caption 12 for anything smaller.
        fontSize: size >= 32 ? 14 : 12,
        fontWeight: 600,
        lineHeight: 1,
        overflow: "hidden",
        userSelect: "none",
      }}
      title={title}
      aria-hidden={fallbackLabel ? undefined : true}
    >
      {fallbackLabel?.trim().slice(0, 1)}
    </div>
  );
}
