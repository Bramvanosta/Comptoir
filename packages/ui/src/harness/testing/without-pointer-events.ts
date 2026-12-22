import type { Page } from "@playwright/test";

/**
 * Makes the page as the WebKit of High Sierra, that of Safari 11.1, which has no pointer events:
 * no `PointerEvent`, and none of its events reaches the page, a press, a move and a release being
 * only those of the mouse. Called before the page opens.
 */
export async function withoutPointerEvents(page: Page): Promise<void> {
  await page.addInitScript(() => {
    Reflect.deleteProperty(window, "PointerEvent");
    for (const type of [
      "pointerdown",
      "pointerup",
      "pointermove",
      "pointerover",
      "pointerout",
      "pointerenter",
      "pointerleave",
      "pointercancel",
    ]) {
      window.addEventListener(type, (event) => event.stopImmediatePropagation(), true);
    }
  });
}
