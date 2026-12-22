import type { DOMAttributes, MouseEvent } from "react";

/**
 * Whether a page's WebKit sends pointer events. That of High Sierra, Safari 11.1, has none (they
 * came with Safari 13) and sends the events of the mouse alone: a handler of a pointer event never
 * runs there, so the interface reads the mouse in its place. A Mac has no touch events.
 */
export function hasPointerEvents(view: Window | null): boolean {
  return view !== null && "PointerEvent" in view;
}

function pageHasPointerEvents(): boolean {
  return hasPointerEvents(typeof window === "undefined" ? null : window);
}

/** The props of an element that reads a move of the pointer over it, whatever its WebKit sends. */
export type WhenMoved<T extends Element> = Pick<DOMAttributes<T>, "onPointerMove" | "onMouseMove">;

/**
 * The handler of a move of the pointer over an element, as the props of that element:
 * `onPointerMove` where the WebKit sends pointer events, `onMouseMove` where it does not.
 */
export function whenPointerMoves<T extends Element>(
  handler: (event: MouseEvent<T>) => void,
): WhenMoved<T> {
  return pageHasPointerEvents() ? { onPointerMove: handler } : { onMouseMove: handler };
}
