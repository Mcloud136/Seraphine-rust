import { describe, expect, it } from "vitest";
import {
  FOLLOWER_MIN_INSET,
  FOLLOWER_RIGHT_INSET,
  FOLLOWER_SIZE,
  followerBox,
  intersects,
  isInside,
  type Rect,
} from "./followerLayout";

/** Rail geometry measured in the app: 8 rows, 6px gaps, one of them selected. */
const NAV_ITEMS = 8;
const ROW = { width: 179, height: 40 };
const GAP = 6;
const SELECTED = {
  expanded: { width: 199, height: 80 },
  collapsed: { width: 63, height: 80 },
} as const;

/** Lays the rail out for a given selected row, the way the DOM does. */
function rail(selected: number, state: "expanded" | "collapsed"): Rect[] {
  const rows: Rect[] = [];
  let y = 0;
  for (let index = 0; index < NAV_ITEMS; index += 1) {
    const box = index === selected ? SELECTED[state] : ROW;
    rows.push({ x: 0, y, width: box.width, height: box.height });
    y += box.height + GAP;
  }
  return rows;
}

describe("follower placement", () => {
  for (const state of ["expanded", "collapsed"] as const) {
    it(`keeps the character inside the selected box for all 8 rows (${state})`, () => {
      for (let selected = 0; selected < NAV_ITEMS; selected += 1) {
        const rows = rail(selected, state);
        const box = rows[selected];
        const follower = followerBox(box, FOLLOWER_SIZE[state]);

        // Fully inside, with the minimum inset on every side.
        expect(isInside(follower, box, FOLLOWER_MIN_INSET)).toBe(true);
        // Vertically centred.
        expect(follower.y + follower.height / 2).toBeCloseTo(
          box.y + box.height / 2,
          5,
        );
        // Never taller than the box allows.
        expect(follower.height).toBeLessThanOrEqual(box.height - 8);

        // Pinned to the right inner edge when the box is wide enough.
        if (box.width - FOLLOWER_SIZE[state] >= FOLLOWER_RIGHT_INSET * 2) {
          expect(box.x + box.width - (follower.x + follower.width)).toBe(
            FOLLOWER_RIGHT_INSET,
          );
        }

        // Never touches a neighbouring row.
        for (const [index, row] of rows.entries()) {
          if (index === selected) continue;
          expect(intersects(follower, row)).toBe(false);
        }
      }
    });
  }

  it("never grows past the box, whatever size it is asked for", () => {
    const box: Rect = { x: 0, y: 0, width: 63, height: 80 };
    const follower = followerBox(box, 200);
    expect(isInside(follower, box, FOLLOWER_MIN_INSET)).toBe(true);
    expect(follower.width).toBeLessThanOrEqual(box.width - FOLLOWER_MIN_INSET * 2);
    expect(follower.height).toBeLessThanOrEqual(box.height - FOLLOWER_MIN_INSET * 2);
  });

  it("detects a box that is too small to hold the character", () => {
    const box: Rect = { x: 0, y: 0, width: 6, height: 6 };
    const follower = followerBox(box, 64);
    expect(isInside(follower, box, FOLLOWER_MIN_INSET)).toBe(false);
  });
});
