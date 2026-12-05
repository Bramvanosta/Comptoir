import type { Locator } from "@playwright/test";

/** Where an element is drawn, or a failure naming it when it is not drawn. */
export async function boxOf(located: Locator): Promise<{
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}> {
  const box = await located.boundingBox();
  if (box === null) {
    throw new Error(`${located} is not drawn`);
  }
  return box;
}

/** The room between the right edge of `before` and the left edge of `after`, in pixels. */
export async function roomAcross(before: Locator, after: Locator): Promise<number> {
  const [first, second] = await Promise.all([boxOf(before), boxOf(after)]);
  return Math.round(second.x - (first.x + first.width));
}

/** The room between the bottom edge of `above` and the top edge of `below`, in pixels. */
export async function roomDown(above: Locator, below: Locator): Promise<number> {
  const [first, second] = await Promise.all([boxOf(above), boxOf(below)]);
  return Math.round(second.y - (first.y + first.height));
}
