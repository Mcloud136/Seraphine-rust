/**
 * Pure validation for the settings page.
 *
 * A rejected value is never written; the page shows the returned Chinese
 * message instead. Kept free of React so it can be unit tested.
 */

/** `width, height` with a floor of 640 × 480. */
export function parseWindowSize(
  value: string,
): { width: number; height: number } | null {
  const [width, height] = value.split(",").map((part) => Number(part.trim()));
  if (!Number.isFinite(width) || !Number.isFinite(height)) return null;
  if (width < 640 || height < 480) return null;
  return { width: Math.round(width), height: Math.round(height) };
}

/** A proxy address must be `host:port`; an empty value disables it. */
export function validateProxyAddress(value: string): string | null {
  const text = value.trim();
  if (text === "") return null;
  const match = /^(.+):(\d{1,5})$/.exec(text);
  if (!match) return "代理地址需为“主机:端口”格式，例如 127.0.0.1:7890。";
  const port = Number(match[2]);
  if (port < 1 || port > 65535) return "代理端口需在 1–65535 之间。";
  return null;
}

/** Every entry must look like an absolute path; the backend uses it as a root. */
export function validateInstallPaths(value: string[]): string | null {
  for (const line of value) {
    if (!/^([A-Za-z]:[\\/]|\\\\|\/)/.test(line)) {
      return `安装目录需为绝对路径：${line}`;
    }
  }
  return null;
}

/** Returns a Chinese message when the value must not be written. */
export function validateField(
  group: string,
  key: string,
  value: unknown,
): string | null {
  if (group === "personalization" && key === "windowSize") {
    return parseWindowSize(String(value))
      ? null
      : "窗口尺寸格式不正确，请填写“宽, 高”，且不小于 640 × 480。";
  }
  if (group === "theme" && key === "themeColor") {
    return /^#([0-9a-fA-F]{6}|[0-9a-fA-F]{8})$/.test(String(value).trim())
      ? null
      : "主题色需为 #RRGGBB 或 #AARRGGBB 格式。";
  }
  if (
    group === "general" &&
    (key === "githubProxyAddr" || key === "opggProxyAddr")
  ) {
    return validateProxyAddress(String(value));
  }
  if (group === "general" && key === "lolPath") {
    return validateInstallPaths(value as string[]);
  }
  if (group === "functions" && key === "aramDataFeedUrl") {
    const text = String(value).trim();
    return text === "" || /^https?:\/\//i.test(text)
      ? null
      : "ARAM 数据源地址需以 http:// 或 https:// 开头。";
  }
  return null;
}
