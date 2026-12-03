/**
 * The place, from 1, a row of an ordered list let go at a height of the window goes to: after
 * every other row whose middle is above that height. The rows are the list's own items.
 */
export function placeAtHeight(list: HTMLElement | null, dragged: number, clientY: number): number {
  const rows = [...(list?.querySelectorAll(":scope > li") ?? [])];
  const above = rows.filter((row, index) => {
    const { top, height } = row.getBoundingClientRect();
    return index !== dragged && top + height / 2 < clientY;
  });
  return above.length + 1;
}
