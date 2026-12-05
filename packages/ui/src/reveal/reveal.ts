/**
 * Scrolls the list just enough for the option to be seen whole, measured as drawn: inside the
 * border of the list, rounded out to the whole pixels a scroll moves by. Never `scrollIntoView`,
 * whose options Safari 13.1 does not read, scrolling the page with the list.
 */
export function revealInList(
  list: HTMLElement | null,
  option: HTMLElement | null | undefined,
): void {
  if (list === null || option === null || option === undefined) {
    return;
  }
  const top = list.getBoundingClientRect().top + list.clientTop;
  const bottom = top + list.clientHeight;
  const drawn = option.getBoundingClientRect();
  if (drawn.top < top) {
    list.scrollTop -= Math.ceil(top - drawn.top);
  } else if (drawn.bottom > bottom) {
    list.scrollTop += Math.ceil(drawn.bottom - bottom);
  }
}

/** A length of the page's scroll padding, in pixels, `auto` and none being nothing. */
function paddingOf(style: CSSStyleDeclaration, side: "top" | "bottom"): number {
  const length = Number.parseFloat(style.getPropertyValue(`scroll-padding-${side}`));
  return Number.isNaN(length) ? 0 : length;
}

/** The element that scrolls `element`: its nearest ancestor that scrolls on its own, if any. */
function scrollerOf(element: HTMLElement, window: Window): HTMLElement | undefined {
  for (let above = element.parentElement; above !== null; above = above.parentElement) {
    if (above === element.ownerDocument.documentElement || above === element.ownerDocument.body) {
      return undefined;
    }
    const overflow = window.getComputedStyle(above).overflowY;
    if ((overflow === "auto" || overflow === "scroll") && above.scrollHeight > above.clientHeight) {
      return above;
    }
  }
  return undefined;
}

/**
 * Scrolls what scrolls the element just enough for it to be seen whole between what is kept clear
 * at its top and its foot (its `scroll-padding`), rounded out to whole pixels: the column of the
 * frame that scrolls on its own, else the window, as `scrollIntoView` with `block: "nearest"`
 * would scroll it, which Safari 13.1 does not read.
 */
export function revealInWindow(element: HTMLElement | null | undefined): void {
  if (element === null || element === undefined) {
    return;
  }
  const page = element.ownerDocument;
  const window = page.defaultView;
  if (window === null) {
    return;
  }
  const scroller = scrollerOf(element, window);
  const kept = scroller ?? page.documentElement;
  const style = window.getComputedStyle(kept);
  const edge =
    scroller === undefined ? 0 : scroller.getBoundingClientRect().top + scroller.clientTop;
  const top = edge + paddingOf(style, "top");
  const bottom = edge + kept.clientHeight - paddingOf(style, "bottom");
  const drawn = element.getBoundingClientRect();
  const by =
    drawn.top < top
      ? -Math.ceil(top - drawn.top)
      : drawn.bottom > bottom
        ? Math.ceil(drawn.bottom - bottom)
        : 0;
  if (by === 0) {
    return;
  }
  if (scroller === undefined) {
    window.scrollBy(0, by);
  } else {
    scroller.scrollTop += by;
  }
}
