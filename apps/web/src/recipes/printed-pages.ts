/**
 * The pages of a printed sheet (CPT-07.7). A browser that prints a page breaks it where the paper
 * ends, and WebKit, the engine of the window on macOS, repeats on the next page neither the head
 * of a table nor an element fixed in print: the sheet is laid out in pages of its own, each with
 * the title at its top and the foot at its bottom. What goes on each page is a matter of heights
 * the browser alone knows, measured on the page as drawn: the units of the two columns, the
 * quantities and the method, and the room each page leaves them.
 */

/** What the pages are made from, in pixels: the room of the columns on the first page, which
 * holds the head and the facts, and on each next one, which holds a band of the title; the height
 * of each unit of each column, in its order. */
export type Paging = {
  readonly firstRoom: number;
  readonly nextRoom: number;
  readonly left: readonly number[];
  readonly right: readonly number[];
};

/** A page: the units of each column it holds, by their places in the column. */
export type PrintedPage = {
  readonly left: readonly number[];
  readonly right: readonly number[];
};

/**
 * The pages of the units, each column filled in its order as far as the room of the page goes;
 * a unit taller than a whole page still takes a page of its own, so that the pages always end.
 * There is always a first page, if only for the head.
 */
export function pagesOf(paging: Paging): PrintedPage[] {
  const pages: PrintedPage[] = [];
  let left = 0;
  let right = 0;
  while (pages.length === 0 || left < paging.left.length || right < paging.right.length) {
    const room = pages.length === 0 ? paging.firstRoom : paging.nextRoom;
    const onTheLeft = unitsThatFit(paging.left, left, room);
    const onTheRight = unitsThatFit(paging.right, right, room);
    pages.push({ left: onTheLeft, right: onTheRight });
    left += onTheLeft.length;
    right += onTheRight.length;
  }
  return pages;
}

/** The places of the units from the first given that fit the room, at least one if any is left. */
function unitsThatFit(heights: readonly number[], first: number, room: number): number[] {
  const taken: number[] = [];
  let used = 0;
  for (let place = first; place < heights.length; place += 1) {
    const height = heights[place] ?? 0;
    if (taken.length > 0 && used + height > room) {
      break;
    }
    taken.push(place);
    used += height;
  }
  return taken;
}
