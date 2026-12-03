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

/**
 * Scrolls the window just enough for the element to be seen whole between what the page keeps
 * clear at its top and its foot (the `scroll-padding` of its root: the bar of the navigation on a
 * phone), rounded out to whole pixels; the window as `scrollIntoView` with `block: "nearest"`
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
  const style = window.getComputedStyle(page.documentElement);
  const top = paddingOf(style, "top");
  const bottom = page.documentElement.clientHeight - paddingOf(style, "bottom");
  const drawn = element.getBoundingClientRect();
  if (drawn.top < top) {
    window.scrollBy(0, -Math.ceil(top - drawn.top));
  } else if (drawn.bottom > bottom) {
    window.scrollBy(0, Math.ceil(drawn.bottom - bottom));
  }
}
