import type { Locator, Page } from "@playwright/test";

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

/**
 * What scrolls beyond the columns of the frame, each by its class: the window, which never
 * scrolls, and a box that holds an inspector beside the content, whose bar along the edge of the
 * window would be a second one beside the inspector's (acceptance of 0.3.0-rc.2, CPT-32). The
 * columns are the main column of a screen without an inspector, the content and the inspector.
 */
export async function scrollingBeyondTheColumns(page: Page): Promise<readonly string[]> {
  return await page.evaluate(() => {
    const root = document.scrollingElement ?? document.documentElement;
    const scrolls = (element: Element) => {
      const overflow = getComputedStyle(element).overflowY;
      return (
        (overflow === "auto" || overflow === "scroll") &&
        element.scrollHeight > element.clientHeight
      );
    };
    const holders = [...document.body.querySelectorAll(":scope *")].filter(
      (element) => scrolls(element) && element.querySelector(".ui-inspector") !== null,
    );
    return [
      ...(root.scrollHeight > root.clientHeight ? ["the window"] : []),
      ...holders.map((element) => element.className),
    ];
  });
}
