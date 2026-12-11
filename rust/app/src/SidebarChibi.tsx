import { ChibiFigure } from "./chibiFigure";
import type { SkinId } from "./theme";
import type { SidebarNavId } from "./sidebarArt";

/**
 * One navigation item's character: the cached artwork when the slot is filled,
 * the self-made chibi figure otherwise. The element is always a character —
 * never a colour block or a line icon.
 */
export function SidebarChibi({
  skin,
  navId,
  url,
  size = 32,
}: {
  skin: SkinId;
  navId: SidebarNavId;
  url: string | null;
  size?: number;
}) {
  if (url) {
    return (
      <img
        className="chibiArt"
        src={url}
        alt=""
        width={size}
        height={size}
        decoding="async"
        draggable={false}
      />
    );
  }
  return <ChibiFigure skin={skin} navId={navId} size={size} />;
}
