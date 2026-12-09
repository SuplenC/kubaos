// A whole screen seen through a window onto one part of it: the screen drawn at its own size and
// cut to the part (`subject`) with `space.s64` of the screen round it. A stage would otherwise
// scale a wider screen down to fit (the motion player) or show its start and scroll (a section's
// stage), so a dialog in the screen's middle came out a fraction of its size, or cut. Framed, it is
// shown at true pixels with what lies round it, and the window follows it as it is laid out again.
//
// It keeps no space of its own: the frame is the subject's box and the margin, whole pixels, and
// moves (a dialog rising into place) are the subject's own, inside it. It is never wider than the
// column it stands in: where the subject and its margin don't fit, the window is cut narrower round
// the subject's middle, never scaled and never let out past the column as a wider sample is.

import { el } from "./dom.ts";
import { length } from "../lib/tokens.ts";

/** How far `inner` is from `outer`'s top left as laid out, transforms and translations aside. */
function offsetIn(inner: HTMLElement, outer: HTMLElement): { x: number; y: number } {
  let x = 0;
  let y = 0;
  for (let at: HTMLElement | null = inner; at && at !== outer; at = at.offsetParent as HTMLElement | null) {
    x += at.offsetLeft;
    y += at.offsetTop;
    if (at.offsetParent === null) break;
  }
  return { x, y };
}

/**
 * `screen` cut to the first element matching `subject` in it, with `space.s64` round it. `width`,
 * the subject's width as CSS where it is known before layout (a dialog's), sizes the frame from the
 * start, so a stage measuring it before it is placed reads its true width.
 */
export function framedOn(screen: HTMLElement, subject: string, width?: string): HTMLElement {
  const frame = el("div", "page-framed", screen);
  if (width) frame.style.width = `calc(${width} + 2 * var(--space-s64))`;
  const place = () => {
    const part = screen.querySelector<HTMLElement>(subject);
    if (!part || !frame.isConnected) return;
    const margin = length("space-s64");
    const at = offsetIn(part, screen);
    frame.style.width = `${Math.round(part.offsetWidth + 2 * margin)}px`;
    frame.style.height = `${Math.round(part.offsetHeight + 2 * margin)}px`;
    // The width it is given, which `max-width` holds to the column.
    const shown = frame.offsetWidth;
    const left = Math.round(at.x + part.offsetWidth / 2 - shown / 2);
    const top = Math.round(at.y - margin);
    screen.style.left = `${-Math.min(Math.max(0, left), Math.max(0, screen.offsetWidth - shown))}px`;
    screen.style.top = `${-Math.max(0, top)}px`;
  };
  const sizes = new ResizeObserver(place);
  sizes.observe(screen);
  // The column it stands in narrows with the window.
  sizes.observe(frame);
  // The subject is drawn with the screen, and can change size as it is answered or scrolled.
  requestAnimationFrame(() => {
    const part = screen.querySelector<HTMLElement>(subject);
    if (part) sizes.observe(part);
    place();
  });
  return frame;
}
