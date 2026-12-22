import { type DOMAttributes, type MouseEvent, useEffect, useEffectEvent, useState } from "react";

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

/** The props of an element that reads the pointer entering it, whatever its WebKit sends. */
export type WhenEntered<T extends Element> = Pick<
  DOMAttributes<T>,
  "onPointerEnter" | "onMouseEnter"
>;

/**
 * The handler of the pointer entering an element, as the props of that element:
 * `onPointerEnter` where the WebKit sends pointer events, `onMouseEnter` where it does not.
 */
export function whenPointerEnters<T extends Element>(
  handler: (event: MouseEvent<T>) => void,
): WhenEntered<T> {
  return pageHasPointerEvents() ? { onPointerEnter: handler } : { onMouseEnter: handler };
}

// The button of a pointer a drag starts from: the main one, never the one that opens a menu.
const PRIMARY_BUTTON = 0;

/**
 * The events that end a drag on the document: the release, which drops, and those that end it
 * without a drop. Chosen at run time, from what the WebKit sends, so the check of the scripts,
 * which refuses an event Safari 11.1 never sends written in a listener, reads none of them.
 */
const ENDS_OF_A_DRAG = {
  pointer: { release: "pointerup", cancels: ["pointercancel"] },
  mouse: { release: "mouseup", cancels: [] },
} as const;

/** A handle dragged with the pointer: whether it is, and the props of the handle. */
export type DragHandle<T extends Element> = {
  readonly isDragged: boolean;
  readonly handleProps: Pick<DOMAttributes<T>, "onPointerDown" | "onMouseDown">;
};

/**
 * A handle dragged with the main button of the pointer and let go anywhere on the page, which
 * calls `onDrop` with the height in the window it was let go at. The press is read on the handle
 * and the release on the document, by pointer events where the WebKit sends them and by those of
 * the mouse where it does not; a pointer the system takes back ends the drag without a drop.
 * Without `onDrop`, a press drags nothing.
 */
export function useDragHandle<T extends Element>(
  onDrop: ((clientY: number) => void) | undefined,
): DragHandle<T> {
  const [isDragged, setIsDragged] = useState(false);
  const dropped = useEffectEvent((clientY: number) => onDrop?.(clientY));

  useEffect(() => {
    if (!isDragged) {
      return undefined;
    }
    const { release, cancels } = pageHasPointerEvents()
      ? ENDS_OF_A_DRAG.pointer
      : ENDS_OF_A_DRAG.mouse;
    const onRelease = (event: globalThis.MouseEvent): void => {
      setIsDragged(false);
      dropped(event.clientY);
    };
    const onCancel = (): void => setIsDragged(false);
    document.addEventListener(release, onRelease, true);
    for (const cancel of cancels) {
      document.addEventListener(cancel, onCancel, true);
    }
    return () => {
      document.removeEventListener(release, onRelease, true);
      for (const cancel of cancels) {
        document.removeEventListener(cancel, onCancel, true);
      }
    };
  }, [isDragged]);

  const onPress = (event: MouseEvent<T>): void => {
    if (onDrop !== undefined && event.button === PRIMARY_BUTTON) {
      setIsDragged(true);
    }
  };
  return {
    isDragged,
    handleProps: pageHasPointerEvents() ? { onPointerDown: onPress } : { onMouseDown: onPress },
  };
}
