import {
  autoUpdate,
  computePosition,
  type Placement as FloatingPlacement,
  flip,
  offset,
  shift,
  size,
} from "@floating-ui/dom";
import { createFocusTrap } from "focus-trap";
import { type FocusableElement, focusable, tabbable } from "tabbable";
import { hasPointerEvents } from "../pointer/pointer.ts";
import { holdScroll } from "./scroll-hold.ts";
import {
  type RefCallback,
  type RefObject,
  useCallback,
  useEffectEvent,
  useLayoutEffect,
  useState,
} from "react";
/**
 * The columns of the frame that scroll on their own, the window never scrolling under them: the
 * main column, and beside an inspector the content, which scrolls in its place.
 */
function scrollingColumnsOf(document: Document): HTMLElement[] {
  return Array.from(document.querySelectorAll<HTMLElement>(".ui-main, .ui-split > .ui-content"));
}

/**
 * The layer of the popups of `packages/ui`: what a dialog, a popover, a menu, a select and an
 * autocomplete share while they are open.
 *
 * Where a popup is rendered: in a portal, into the element of the nearest `OverlayLayer` (or the
 * body without one), never in place beside its trigger. In place, a popup would be clipped by any
 * box of the screen that hides its overflow and stacked under any box with a z-index of its own,
 * and a modal one would hide from assistive technology only the siblings of its own ancestors,
 * leaving the rest of its trigger's box heard. One exception: the list of the field that proposes
 * (`proposal-field.tsx`) is rendered in place after its field, not modal, so that Tab reaches the
 * chips inside it next and a phone gives it its place in the page; its stylesheet keeps it above
 * what follows and below the overlay layer. A popup opened from inside another is so rendered
 * beside it, not inside it: which popup is above which is the order they opened in, kept in one
 * stack of the open layers, never read from the tree. Escape goes to the topmost layer alone, and
 * a press inside any layer opened after one counts as inside that one.
 */

/** The side of its trigger a popup is placed on, when there is room for it there. */
export const Side = { Top: "top", Right: "right", Bottom: "bottom", Left: "left" } as const;
export type Side = (typeof Side)[keyof typeof Side];

/** Which edge of the popup lines up with the same edge of its trigger, along the side. */
export const Align = { Start: "start", Centre: "centre", End: "end" } as const;
export type Align = (typeof Align)[keyof typeof Align];

/**
 * What a placed popup is moved from: the corner of the window (`position: fixed`), or that of the
 * page (`position: absolute`), as the popover is, which Base UI placed so: Chromium draws the text
 * and the frame of a popup out of the flow on other pixels in one and the other, and the
 * references of the menu and of the select were drawn in the window, that of the popover in the
 * page.
 */
export const Anchoring = { Window: "window", Page: "page" } as const;
export type Anchoring = (typeof Anchoring)[keyof typeof Anchoring];

export type Placement = {
  readonly side: Side;
  readonly align: Align;
  /** Between the trigger and the popup, in pixels. */
  readonly gap: number;
  /** The window when it is not given. */
  readonly anchoring?: Anchoring | undefined;
  /**
   * What the popup pushed along its side keeps between itself and the edge of the window, in
   * pixels: `ROOM_FROM_THE_EDGE` when it is not given.
   */
  readonly roomFromTheEdge?: number | undefined;
};

const POSITION_OF = { [Anchoring.Window]: "fixed", [Anchoring.Page]: "absolute" } as const;

// What a popup pushed along its side keeps between itself and the edge of the window, in pixels.
const ROOM_FROM_THE_EDGE = 8;

// What a press of the pointer gives the focus to, outside a popup: the focus then stays there.
const TAKES_THE_FOCUS =
  'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex], [contenteditable="true"]';

// The width of the trigger and the room left to the popup on its side, which a stylesheet reads
// to draw a list as wide as its select, scroll what does not fit in the window and wrap what a
// popover says rather than widen the page.
const ANCHOR_WIDTH = "--anchor-width";
const AVAILABLE_WIDTH = "--available-width";
const AVAILABLE_HEIGHT = "--available-height";

const PLACED_STYLES = [
  "position",
  "left",
  "top",
  "transform",
  ANCHOR_WIDTH,
  AVAILABLE_WIDTH,
  AVAILABLE_HEIGHT,
] as const;

function floatingPlacementOf({ side, align }: Placement): FloatingPlacement {
  switch (align) {
    case Align.Start:
      return `${side}-start`;
    case Align.Centre:
      return side;
    case Align.End:
      return `${side}-end`;
  }
}

function sideOf(placement: FloatingPlacement): string {
  return placement.split("-")[0] ?? placement;
}

/**
 * Places the popup against its trigger, on the side asked or, without room there, on the other,
 * pushed along it to stay in the window, and keeps it there while either moves, is resized or
 * scrolled with what holds it, until the function given back is called, which takes back every
 * style it set. The popup is placed through the CSSOM of its element (`position: fixed` at the
 * corner of the window, or `absolute` at that of the page, see `Anchoring`, moved by a
 * `transform` on whole pixels of the screen), which the policy of
 * the page allows, out of the flow at once, and says the side it is on in `data-side`, the width
 * of the trigger in `--anchor-width` and the room left on that side in `--available-width` and
 * `--available-height`.
 * Its first place is computed as it is set up (`autoUpdate` places at once, and the reading of
 * the page answers in microtasks), so a popup set up before the browser draws, as
 * `useLayer` does, is first drawn in its place. A trigger no longer in the page is told to
 * `onTriggerGone`, once, and the popup stays where it was. `onPlaced` is told once, when it is
 * first in its place, its styles set: what it holds can then be measured (a list scrolled to an
 * option).
 */
export function placeAgainst(
  trigger: HTMLElement,
  popup: HTMLElement,
  placement: Placement,
  onTriggerGone: () => void,
  onPlaced?: () => void,
): () => void {
  let isPlaced = true;
  let isToldPlaced = false;
  let isToldGone = false;
  const position = POSITION_OF[placement.anchoring ?? Anchoring.Window];
  const room = placement.roomFromTheEdge ?? ROOM_FROM_THE_EDGE;
  popup.style.position = position;
  popup.style.left = "0px";
  popup.style.top = "0px";
  const place = (): void => {
    if (!trigger.isConnected) {
      // Told once: the page may move again before the owner has closed the popup.
      if (!isToldGone) {
        isToldGone = true;
        onTriggerGone();
      }
      return;
    }
    computePosition(trigger, popup, {
      strategy: position,
      placement: floatingPlacementOf(placement),
      middleware: [
        offset(placement.gap),
        flip({ padding: room }),
        shift({ padding: room }),
        size({
          padding: room,
          apply: ({ availableWidth, availableHeight, rects }) => {
            if (isPlaced) {
              popup.style.setProperty(ANCHOR_WIDTH, `${rects.reference.width}px`);
              popup.style.setProperty(AVAILABLE_WIDTH, `${availableWidth}px`);
              popup.style.setProperty(AVAILABLE_HEIGHT, `${availableHeight}px`);
            }
          },
        }),
      ],
    }).then(
      ({ x, y, placement: found }) => {
        if (!isPlaced) {
          return;
        }
        // Moved by a transform from the corner of the window, on whole pixels of the screen, so
        // that the popup is drawn sharp wherever its trigger is, as the library drew it.
        const ratio = popup.ownerDocument.defaultView?.devicePixelRatio ?? 1;
        const onThePixels = (length: number): number => Math.round(length * ratio) / ratio;
        popup.style.transform = `translate(${onThePixels(x)}px, ${onThePixels(y)}px)`;
        popup.dataset["side"] = sideOf(found);
        if (!isToldPlaced) {
          isToldPlaced = true;
          onPlaced?.();
        }
      },
      () => undefined,
    );
  };
  const stop = autoUpdate(trigger, popup, place);
  return () => {
    isPlaced = false;
    stop();
    for (const style of PLACED_STYLES) {
      popup.style.removeProperty(style);
    }
    popup.removeAttribute("data-side");
  };
}

/** Where the focus goes back when a popup closes: an element, or nowhere. */
export type FocusReturn = () => HTMLElement | false;

/**
 * Holds the focus inside a modal popup until the function given back is called: Tab and Shift
 * Tab go round what it holds, and the siblings of the popup and of each of its ancestors are
 * hidden from assistive technology by `aria-hidden`, since Safari 13.1 has no `inert`. A press
 * outside goes through when `isPressOutsideLet`, and does nothing otherwise. Released, the focus
 * goes back where `focusReturn` says at that moment, unless the release is told not to give it
 * back, and every sibling is as it was, one hidden before still hidden. The focus goes first to
 * `initialFocus`, or to the first element of the popup that takes it, or to the popup itself,
 * which then needs `tabindex="-1"`. It goes there at once, as the popup is held: focus-trap would
 * otherwise wait a task, during which the keys pressed right after the opening went to what
 * opened it and were lost (an arrow in the palette). A modal popup opens on a click or from the
 * menu of the application: the key that clicked was pressed before, so what takes the focus at
 * once gets at most its release, which nothing acts on.
 */
export function holdFocus(
  popup: HTMLElement,
  {
    initialFocus,
    focusReturn,
    isPressOutsideLet,
  }: {
    readonly initialFocus: HTMLElement | undefined;
    readonly focusReturn: FocusReturn;
    readonly isPressOutsideLet: boolean;
  },
): (givesTheFocusBack: boolean) => void {
  const trap = createFocusTrap(popup, {
    isolateSubtrees: "aria-hidden",
    initialFocus,
    delayInitialFocus: false,
    fallbackFocus: popup,
    // Escape is reported by the layer, to the owner, who closes the popup.
    escapeDeactivates: false,
    allowOutsideClick: isPressOutsideLet,
    returnFocusOnDeactivate: true,
    setReturnFocus: focusReturn,
  });
  trap.activate();
  return (givesTheFocusBack) => {
    trap.deactivate({ returnFocus: givesTheFocusBack });
  };
}

/**
 * What takes the focus in a popup that opens: the element its owner names, or its first control,
 * or what of it takes the focus without being reached by Tab (the popup itself, `tabindex="-1"`).
 */
function firstFocusIn(popup: HTMLElement, initialFocus: HTMLElement | undefined): FocusableElement {
  return initialFocus ?? tabbable(popup)[0] ?? focusable(popup)[0] ?? popup;
}

export type Dismissal = {
  /** Escape, pressed while this layer is the topmost and nothing inside took it. */
  readonly onEscape?: (() => void) | undefined;
  /**
   * A press of the pointer on neither the popup, nor its trigger (which opens and closes it
   * itself), nor a layer opened after it.
   */
  readonly onPressOutside?: (() => void) | undefined;
  /**
   * The focus moved, inside the page, to what is neither the popup, nor its trigger, nor a layer
   * opened after it: Tab out of a popover. The focus leaving the page (for another window) is not
   * told.
   */
  readonly onFocusOutside?: (() => void) | undefined;
  /** The trigger of a placed popup is no longer in the page. */
  readonly onTriggerGone?: (() => void) | undefined;
};

type OpenLayer = {
  readonly trigger: HTMLElement;
  readonly popup: HTMLElement;
  readonly isModal: boolean;
};

/** The layers open on the page, in the order they opened: the last is the topmost. */
const OPEN_LAYERS: OpenLayer[] = [];

/**
 * Whether a modal layer opened after this one is open: a press beside it is its own, which it
 * refuses, and never a press outside this one (a dialog opened from a popover).
 */
function isUnderAModalLayer(layer: OpenLayer): boolean {
  return OPEN_LAYERS.slice(OPEN_LAYERS.indexOf(layer) + 1).some(({ isModal }) => isModal);
}

/** Whether the node is in the trigger of the layer, its popup or a layer opened after it. */
function isInside(layer: OpenLayer, node: Node): boolean {
  const from = OPEN_LAYERS.indexOf(layer);
  return (
    layer.trigger.contains(node) ||
    OPEN_LAYERS.slice(Math.max(from, 0)).some(({ popup }) => popup.contains(node))
  );
}

/**
 * The events a press of the pointer is read from on a page: `pointerdown`, or, in a WebKit without
 * pointer events (Safari before 13, the WebKit of High Sierra), the press of the mouse and the
 * touch that begins, which it sends in their place.
 */
export function pressEventsOf(
  view: Window | null,
): readonly ("pointerdown" | "mousedown" | "touchstart")[] {
  return hasPointerEvents(view) ? ["pointerdown"] : ["mousedown", "touchstart"];
}

type Opened = {
  /** Whether the last press outside landed on what takes the focus, which then keeps it. */
  readonly wasPressedOnAControl: () => boolean;
  /** Whether the last press outside landed on what does not take the focus. */
  readonly wasPressedOnNothing: () => boolean;
  readonly close: () => void;
};

/**
 * Puts the layer on the top of the stack of the open layers and reports, until it is closed,
 * Escape, a press outside and the focus moved outside, each to the handler given and only when one
 * is given; a press while a modal layer opened after this one is open is that layer's. Escape is
 * read as it bubbles to the document, so that what has the focus inside takes it first (an inline
 * field reverts what was typed), and is left alone when it was taken (`defaultPrevented`), while
 * a text is being composed, or when a layer opened after this one is open. The composition is read
 * from its own events, not from `isComposing`, which WebKit gets wrong: it sends the key that ends
 * a composition after `compositionend`, so the end is taken one task late.
 */
function openLayer(
  layer: OpenLayer,
  { onEscape, onPressOutside, onFocusOutside }: Dismissal,
): Opened {
  const document = layer.popup.ownerDocument;
  let wasPressedOnAControl = false;
  let wasPressedOnNothing = false;
  let isComposing = false;
  OPEN_LAYERS.push(layer);
  const onCompositionStart = (): void => {
    isComposing = true;
  };
  const onCompositionEnd = (): void => {
    setTimeout(() => {
      isComposing = false;
    }, 0);
  };
  const onKey = (event: KeyboardEvent): void => {
    if (
      event.key !== "Escape" ||
      event.defaultPrevented ||
      isComposing ||
      OPEN_LAYERS[OPEN_LAYERS.length - 1] !== layer ||
      onEscape === undefined
    ) {
      return;
    }
    event.preventDefault();
    onEscape();
  };
  const onPress = (event: Event): void => {
    const target = event.target;
    if (
      !(target instanceof Element) ||
      isInside(layer, target) ||
      isUnderAModalLayer(layer) ||
      onPressOutside === undefined
    ) {
      return;
    }
    wasPressedOnAControl = target.closest(TAKES_THE_FOCUS) !== null;
    wasPressedOnNothing = !wasPressedOnAControl;
    onPressOutside();
  };
  document.addEventListener("compositionstart", onCompositionStart, true);
  document.addEventListener("compositionend", onCompositionEnd, true);
  document.addEventListener("keydown", onKey);
  // Read as the focus arrives, not as it leaves: a focus that leaves the page arrives nowhere in it.
  const onFocus = (event: FocusEvent): void => {
    const target = event.target;
    if (target instanceof Node && !isInside(layer, target) && onFocusOutside !== undefined) {
      onFocusOutside();
    }
  };
  const pressEvents = pressEventsOf(document.defaultView);
  for (const press of pressEvents) {
    document.addEventListener(press, onPress, true);
  }
  document.addEventListener("focusin", onFocus, true);
  return {
    wasPressedOnAControl: () => wasPressedOnAControl,
    wasPressedOnNothing: () => wasPressedOnNothing,
    close: () => {
      document.removeEventListener("compositionstart", onCompositionStart, true);
      document.removeEventListener("compositionend", onCompositionEnd, true);
      document.removeEventListener("keydown", onKey);
      for (const press of pressEvents) {
        document.removeEventListener(press, onPress, true);
      }
      document.removeEventListener("focusin", onFocus, true);
      const at = OPEN_LAYERS.indexOf(layer);
      if (at !== -1) {
        OPEN_LAYERS.splice(at, 1);
      }
    },
  };
}

/** Whether the focus is where closing a popup that is not modal may take it back from. */
function isFocusLeftWith(popup: HTMLElement): boolean {
  const active = popup.ownerDocument.activeElement;
  return active === null || active === popup.ownerDocument.body || popup.contains(active);
}

export type LayerOptions = Dismissal & {
  /** Whether the popup is open: what follows applies while it is, and is undone when it closes. */
  readonly isOpen: boolean;
  /** Where the popup is placed against its trigger; a popup without one is placed by its styles. */
  readonly placement?: Placement | undefined;
  /**
   * A modal popup holds the focus, hides the rest of the page from assistive technology and keeps
   * it from scrolling.
   */
  readonly isModal?: boolean | undefined;
  /**
   * Whether the focus moves into a popup that is not modal when it opens, as into a modal one,
   * once it is in its place: a popover does, a menu and a select move it themselves.
   */
  readonly isFocusMovedIn?: boolean | undefined;
  /** What takes the focus when the popup opens, rather than its first control. */
  readonly initialFocus?: RefObject<HTMLElement | null> | undefined;
  /** Where the focus goes back when the popup closes after its trigger left the page. */
  readonly focusFallback?: RefObject<HTMLElement | null> | undefined;
  /** The popup is first in its place against its trigger, once per opening. */
  readonly onPlaced?: (() => void) | undefined;
};

export type Layer = {
  /** The ref of the trigger: the element that opens the popup and takes the focus back. */
  readonly trigger: RefCallback<HTMLElement>;
  /** The ref of the popup, rendered while it is open. */
  readonly popup: RefCallback<HTMLElement>;
};

/**
 * What every popup of `packages/ui` shares while it is open (see the top of this file): placed
 * against its trigger before it is first drawn, the focus held inside it and the page kept from
 * scrolling when it is modal, the focus moved into it when its owner asks, Escape,
 * a press outside and a trigger gone reported to its owner, who closes it. Closed, the focus goes
 * back to the trigger, or to `focusFallback` once the trigger left the page, unless a press
 * outside gave it to a control; a popup that is not modal gives it back only from inside itself
 * or from the body, never taking it from where the person put it. The trigger and the popup are
 * given through the refs answered, so that a popup rendered after it was opened is still held.
 */
export function useLayer({
  isOpen,
  placement,
  isModal = false,
  isFocusMovedIn = false,
  initialFocus,
  focusFallback,
  onEscape,
  onPressOutside,
  onFocusOutside,
  onTriggerGone,
  onPlaced,
}: LayerOptions): Layer {
  const [trigger, setTrigger] = useState<HTMLElement | null>(null);
  const [popup, setPopup] = useState<HTMLElement | null>(null);
  const reportEscape = useEffectEvent(() => onEscape?.());
  const reportPressOutside = useEffectEvent(() => onPressOutside?.());
  const reportTriggerGone = useEffectEvent(() => onTriggerGone?.());
  const reportPlaced = useEffectEvent(() => onPlaced?.());
  const reportFocusOutside = useEffectEvent(() => onFocusOutside?.());
  const hasEscape = onEscape !== undefined;
  const hasPressOutside = onPressOutside !== undefined;
  const hasFocusOutside = onFocusOutside !== undefined;
  const side = placement?.side;
  const align = placement?.align;
  const gap = placement?.gap;
  const anchoring = placement?.anchoring;
  const roomFromTheEdge = placement?.roomFromTheEdge;
  useLayoutEffect(() => {
    if (!isOpen || trigger === null || popup === null) {
      return undefined;
    }
    const focusReturn: FocusReturn = () => {
      if (trigger.isConnected) {
        return trigger;
      }
      const fallback = focusFallback?.current;
      return fallback?.isConnected === true ? fallback : false;
    };
    const opened = openLayer(
      { trigger, popup, isModal },
      {
        onEscape: hasEscape ? reportEscape : undefined,
        onPressOutside: hasPressOutside ? reportPressOutside : undefined,
        onFocusOutside: hasFocusOutside ? reportFocusOutside : undefined,
      },
    );
    // A popup that is not modal takes the focus once it is in its place, not before: a popup
    // placed from the page still sits at its corner until then, where the focus would scroll the
    // page (Safari 13.1 has no `preventScroll`). One without a placement takes it at once.
    const isFocusToMove = !isModal && isFocusMovedIn;
    const moveFocusIn = (): void => {
      firstFocusIn(popup, initialFocus?.current ?? undefined).focus();
    };
    const whenPlaced = (): void => {
      if (isFocusToMove) {
        moveFocusIn();
      }
      reportPlaced();
    };
    const unplace =
      side === undefined || align === undefined || gap === undefined
        ? undefined
        : placeAgainst(
            trigger,
            popup,
            { side, align, gap, anchoring, roomFromTheEdge },
            reportTriggerGone,
            whenPlaced,
          );
    const release = isModal
      ? holdFocus(popup, {
          initialFocus: initialFocus?.current ?? undefined,
          focusReturn,
          isPressOutsideLet: hasPressOutside,
        })
      : undefined;
    const releaseScroll = isModal
      ? holdScroll<HTMLElement>(popup.ownerDocument, scrollingColumnsOf(popup.ownerDocument))
      : undefined;
    if (isFocusToMove && unplace === undefined) {
      moveFocusIn();
    }
    return () => {
      releaseScroll?.();
      if (release === undefined) {
        // A press outside closes the popup before it gives the focus to what it landed on, which
        // so keeps it. Once the commit is done: React puts the focus back where it was before it,
        // after the cleanups of the layout effects.
        const target = isFocusLeftWith(popup) ? focusReturn() : false;
        if (target !== false && opened.wasPressedOnNothing()) {
          // A press on nothing goes on to take the focus to the body as the button goes down,
          // after the close: the focus is given back once the press is done with it, and not
          // before, which the press would take away again.
          setTimeout(() => {
            if (isFocusLeftWith(popup)) {
              target.focus();
            }
          }, 0);
        } else if (target !== false) {
          queueMicrotask(() => target.focus());
        }
      } else {
        // A modal popup let the press through: its trap would take the focus back from a control.
        release(!opened.wasPressedOnAControl());
      }
      unplace?.();
      opened.close();
    };
  }, [
    isOpen,
    trigger,
    popup,
    side,
    align,
    gap,
    anchoring,
    roomFromTheEdge,
    isModal,
    isFocusMovedIn,
    initialFocus,
    focusFallback,
    hasEscape,
    hasPressOutside,
    hasFocusOutside,
  ]);
  return {
    // A trigger that leaves the page is kept: the layer reads that it is gone (`isConnected`).
    trigger: useCallback((element: HTMLElement | null) => {
      if (element !== null) {
        setTrigger(element);
      }
    }, []),
    popup: useCallback((element: HTMLElement | null) => setPopup(element), []),
  };
}
