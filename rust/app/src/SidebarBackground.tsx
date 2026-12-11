import { useEffect, useState } from "react";
import { ChibiFigure } from "./chibiFigure";
import type { SkinId } from "./theme";

/**
 * Sidebar backdrop.
 *
 * Layers, bottom to top:
 *
 * 1. skin gradient (always);
 * 2. skin-level backdrop image, when the `_backgrounds` / `sidebar.bg` slot is filled;
 * 3. the selected navigation item's backdrop — its dedicated `nav.<id>.bg` slot
 *    when present, otherwise its own character art, blurred and enlarged;
 * 4. a readability scrim so the navigation labels stay above 4.5:1;
 * 5. the selected item's character as a dark silhouette at the bottom —
 *    off by default, because the blurred backdrop plus a dark silhouette reads
 *    muddy; pass `showSilhouette` to switch it back on.
 *
 * Layers 3 and 5 cross-fade when the selection changes; only `opacity` moves,
 * so nothing reflows.
 */

interface Motif {
  x: number;
  y: number;
  scale: number;
  rotate?: number;
}

const MIKU_NOTES: Motif[] = [
  { x: 22, y: 96, scale: 1.15, rotate: -12 },
  { x: 178, y: 168, scale: 1, rotate: 10 },
  { x: 20, y: 318, scale: 0.9, rotate: 8 },
  { x: 176, y: 408, scale: 1.2, rotate: -8 },
  { x: 34, y: 506, scale: 1.3, rotate: -14 },
  { x: 168, y: 566, scale: 1.1, rotate: 12 },
  { x: 96, y: 640, scale: 1.4, rotate: -6 },
];

const MIKU_DIAMONDS: Motif[] = [
  { x: 150, y: 62, scale: 0.9, rotate: 20 },
  { x: 46, y: 212, scale: 0.7, rotate: 45 },
  { x: 186, y: 492, scale: 0.8, rotate: 30 },
  { x: 64, y: 596, scale: 1, rotate: 15 },
];

const GWEN_ROSES: Motif[] = [
  { x: 24, y: 92, scale: 1.1 },
  { x: 176, y: 150, scale: 0.9 },
  { x: 18, y: 288, scale: 1 },
  { x: 180, y: 372, scale: 1.15 },
  { x: 30, y: 486, scale: 1.3 },
  { x: 170, y: 548, scale: 1.1 },
  { x: 92, y: 636, scale: 1.45 },
];

const GWEN_BOWS: Motif[] = [
  { x: 148, y: 58, scale: 0.9, rotate: -18 },
  { x: 52, y: 204, scale: 0.75, rotate: 14 },
  { x: 188, y: 470, scale: 0.85, rotate: -12 },
  { x: 62, y: 590, scale: 1, rotate: 20 },
];

const STAR_SPARKLES: Motif[] = [
  { x: 26, y: 88, scale: 1.1 },
  { x: 174, y: 142, scale: 0.85 },
  { x: 18, y: 268, scale: 0.95 },
  { x: 182, y: 356, scale: 1.2 },
  { x: 32, y: 470, scale: 1.35 },
  { x: 168, y: 538, scale: 1.1 },
  { x: 94, y: 632, scale: 1.5 },
  { x: 150, y: 60, scale: 0.7 },
  { x: 58, y: 596, scale: 0.9 },
];

/* Grok: a gold eight-point star field with small diamonds, matching the
   density of the other three skins' motifs. */
const GROK_STARS: Motif[] = [
  { x: 28, y: 86, scale: 1.05 },
  { x: 172, y: 138, scale: 0.8 },
  { x: 20, y: 262, scale: 0.9 },
  { x: 180, y: 352, scale: 1.15 },
  { x: 30, y: 468, scale: 1.3 },
  { x: 166, y: 536, scale: 1.05 },
  { x: 96, y: 630, scale: 1.45 },
];

const GROK_DIAMONDS: Motif[] = [
  { x: 150, y: 58, scale: 0.8, rotate: 45 },
  { x: 52, y: 206, scale: 0.7, rotate: 45 },
  { x: 188, y: 476, scale: 0.75, rotate: 45 },
  { x: 62, y: 592, scale: 0.9, rotate: 45 },
];

/* Grok 蝙蝠娘: a flight of bats with a few crescent moons, at the same density
   as the other skins' motifs. */
const BAT_BATS: Motif[] = [
  { x: 26, y: 92, scale: 1.05, rotate: -8 },
  { x: 172, y: 150, scale: 0.85, rotate: 10 },
  { x: 22, y: 274, scale: 0.95, rotate: 6 },
  { x: 178, y: 360, scale: 1.15, rotate: -12 },
  { x: 30, y: 470, scale: 1.25, rotate: 8 },
  { x: 166, y: 540, scale: 1.05, rotate: -6 },
  { x: 96, y: 634, scale: 1.4, rotate: 4 },
];

const BAT_MOONS: Motif[] = [
  { x: 150, y: 60, scale: 0.9, rotate: 20 },
  { x: 52, y: 208, scale: 0.75, rotate: -15 },
  { x: 186, y: 478, scale: 0.8, rotate: 25 },
  { x: 62, y: 594, scale: 0.95, rotate: -10 },
];

function Note({ x, y, scale, rotate = 0 }: Motif) {
  return (
    <g transform={`translate(${x} ${y}) rotate(${rotate}) scale(${scale})`}>
      <ellipse cx="0" cy="0" rx="4.4" ry="3.3" transform="rotate(-22)" />
      <rect x="3.2" y="-14" width="1.9" height="14" />
      <path d="M5.1-14c3.4.4 5.4 2.4 5.6 5.6-2-.6-3.6-1.6-5.6-3.4z" />
    </g>
  );
}

function Diamond({ x, y, scale, rotate = 0 }: Motif) {
  return (
    <path
      transform={`translate(${x} ${y}) rotate(${rotate}) scale(${scale})`}
      d="M0-7l5 7-5 7-5-7z"
    />
  );
}

function Rose({ x, y, scale }: Motif) {
  return (
    <g
      transform={`translate(${x} ${y}) scale(${scale})`}
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      strokeLinecap="round"
    >
      <circle r="7" />
      <path d="M-4.2 0a4.2 4.2 0 1 1 8.4 0 2.7 2.7 0 1 1-5.4 0" />
    </g>
  );
}

function Bow({ x, y, scale, rotate = 0 }: Motif) {
  return (
    <path
      transform={`translate(${x} ${y}) rotate(${rotate}) scale(${scale})`}
      d="M0 0l-9-6v12zM0 0l9-6v12zM-2.200-2.400h4.400v4.800h-4.400z"
    />
  );
}

function Sparkle({ x, y, scale }: Motif) {
  return (
    <path
      transform={`translate(${x} ${y}) scale(${scale})`}
      d="M0-9c1.300 4.600 2.600 6 8 9-5.400 3-6.700 4.400-8 9-1.300-4.600-2.600-6-8-9 5.400-3 6.700-4.400 8-9z"
    />
  );
}

function Bat({ x, y, scale, rotate = 0 }: Motif) {
  return (
    <path
      transform={`translate(${x} ${y}) rotate(${rotate}) scale(${scale})`}
      d="M0-4L2.500-7L4-3.500C7-6.500 11-5.500 12-1.500C10-2.500 8.500-1.500 8 .500C7-.500 5.500 0 5 1.500C4 .500 2.500 1 2 2.500L0 4L-2 2.500C-2.500 1-4 .500-5 1.500C-5.500 0-7-.500-8 .500C-8.500-1.500-10-2.500-12-1.500C-11-5.500-7-6.500-4-3.500L-2.500-7Z"
    />
  );
}

function Moon({ x, y, scale, rotate = 0 }: Motif) {
  return (
    <path
      fillRule="evenodd"
      transform={`translate(${x} ${y}) rotate(${rotate}) scale(${scale})`}
      d="M0-6a6 6 0 1 0 0 12a6 6 0 1 0 0-12zM1.600-4a4 4 0 1 0 0 8a4 4 0 1 0 0-8z"
    />
  );
}

function SkinMotif({ skin }: { skin: SkinId }) {
  return (
    <svg
      className="sidebarBgMotifSvg"
      viewBox="0 0 200 700"
      preserveAspectRatio="xMidYMax slice"
      aria-hidden="true"
      focusable="false"
    >
      {skin === "miku" && (
        <>
          <g fill="currentColor">
            {MIKU_NOTES.map((motif) => (
              <Note key={`${motif.x}-${motif.y}`} {...motif} />
            ))}
          </g>
          <g fill="currentColor" opacity="0.7">
            {MIKU_DIAMONDS.map((motif) => (
              <Diamond key={`${motif.x}-${motif.y}`} {...motif} />
            ))}
          </g>
        </>
      )}
      {skin === "gwen" && (
        <>
          <g>
            {GWEN_ROSES.map((motif) => (
              <Rose key={`${motif.x}-${motif.y}`} {...motif} />
            ))}
          </g>
          <g fill="currentColor" opacity="0.7">
            {GWEN_BOWS.map((motif) => (
              <Bow key={`${motif.x}-${motif.y}`} {...motif} />
            ))}
          </g>
        </>
      )}
      {skin === "star" && (
        <g fill="currentColor">
          {STAR_SPARKLES.map((motif) => (
            <Sparkle key={`${motif.x}-${motif.y}`} {...motif} />
          ))}
        </g>
      )}
      {skin === "grok" && (
        <>
          <g fill="currentColor">
            {GROK_STARS.map((motif) => (
              <Sparkle key={`${motif.x}-${motif.y}`} {...motif} />
            ))}
          </g>
          <g fill="currentColor" opacity="0.65">
            {GROK_DIAMONDS.map((motif) => (
              <Diamond key={`${motif.x}-${motif.y}`} {...motif} />
            ))}
          </g>
        </>
      )}
      {skin === "bat" && (
        <>
          <g fill="currentColor">
            {BAT_BATS.map((motif) => (
              <Bat key={`${motif.x}-${motif.y}`} {...motif} />
            ))}
          </g>
          <g fill="currentColor" opacity="0.7">
            {BAT_MOONS.map((motif) => (
              <Moon key={`${motif.x}-${motif.y}`} {...motif} />
            ))}
          </g>
        </>
      )}
    </svg>
  );
}

interface Layers {
  a: string | null;
  b: string | null;
  active: "a" | "b";
}

/** Two stacked layers; the inactive one fades out while the active one fades in. */
function useCrossFade(target: string | null): Layers {
  const [layers, setLayers] = useState<Layers>({ a: target, b: target, active: "a" });
  useEffect(() => {
    setLayers((current) => {
      if (current[current.active] === target) return current;
      const next = current.active === "a" ? "b" : "a";
      return { ...current, [next]: target, active: next } as Layers;
    });
  }, [target]);
  return layers;
}

export function SidebarBackground({
  skin,
  baseUrl,
  navBackgroundUrl,
  navArtUrl,
  silhouetteUrl,
  showSilhouette = false,
}: {
  skin: SkinId;
  /** Skin-level backdrop (`_backgrounds` / `sidebar.bg`). */
  baseUrl: string | null;
  /** `nav.<id>.bg` of the selected item, when it exists. */
  navBackgroundUrl: string | null;
  /** Character art of the selected item, used blurred when no backdrop exists. */
  navArtUrl: string | null;
  /** Character art of the selected item, drawn as the bottom silhouette. */
  silhouetteUrl: string | null;
  /** Switch for the bottom silhouette; off by default. */
  showSilhouette?: boolean;
}) {
  const backdrop = useCrossFade(navBackgroundUrl ?? navArtUrl);
  const silhouette = useCrossFade(silhouetteUrl);
  const hasArt = Boolean(baseUrl || navBackgroundUrl || navArtUrl);

  return (
    <div className={hasArt ? "sidebarBg hasArt" : "sidebarBg"} aria-hidden="true">
      <div className="sidebarBgWash" />
      {baseUrl ? <img className="sidebarBgBase" src={baseUrl} alt="" decoding="async" /> : null}
      {!hasArt && <div className="sidebarBgTexture" />}
      <div className="sidebarBgMotif">
        <SkinMotif skin={skin} />
      </div>
      <div
        className={`sidebarBgNav ${backdrop.active === "a" ? "isCur" : "isPrev"}`}
      >
        {backdrop.a ? (
          <img
            className={
              backdrop.a === navBackgroundUrl
                ? "sidebarBgNavArt isPhoto"
                : "sidebarBgNavArt"
            }
            src={backdrop.a}
            alt=""
            decoding="async"
          />
        ) : null}
      </div>
      <div
        className={`sidebarBgNav ${backdrop.active === "b" ? "isCur" : "isPrev"}`}
      >
        {backdrop.b ? (
          <img
            className={
              backdrop.b === navBackgroundUrl
                ? "sidebarBgNavArt isPhoto"
                : "sidebarBgNavArt"
            }
            src={backdrop.b}
            alt=""
            decoding="async"
          />
        ) : null}
      </div>
      {hasArt && <div className="sidebarBgScrim" />}
      {!hasArt && (
        <div className="sidebarBgSilhouette isProcedural">
          <ChibiFigure skin={skin} navId="home" size={176} silhouette />
        </div>
      )}
      {showSilhouette && (
        <>
          <div
            className={`sidebarBgSilhouette ${silhouette.active === "a" ? "isCur" : "isPrev"}`}
          >
            {silhouette.a ? (
              <img className="sidebarBgSilhouetteArt" src={silhouette.a} alt="" decoding="async" />
            ) : null}
          </div>
          <div
            className={`sidebarBgSilhouette ${silhouette.active === "b" ? "isCur" : "isPrev"}`}
          >
            {silhouette.b ? (
              <img className="sidebarBgSilhouetteArt" src={silhouette.b} alt="" decoding="async" />
            ) : null}
          </div>
        </>
      )}
    </div>
  );
}
