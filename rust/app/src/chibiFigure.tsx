import type { SkinId } from "./theme";
import type { SidebarNavId } from "./sidebarArt";

/**
 * Self-made chibi figures used whenever an artwork slot is empty. They are
 * deliberately characters — hair, face, body, arms and a prop — so an empty
 * slot never degrades into a colour block or a line icon.
 *
 * All colours come from `--s-chibi-*` variables, so a skin switch repaints the
 * figures without re-rendering them.
 */

type HairStyle = "twintail" | "bob" | "wave";
type Pose = "rest" | "wave" | "cheer";
type PropKind =
  | "heart"
  | "magnifier"
  | "card"
  | "gear"
  | "trophy"
  | "star"
  | "wrench"
  | "box";

const HAIR: Record<SkinId, HairStyle> = {
  grok: "twintail",
  bat: "wave",
};

const POSE: Record<SidebarNavId, Pose> = {
  home: "wave",
  search: "rest",
  gameinfo: "cheer",
  functions: "rest",
  opgg: "cheer",
  tft: "wave",
  auxiliary: "rest",
  loot: "cheer",
  settings: "rest",
};

const PROP: Record<SidebarNavId, PropKind> = {
  home: "heart",
  search: "magnifier",
  gameinfo: "card",
  functions: "gear",
  opgg: "trophy",
  tft: "star",
  auxiliary: "wrench",
  loot: "box",
  settings: "gear",
};

const HANDS: Record<Pose, { left: [number, number]; right: [number, number] }> = {
  rest: { left: [16, 51], right: [48, 50] },
  wave: { left: [16, 51], right: [52, 31] },
  cheer: { left: [12, 31], right: [52, 31] },
};

/**
 * Four colour combinations per skin so neighbouring rows never show the same
 * figure: bit 0 picks the hair tone, bit 1 the outfit tone.
 */
const VARIANT: Record<SidebarNavId, number> = {
  home: 0,
  search: 1,
  gameinfo: 2,
  functions: 3,
  opgg: 1,
  tft: 2,
  auxiliary: 0,
  loot: 1,
  settings: 3,
};

const INK = "var(--s-chibi-ink)";
const SKIN = "var(--s-chibi-skin)";
const OUTFIT_2 = "var(--s-chibi-outfit-2)";
const ACCENT = "var(--s-chibi-accent)";

function HairBack({ style, color }: { style: HairStyle; color: string }) {
  return (
    <g fill={color}>
      {style === "twintail" && (
        <>
          <path d="M14 19C7 24 5.5 38 7.5 47c1 5 4 7.5 6.5 6 1.6-6 1.6-16 3.5-27z" />
          <path d="M50 19c7 5 8.5 19 6.5 28-1 5-4 7.5-6.5 6-1.6-6-1.6-16-3.5-27z" />
        </>
      )}
      {style === "bob" && (
        <path d="M13 24c-1.4 9-.4 16 5 19h28c5.4-3 6.4-10 5-19-1.4-9-9-15-19-15s-17.6 6-19 15z" />
      )}
      {style === "wave" && (
        <path d="M14 22c-5 9-4.4 20-1 28-3 6-2.4 11 2 13.5h34c4.4-2.5 5-7.5 2-13.5 3.4-8 4-19-1-28-3-8-10-12.5-18-12.5S17 14 14 22z" />
      )}
      <ellipse cx="32" cy="24" rx="17" ry="16" />
    </g>
  );
}

function HairAccessory({ style }: { style: HairStyle }) {
  if (style === "twintail") {
    return (
      <g fill={ACCENT}>
        <rect x="10.5" y="14.5" width="6.5" height="6.5" rx="1.6" />
        <rect x="47" y="14.5" width="6.5" height="6.5" rx="1.6" />
      </g>
    );
  }
  if (style === "bob") {
    return (
      <g fill={ACCENT}>
        <path d="M13 19l-7-4.5v9zM13 19l7-4.5v9z" />
        <path d="M51 19l-7-4.5v9zM51 19l7-4.5v9z" />
        <circle cx="13" cy="19" r="2" />
        <circle cx="51" cy="19" r="2" />
      </g>
    );
  }
  return (
    <g fill={ACCENT}>
      <path d="M44 9.5l1.6 3.7 3.9.4-3 2.5.9 3.8-3.4-2.1-3.4 2.1.9-3.8-3-2.5 3.9-.4z" />
      <path d="M32 9c1-4 4-6 7-5.5-2.4 1.2-3.6 3-3.8 5.5z" />
    </g>
  );
}

function Prop({ kind, x, y }: { kind: PropKind; x: number; y: number }) {
  switch (kind) {
    case "heart":
      return (
        <path
          transform={`translate(${x} ${y})`}
          d="M0 5.2C-6.6.9-5-4.6-2.4-4.6c1.3 0 2 .7 2.4 1.7.4-1 1.1-1.7 2.4-1.7C5-4.6 6.6.9 0 5.2z"
          fill={ACCENT}
        />
      );
    case "star":
      return (
        <path
          transform={`translate(${x} ${y})`}
          d="M0-6.2l1.8 4.3 4.5.4-3.4 2.9 1 4.4L0 3.5l-3.9 2.3 1-4.4-3.4-2.9 4.5-.4z"
          fill={ACCENT}
        />
      );
    case "magnifier":
      return (
        <g transform={`translate(${x} ${y})`}>
          <circle cx="-1" cy="-1" r="4.1" fill="none" stroke={INK} strokeWidth="2.1" />
          <path d="M2.2 2.2l4 4" stroke={INK} strokeWidth="2.6" strokeLinecap="round" />
        </g>
      );
    case "gear":
      return (
        <g transform={`translate(${x} ${y})`}>
          <path
            d="M0-6.4l1.7 1.3 2.1-.7 1 1.9 2 .9-.7 2.1L7.4 0 6.1 1.7l.7 2.1-2 .9-1 1.9-2.1-.7L0 7.4l-1.7-1.5-2.1.7-1-1.9-2-.9.7-2.1L-7.4 0l1.3-1.7-.7-2.1 2-.9 1-1.9 2.1.7z"
            fill={ACCENT}
          />
          <circle r="2.2" fill={SKIN} />
        </g>
      );
    case "trophy":
      return (
        <g transform={`translate(${x} ${y})`}>
          <path d="M-4.6-5.4h9.2v3.6c0 2.7-2 4.6-4.6 4.6s-4.6-1.9-4.6-4.6z" fill={ACCENT} />
          <path
            d="M-4.6-4.3h-2.2c0 2.6 1 3.8 2.6 4.1M4.6-4.3h2.2c0 2.6-1 3.8-2.6 4.1"
            fill="none"
            stroke={ACCENT}
            strokeWidth="1.5"
          />
          <path d="M-1.5 2.8h3V5h1.7v1.8h-6.4V5h1.7z" fill={INK} />
        </g>
      );
    case "card":
      return (
        <g transform={`translate(${x} ${y})`}>
          <rect
            x="-4.6"
            y="-6.2"
            width="9.2"
            height="12.4"
            rx="1.9"
            fill={OUTFIT_2}
            stroke={INK}
            strokeWidth="1.3"
          />
          <path d="M0-3.4l1.7 2.3L0 2.4-1.7-1.1z" fill={ACCENT} />
        </g>
      );
    case "wrench":
      return (
        <g transform={`translate(${x} ${y})`}>
          <path d="M-5.6 4.8l5.6-5.6" stroke={INK} strokeWidth="3.2" strokeLinecap="round" />
          <circle cx="2.4" cy="-3.4" r="3.3" fill="none" stroke={INK} strokeWidth="2.3" />
        </g>
      );
    case "box":
      return (
        <g transform={`translate(${x} ${y})`}>
          <rect x="-5" y="-3" width="10" height="8" rx="1.4" fill={ACCENT} stroke={INK} strokeWidth="1.3" />
          <path d="M-5-3V-4.4c0-1.5 1-2.6 2.3-2.6h5.4C3.9-7 5-5.9 5-4.4V-3" fill="none" stroke={INK} strokeWidth="1.4" />
          <path d="M-1.4-3v8M1.4-3v8" stroke={OUTFIT_2} strokeWidth="1.2" />
        </g>
      );
  }
}

/**
 * A chibi figure for one navigation item. `silhouette` flattens every shape to
 * `currentColor` so the same drawing can be used as the sidebar backdrop.
 */
export function ChibiFigure({
  skin,
  navId,
  size = 40,
  silhouette = false,
}: {
  skin: SkinId;
  navId: SidebarNavId;
  size?: number;
  silhouette?: boolean;
}) {
  const hair = HAIR[skin];
  const variant = VARIANT[navId];
  const hairColor =
    variant & 1 ? "var(--s-chibi-hair-2)" : "var(--s-chibi-hair)";
  const outfitColor =
    variant & 2 ? "var(--s-chibi-outfit-alt)" : "var(--s-chibi-outfit)";
  const pose = POSE[navId];
  const hands = HANDS[pose];
  const prop = PROP[navId];

  return (
    <svg
      className={silhouette ? "chibiFigure chibiSilhouette" : "chibiFigure"}
      width={size}
      height={size}
      viewBox="0 0 64 64"
      aria-hidden="true"
      focusable="false"
    >
      <HairBack style={hair} color={hairColor} />
      <path
        d="M23 41c0-2.2 1.8-3.6 4-3.6h10c2.2 0 4 1.4 4 3.6l2.8 16.6c.3 2-1 3.4-3 3.4H23.2c-2 0-3.3-1.4-3-3.4z"
        fill={outfitColor}
      />
      <path d="M26.5 37.6h11c-.8 3.2-2.9 4.6-5.5 4.6s-4.7-1.4-5.5-4.6z" fill={OUTFIT_2} />
      <g stroke={outfitColor} strokeWidth="5.4" strokeLinecap="round" fill="none">
        <path d={`M22 42.5L${hands.left[0]} ${hands.left[1]}`} />
        <path d={`M42 42.5L${hands.right[0]} ${hands.right[1]}`} />
      </g>
      <circle cx={hands.left[0]} cy={hands.left[1]} r="3" fill={SKIN} />
      <circle cx={hands.right[0]} cy={hands.right[1]} r="3" fill={SKIN} />
      <ellipse cx="32" cy="26" rx="15" ry="14" fill={SKIN} />
      <path
        d="M17 25.5C16.4 15.8 22.6 10 32 10s15.600 5.800 15 15.500c-2-4.200-5.200-6-8.200-3.800-1-4.200-4-6-7-3-3-3-6-1.200-7 3-3-2.200-6.200-.400-8.200 3.800z"
        fill={hairColor}
      />
      <g>
        <ellipse cx="25.500" cy="28" rx="2.600" ry="3.500" fill={INK} />
        <ellipse cx="38.500" cy="28" rx="2.600" ry="3.500" fill={INK} />
        <circle cx="26.500" cy="26.600" r="1.100" fill="var(--s-chibi-eye)" />
        <circle cx="39.500" cy="26.600" r="1.100" fill="var(--s-chibi-eye)" />
        <ellipse cx="20.500" cy="33" rx="3.100" ry="1.800" fill={ACCENT} opacity="0.45" />
        <ellipse cx="43.500" cy="33" rx="3.100" ry="1.800" fill={ACCENT} opacity="0.45" />
        <path
          d="M29.200 34.200q2.800 3 5.600 0"
          fill="none"
          stroke={INK}
          strokeWidth="1.500"
          strokeLinecap="round"
        />
      </g>
      <HairAccessory style={hair} />
      <Prop kind={prop} x={hands.right[0] + 1.500} y={hands.right[1] - 2.500} />
    </svg>
  );
}
