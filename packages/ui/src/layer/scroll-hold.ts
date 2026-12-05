/** What of an element the hold of the scroll reads and writes: its inline style. */
export type StyledElement = {
  readonly clientWidth: number;
  readonly offsetWidth: number;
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
 * Hides what `scrolled` overflows, so that it no longer scrolls, and makes up for a scrollbar
 * drawn in it, `scrollbar` pixels wide, by as much room at the end of `padded`, so that nothing
 * moves. Gives back what restores both, a `style` attribute that was not there removed.
 */
function held<Element extends StyledElement>(
  document: ScrolledDocument<Element>,
  scrolled: Element,
  padded: Element,
  scrollbar: number,
): () => void {
  const room = Number.parseFloat(
    document.defaultView?.getComputedStyle(padded).paddingRight ?? "0",
  );
  const was = { overflow: scrolled.style.overflow, paddingRight: padded.style.paddingRight };
  scrolled.style.overflow = "hidden";
  if (scrollbar > 0) {
    padded.style.paddingRight = `${(Number.isNaN(room) ? 0 : room) + scrollbar}px`;
  }
  return () => {
    scrolled.style.overflow = was.overflow;
    padded.style.paddingRight = was.paddingRight;
    for (const element of [scrolled, padded]) {
      if (element.getAttribute("style") === "") {
        element.removeAttribute("style");
      }
    }
  };
}

/**
 * Keeps the page behind a modal popup from scrolling, by the wheel, a finger or the keyboard,
 * until every popup that asked has called the function given back: the root of the document
 * hides what overflows, so the window no longer scrolls, and so does each column given that
 * scrolls on its own (the main column of the frame); a scrollbar drawn in the window or in a
 * column (macOS set to always show them) is made up for by as much room at the end of the body or
 * of the column, so that nothing moves. Released by the last, each is as it was, a `style`
 * attribute that was not there removed. Safari 13.1 has neither `scrollbar-gutter` nor
 * `overscroll-behavior`.
 */
export function holdScroll<Element extends StyledElement>(
  document: ScrolledDocument<Element>,
  columns: readonly Element[] = [],
): () => void {
  SCROLL_HOLD.holders += 1;
  if (SCROLL_HOLD.holders === 1) {
    const root = document.documentElement;
    const scrollbar = (document.defaultView?.innerWidth ?? root.clientWidth) - root.clientWidth;
    const releases = [
      held(document, root, document.body, scrollbar),
      ...columns.map((column) =>
        held(document, column, column, column.offsetWidth - column.clientWidth),
      ),
    ];
    SCROLL_HOLD.release = () => {
      for (const release of releases) {
        release();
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
