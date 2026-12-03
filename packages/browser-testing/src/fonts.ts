import type { Page } from "@playwright/test";

/**
 * Waits for every face the page declares, whether a text already uses it or not: a text drawn
 * before its font arrives would be measured, checked and kept in another font.
 */
export async function waitForFonts(page: Page): Promise<void> {
  await page.evaluate(async () => {
    await Promise.all([...document.fonts].map((face) => face.load()));
  });
}
