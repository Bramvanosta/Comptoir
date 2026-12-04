import type { Locator, Page } from "@playwright/test";
import { expect } from "./harness/testing/focus-ring.ts";
import { openView, test } from "./harness/testing/gallery.ts";

// The time the page starts at, an example.
const START = new Date("2026-12-01T10:00:00Z");
const AN_HOUR = 3_600_000;
// Ahead of the time of the page when the test stops it: the page goes on while the test reads it.
const AHEAD = 60_000;

type Shown = {
  readonly told: Locator;
  readonly message: Locator;
  readonly action: Locator;
  readonly removal: Locator;
};

/**
 * Opens the removal of the fixture with the time of its page in the hands of the test, stopped, and
 * shows its banner: its time passes only when the test runs it. The clock the banner is given reads
 * the time of the page.
 */
async function showTheBanner(page: Page): Promise<Shown> {
  await page.clock.install({ time: START });
  const shown = await openView(page, { component: "banner", state: "told" });
  // The page has loaded with its time flowing; it stops a minute later, before the banner shows.
  const now = await page.evaluate(() => Date.now());
  await page.clock.pauseAt(now + AHEAD);
  const removal = shown.getByRole("button", { name: "Supprimer la tarte au citron" });
  await removal.click();
  const message = shown.getByText("Tarte au citron supprimée.");
  await expect(message).toBeVisible();
  return {
    told: shown.locator("output"),
    message,
    action: shown.getByRole("button", { name: "Annuler" }),
    removal,
  };
}

test("CPT-05.4 AC4: the region of a banner is in the accessibility tree before it is filled", async ({
  page,
}) => {
  const shown = await openView(page, { component: "banner", state: "told" });
  // Watches the page from before the removal, and tells how the region was when it arrived.
  const arrived = page.evaluate(
    () =>
      new Promise<{ children: number; display: string; visibility: string }>((resolve) => {
        const watch = new MutationObserver(() => {
          const region = document.querySelector("[role=status]");
          if (region !== null) {
            watch.disconnect();
            const style = getComputedStyle(region);
            resolve({
              children: region.childElementCount,
              display: style.display,
              visibility: style.visibility,
            });
          }
        });
        watch.observe(document.body, { childList: true, subtree: true });
      }),
  );
  await shown.getByRole("button", { name: "Supprimer la tarte au citron" }).click();
  const region = await arrived;
  expect(region.children).toBe(0);
  expect(region.display).not.toBe("none");
  expect(region.visibility).toBe("visible");
});

test("CPT-25.5 AC3: an undo banner keeps no time: it stays an hour, until its action is pressed, and tells its owner it acted, once", async ({
  page,
}) => {
  const { told, message, action } = await showTheBanner(page);

  await page.clock.runFor(AN_HOUR);
  await expect(message).toBeVisible();
  await expect(told).toHaveText("");

  await action.click();
  await expect(message).toBeHidden();
  await expect(told).toHaveText("acted");
  await page.clock.runFor(AN_HOUR);
  await expect(told).toHaveText("acted");
});

test("CPT-25.5 AC3: an undo banner stays until it is closed, and tells its owner it was dismissed, once", async ({
  page,
}) => {
  const { told, message, action } = await showTheBanner(page);

  await page.clock.runFor(AN_HOUR);
  await expect(message).toBeVisible();
  await expect(action).toBeVisible();
  await expect(told).toHaveText("");

  await page.getByRole("button", { name: "Fermer" }).click();
  await expect(message).toBeHidden();
  await expect(told).toHaveText("dismissed");
  await page.clock.runFor(AN_HOUR);
  await expect(told).toHaveText("dismissed");
});

test("CPT-05.4 AC4: a banner that closes while it holds the focus tells its owner, which moves the focus", async ({
  page,
}) => {
  const { told, action, removal } = await showTheBanner(page);

  await action.focus();
  await page.keyboard.press("Enter");
  await expect(told).toHaveText("acted");
  await expect(removal).toBeFocused();

  // Shown again and closed from its close button with the keyboard: the same.
  await removal.click();
  await page.getByRole("button", { name: "Fermer" }).focus();
  await page.keyboard.press("Enter");
  await expect(told).toHaveText("acted dismissed");
  await expect(removal).toBeFocused();
});

test("CPT-05.4 AC4: a banner replaced by the next one tells nothing", async ({ page }) => {
  const { told, message, removal } = await showTheBanner(page);

  // The next removal replaces the banner with its own: the first closes without its owner told.
  await removal.click();
  await expect(message).toBeVisible();
  await page.clock.runFor(AN_HOUR);
  await expect(told).toHaveText("");
});
