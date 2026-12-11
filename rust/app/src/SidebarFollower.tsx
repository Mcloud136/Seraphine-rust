import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { ChibiFigure } from "./chibiFigure";
import type { SkinId } from "./theme";
import type { SidebarNavId } from "./sidebarArt";
import { followerBox } from "./followerLayout";

interface Layer {
  url: string | null;
  navId: SidebarNavId;
}

interface LayerState {
  a: Layer;
  b: Layer;
  active: "a" | "b";
}

interface Point {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** Travel duration; the same as the selected row's expand transition. */
const FOLLOW_MS = 380;

/** Frames spent re-reading the anchor after landing, while the row settles. */
const SETTLE_FRAMES = 8;

/** Slight overshoot (about 3.5%) that settles by `t = 1`, like the CSS curve. */
function spring(t: number): number {
  if (t >= 1) return 1;
  return 1 - Math.exp(-7.5 * t) * Math.cos(7 * t);
}

/**
 * The character that follows the selection.
 *
 * A single element that travels onto the selected row and shows that row's
 * artwork. The selected row grows while it travels, so the target is measured
 * again on every frame instead of being captured once: a position captured at
 * the moment of the click would end up off-centre by the height the row gains.
 * `data-motion="reduce"` skips the animation and lands in one step.
 */
export function SidebarFollower({
  container,
  navId,
  url,
  skin,
  size,
  reactNonce,
  layoutKey,
}: {
  /** The positioned rail element; a ref object is not enough because a child
   *  layout effect runs before the parent ref is attached. */
  container: HTMLElement | null;
  navId: SidebarNavId;
  url: string | null;
  skin: SkinId;
  size: number;
  /** Bumped on every click so the reaction animation restarts. */
  reactNonce: number;
  /** Changes when the row layout changes (collapsed / expanded). */
  layoutKey: string;
}) {
  const [position, setPosition] = useState<Point | null>(null);
  const current = useRef<Point | null>(null);
  const [layers, setLayers] = useState<LayerState>({
    a: { url, navId },
    b: { url, navId },
    active: "a",
  });

  useEffect(() => {
    setLayers((current) => {
      const shown = current[current.active];
      // The artwork can arrive after the first paint, so the URL has to be
      // part of the comparison — not just the navigation id.
      if (shown.navId === navId && shown.url === url) return current;
      const next = current.active === "a" ? "b" : "a";
      return { ...current, [next]: { url, navId }, active: next } as LayerState;
    });
  }, [navId, url]);

  /**
   * Where the follower belongs right now: inside the selected row's own box,
   * vertically centred and pinned to its right inner edge.
   */
  const measure = useCallback((): Point | null => {
    if (!container) return null;
    const anchors = container.querySelectorAll<HTMLElement>(
      `[data-nav-chibi="${navId}"]`,
    );
    let anchor: HTMLElement | null = null;
    for (const candidate of anchors) {
      // Fluent renders a hidden "reserved space" copy next to the visible
      // content; only the visible anchor may be measured.
      if (!candidate.closest('[class*="reserved-space"]')) {
        anchor = candidate;
        break;
      }
    }
    anchor ??= anchors[0] ?? null;
    const row = anchor?.closest('[role="tab"]') as HTMLElement | null;
    if (!row) return null;
    const host = container.getBoundingClientRect();
    const rect = row.getBoundingClientRect();
    const box = followerBox(
      {
        x: rect.left - host.left,
        y: rect.top - host.top,
        width: rect.width,
        height: rect.height,
      },
      size,
    );
    return {
      x: Math.round(box.x),
      y: Math.round(box.y),
      width: Math.round(box.width),
      height: Math.round(box.height),
    };
  }, [container, navId, size]);

  useLayoutEffect(() => {
    if (!container) return;
    const target = measure();
    if (!target) {
      current.current = null;
      setPosition(null);
      return;
    }

    const from = current.current;
    const reduced = document.documentElement.dataset.motion === "reduce";

    /**
     * The row's own size settles after this commit — the selected row grows
     * from 40px to 80px and the previous one shrinks — so a single reading can
     * be stale. Re-reading for a few frames after landing keeps the character
     * inside the box instead of hanging below it.
     */
    const settle = () => {
      let frames = 0;
      let handle = 0;
      const step = () => {
        const live = measure();
        if (live) {
          current.current = live;
          setPosition(live);
        }
        if (++frames < SETTLE_FRAMES) handle = requestAnimationFrame(step);
      };
      handle = requestAnimationFrame(step);
      return () => cancelAnimationFrame(handle);
    };

    if (!from || reduced) {
      current.current = target;
      setPosition(target);
      return settle();
    }

    const start = performance.now();
    let frame = 0;
    let stopSettling: (() => void) | undefined;
    const tick = (now: number) => {
      const progress = Math.min(1, (now - start) / FOLLOW_MS);
      const eased = spring(progress);
      const live = measure() ?? target;
      const next = {
        x: Math.round(from.x + (live.x - from.x) * eased),
        y: Math.round(from.y + (live.y - from.y) * eased),
        width: Math.round(from.width + (live.width - from.width) * eased),
        height: Math.round(from.height + (live.height - from.height) * eased),
      };
      current.current = next;
      setPosition(next);
      if (progress < 1) {
        frame = requestAnimationFrame(tick);
      } else {
        current.current = live;
        setPosition(live);
        stopSettling = settle();
      }
    };
    frame = requestAnimationFrame(tick);
    return () => {
      cancelAnimationFrame(frame);
      stopSettling?.();
    };
  }, [container, navId, size, layoutKey, measure]);

  // A window resize moves the rows without a selection change.
  useEffect(() => {
    const onResize = () => {
      const target = measure();
      if (!target) return;
      current.current = target;
      setPosition(target);
    };
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, [measure]);

  if (!position) return null;

  const renderLayer = (layer: Layer, key: "a" | "b") => (
    <div
      key={key}
      className={`followerArt ${layers.active === key ? "isCur" : "isPrev"}`}
    >
      {layer.url ? (
        <img
          className="chibiArt"
          src={layer.url}
          alt=""
          decoding="async"
          draggable={false}
        />
      ) : (
        <ChibiFigure skin={skin} navId={layer.navId} size={position.width} />
      )}
    </div>
  );

  const parity = reactNonce % 2 === 0 ? "A" : "B";

  return (
    <div
      className="sidebarFollower"
      style={{
        width: position.width,
        height: position.height,
        transform: `translate3d(${position.x}px, ${position.y}px, 0)`,
      }}
      aria-hidden="true"
    >
      <span className={`followerGlow followerGlow${parity}`} />
      <div className="followerBreath">
        <div className={`followerPop followerPop${parity}`}>
          {renderLayer(layers.a, "a")}
          {renderLayer(layers.b, "b")}
        </div>
      </div>
    </div>
  );
}
