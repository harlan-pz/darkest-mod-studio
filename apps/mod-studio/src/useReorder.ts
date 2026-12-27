import {
  useEffect,
  useRef,
  useState,
  type PointerEvent as ReactPointerEvent,
  type MouseEvent as ReactMouseEvent,
} from "react";
import { dragOrder } from "./model";

type Preview = {
  anchor: string;
  picked: Set<string>;
  ranks: Map<string, number>;
  position: number;
  offsets: Map<string, number>;
  inside: boolean;
};

export function useReorder(
  ids: string[],
  active: Set<string>,
  shown: string[],
  commit: (order: string[]) => void,
) {
  const [preview, setPreview] = useState<Preview>();
  const cancel = useRef<() => void>(() => {});
  const dragged = useRef(false);
  function suppressClick(event: ReactMouseEvent) {
    if (dragged.current && event.detail > 0) {
      event.stopPropagation();
      event.preventDefault();
    }
    dragged.current = false;
  }
  const view = shown.join("\0");
  useEffect(() => () => cancel.current(), [ids, view]);

  function begin(
    event: ReactPointerEvent<HTMLDivElement>,
    anchor: string,
    pick: string[],
  ) {
    if (!event.isPrimary || event.button !== 0 || !pick.length) return;
    const handle = event.currentTarget;
    const container = handle.closest<HTMLElement>(".scroller");
    if (!container) return;
    const list = container;
    cancel.current();
    dragged.current = false;
    const { pointerId, clientX: startX, clientY: startY } = event;
    const box = handle.getBoundingClientRect();
    const scrollStart = list.scrollTop;
    const picked = new Set(pick),
      visible = new Set(shown);
    let x = startX,
      y = startY,
      frame = 0,
      started = false,
      lastDelta = NaN,
      inside = false;
    let order = ids;

    function paint() {
      const bounds = list.getBoundingClientRect();
      const valid =
        x >= bounds.left &&
        x < bounds.right &&
        y >= bounds.top &&
        y < bounds.bottom;
      const dy = y - startY + list.scrollTop - scrollStart;
      const delta = valid ? Math.round(dy / box.height) : 0;
      // The lifted row follows the pointer every frame. React only updates on a slot change.
      list.style.setProperty(
        "--lift-y",
        Math.round(y - startY + box.top) + "px",
      );
      if (delta === lastDelta && valid === inside) return;
      inside = valid;
      lastDelta = delta;
      order = dragOrder(ids, shown, pick, anchor, delta);
      const ranks = new Map(
        order.filter((id) => active.has(id)).map((id, i) => [id, i + 1]),
      );
      const offsets = new Map<string, number>();
      let i = 0;
      for (const id of order) {
        if (!visible.has(id)) continue;
        if (shown[i] !== id) offsets.set(id, i);
        i++;
      }
      setPreview({
        anchor,
        picked,
        inside,
        ranks,
        offsets,
        position: (offsets.get(anchor) ?? shown.indexOf(anchor)) + 1,
      });
    }

    let lastTime = performance.now();
    function tick(time: number) {
      const bounds = list.getBoundingClientRect();
      const edge = Math.min(64, bounds.height / 4);
      const distance =
        y < bounds.top + edge
          ? y - bounds.top - edge
          : Math.max(0, y - bounds.bottom + edge);
      if (
        x >= bounds.left &&
        x < bounds.right &&
        y >= bounds.top &&
        y < bounds.bottom &&
        distance
      ) {
        const speed = Math.sign(distance) * Math.pow(distance / edge, 2) * 0.85;
        const next = list.scrollTop + speed * Math.min(time - lastTime, 32);
        list.scrollTop = next;
      }
      lastTime = time;
      paint();
      frame = requestAnimationFrame(tick);
    }
    function move(e: PointerEvent) {
      if (e.pointerId !== pointerId) return;
      x = e.clientX;
      y = e.clientY;
      if (started || Math.hypot(x - startX, y - startY) < 4) return;
      // Capture only once movement is deliberate. Plain clicks retain the original
      // target (checkbox, star, switch or rank) even when pressed on its icon.
      started = true;
      dragged.current = true;
      handle.setPointerCapture(pointerId);
      list.style.setProperty("--lift-left", box.left + "px");
      list.style.setProperty("--lift-width", box.width + "px");
      paint();
      frame = requestAnimationFrame(tick);
    }
    function end(e: PointerEvent) {
      if (e.pointerId !== pointerId) return;
      if (started) {
        x = e.clientX;
        y = e.clientY;
        paint();
      }
      finish();
      if (started && inside && order !== ids) commit(order);
    }
    function key(e: KeyboardEvent) {
      if (e.key === "Escape") {
        e.preventDefault();
        e.stopImmediatePropagation();
        finish();
      }
    }
    function finish() {
      cancelAnimationFrame(frame);
      window.removeEventListener("pointermove", move, true);
      window.removeEventListener("pointerup", end, true);
      window.removeEventListener("pointercancel", finish, true);
      handle.removeEventListener("lostpointercapture", finish);
      window.removeEventListener("blur", finish);
      window.removeEventListener("resize", finish);
      window.removeEventListener("keydown", key, true);
      if (handle.hasPointerCapture(pointerId))
        handle.releasePointerCapture(pointerId);
      cancel.current = () => {};
      setPreview(undefined);
    }
    cancel.current = finish;
    window.addEventListener("pointermove", move, true);
    window.addEventListener("pointerup", end, true);
    window.addEventListener("pointercancel", finish, true);
    handle.addEventListener("lostpointercapture", finish);
    window.addEventListener("blur", finish);
    window.addEventListener("resize", finish);
    window.addEventListener("keydown", key, true);
  }
  return { preview, begin, suppressClick };
}
