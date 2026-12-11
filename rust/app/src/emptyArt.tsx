/**
 * Self-made inline SVG illustrations for empty / error states. No external
 * assets, no fonts, no network. Colours come from the theme variables so the
 * illustrations follow the active skin.
 */
export type EmptyArtKind = "disconnected" | "noMatches" | "failed";

export function EmptyArt({ kind, size = 96 }: { kind: EmptyArtKind; size?: number }) {
  const stroke = "var(--s-border-strong)";
  const accent = "var(--s-accent)";
  const soft = "var(--s-accent-soft)";
  const text = "var(--s-text-muted)";

  if (kind === "disconnected") {
    return (
      <svg width={size} height={size} viewBox="0 0 96 96" aria-hidden="true">
        <circle cx="48" cy="48" r="34" fill={soft} opacity="0.55" />
        <rect x="30" y="34" width="36" height="24" rx="4" fill="none" stroke={stroke} strokeWidth="2" />
        <path d="M38 66h20" stroke={stroke} strokeWidth="2" strokeLinecap="round" />
        <path d="M60 28 68 20M68 20l-1 8M68 20l-8 1" stroke={accent} strokeWidth="2" strokeLinecap="round" fill="none" />
        <circle cx="48" cy="46" r="4" fill={text} opacity="0.5" />
      </svg>
    );
  }

  if (kind === "noMatches") {
    return (
      <svg width={size} height={size} viewBox="0 0 96 96" aria-hidden="true">
        <circle cx="48" cy="48" r="34" fill={soft} opacity="0.45" />
        <circle cx="44" cy="44" r="14" fill="none" stroke={stroke} strokeWidth="2" />
        <path d="m54 54 12 12" stroke={accent} strokeWidth="3" strokeLinecap="round" />
        <path d="M38 44h12" stroke={text} strokeWidth="2" strokeLinecap="round" opacity="0.6" />
      </svg>
    );
  }

  return (
    <svg width={size} height={size} viewBox="0 0 96 96" aria-hidden="true">
      <circle cx="48" cy="48" r="34" fill="var(--s-state-danger-bg)" opacity="0.7" />
      <path d="M48 30v24" stroke="var(--s-state-danger-text)" strokeWidth="4" strokeLinecap="round" />
      <circle cx="48" cy="64" r="3" fill="var(--s-state-danger-text)" />
    </svg>
  );
}
