/**
 * Where the follower character sits inside the selected row's box.
 *
 * The box is the selected row itself, so the follower is laid out against the
 * row rectangle — not against the resting slot — otherwise a row that grows
 * taller leaves the character hanging below the box and on top of the next row.
 */

export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** Preferred character size per rail state. */
export const FOLLOWER_SIZE = { expanded: 64, collapsed: 52 } as const;

/** Smallest gap kept between the character and every edge of the box. */
export const FOLLOWER_MIN_INSET = 4;

/** Gap kept from the right edge of the box in the expanded rail. */
export const FOLLOWER_RIGHT_INSET = 8;

/**
 * The follower's rectangle inside a row box.
 *
 * Vertically centred, pinned to the right inner edge, and clamped so it can
 * never leave the box: the collapsed rail is narrower than the character, so
 * the size shrinks to fit instead of overflowing.
 */
export function followerBox(row: Rect, size: number): Rect {
  const wanted = Math.max(0, size);
  const width = Math.min(wanted, Math.max(0, row.width - FOLLOWER_MIN_INSET * 2));
  const height = Math.min(wanted, Math.max(0, row.height - FOLLOWER_MIN_INSET * 2));
  const x = Math.max(
    row.x + FOLLOWER_MIN_INSET,
    row.x + row.width - FOLLOWER_RIGHT_INSET - width,
  );
  const y = row.y + (row.height - height) / 2;
  return { x, y, width, height };
}

/** True when `inner` sits inside `outer` with at least `inset` on every side. */
export function isInside(inner: Rect, outer: Rect, inset: number): boolean {
  return (
    inner.x - outer.x >= inset &&
    inner.y - outer.y >= inset &&
    outer.x + outer.width - (inner.x + inner.width) >= inset &&
    outer.y + outer.height - (inner.y + inner.height) >= inset
  );
}

/** True when two rectangles share any area. */
export function intersects(a: Rect, b: Rect): boolean {
  return (
    a.x < b.x + b.width &&
    b.x < a.x + a.width &&
    a.y < b.y + b.height &&
    b.y < a.y + a.height
  );
}
