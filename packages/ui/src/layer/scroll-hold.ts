/** What of an element the hold of the scroll reads and writes: its inline style. */
export type StyledElement = {
  readonly clientWidth: number;
  readonly style: { overflow: string; paddingRight: string };
  getAttribute(name: string): string | null;
  removeAttribute(name: string): void;
};

/** What of a document the hold of the scroll reads and writes: its root, its body, its window. */
export type ScrolledDocument<Element extends StyledElement> = {
  readonly documentElement: Element;
  readonly body: Element;
  readonly defaultView: {
    readonly innerWidth: number;
    getComputedStyle(element: Element): { readonly paddingRight: string };
  } | null;
};

/** How many modal popups keep the page from scrolling, and what gives it back its scroll. */
const SCROLL_HOLD: { holders: number; release: (() => void) | undefined } = {
  holders: 0,
  release: undefined,
};

/**
 * Keeps the page behind a modal popup from scrolling, by the wheel, a finger or the keyboard,
 * until every popup that asked has called the function given back: the root of the document
 * hides what overflows, so the window no longer scrolls, and a scrollbar drawn in the window
 * (macOS set to always show them) is made up for by as much room at the end of the body, so that
 * nothing moves. Released by the last, the root and the body are as they were, a `style`
 * attribute that was not there removed. Safari 13.1 has neither `scrollbar-gutter` nor
 * `overscroll-behavior`.
 */
export function holdScroll<Element extends StyledElement>(
  document: ScrolledDocument<Element>,
): () => void {
  SCROLL_HOLD.holders += 1;
  if (SCROLL_HOLD.holders === 1) {
    const root = document.documentElement;
    const body = document.body;
    const scrollbar = (document.defaultView?.innerWidth ?? root.clientWidth) - root.clientWidth;
    const room = Number.parseFloat(
      document.defaultView?.getComputedStyle(body).paddingRight ?? "0",
    );
    const was = { overflow: root.style.overflow, paddingRight: body.style.paddingRight };
    root.style.overflow = "hidden";
    if (scrollbar > 0) {
      body.style.paddingRight = `${(Number.isNaN(room) ? 0 : room) + scrollbar}px`;
    }
    SCROLL_HOLD.release = () => {
      root.style.overflow = was.overflow;
      body.style.paddingRight = was.paddingRight;
      for (const element of [root, body]) {
        if (element.getAttribute("style") === "") {
          element.removeAttribute("style");
        }
      }
    };
  }
  let isReleased = false;
  return () => {
    if (isReleased) {
      return;
    }
    isReleased = true;
    SCROLL_HOLD.holders -= 1;
    if (SCROLL_HOLD.holders === 0) {
      SCROLL_HOLD.release?.();
      SCROLL_HOLD.release = undefined;
    }
  };
}
