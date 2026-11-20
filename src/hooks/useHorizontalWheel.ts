import { useEffect, type RefObject } from "react";

/**
 * The vertical wheel scrolls the element sideways - a horizontal strip with no scrollbar (the tabs), as
 * in browsers. A sideways gesture (touchpad, tilted wheel) and a strip that fits are left alone.
 *
 * A native listener: React's `onWheel` is passive and cannot stop the page from scrolling too.
 */
export function useHorizontalWheel(ref: RefObject<HTMLElement | null>): void {
  useEffect(() => {
    const element = ref.current;
    if (!element) return;

    const onWheel = (event: WheelEvent) => {
      const sideways = Math.abs(event.deltaX) >= Math.abs(event.deltaY);
      const overflows = element.scrollWidth > element.clientWidth;
      if (sideways || !overflows) return;

      event.preventDefault();
      element.scrollLeft += event.deltaY;
    };

    element.addEventListener("wheel", onWheel, { passive: false });
    return () => element.removeEventListener("wheel", onWheel);
  }, [ref]);
}
