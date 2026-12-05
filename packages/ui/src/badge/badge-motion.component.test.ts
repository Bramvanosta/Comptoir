import type { Locator, Page } from "@playwright/test";
import { expect } from "../harness/testing/focus-ring.ts";
import { openView, test } from "../harness/testing/gallery.ts";

const BADGE_MOTION = { component: "badge", state: "motion" } as const;

/** The running animations of the parts of an icon, by their name. */
function animationsOf(icon: Locator): Promise<readonly string[]> {
  return icon.evaluate((svg) =>
    svg
      .getAnimations({ subtree: true })
      .filter((animation) => animation.playState === "running")
      .map((animation) => (animation instanceof CSSAnimation ? animation.animationName : "")),
  );
}

/** The transform of each part of an icon, as the page draws it now. */
function transformsOf(icon: Locator): Promise<readonly string[]> {
  return icon.evaluate((svg) => [...svg.children].map((part) => getComputedStyle(part).transform));
}

async function hoverTheBadge(page: Page): Promise<Locator> {
  const shown = await openView(page, BADGE_MOTION);
  const icon = shown.locator(".ui-badge svg");
  await shown.getByText("Batteur").hover();
  await expect.poll(() => transformsOf(icon)).toEqual(["none", "none", "none", "none", "none"]);
  await shown.locator(".ui-badge").hover();
  return icon;
}

test("CPT-25.2 AC2: a badge hovered plays the motion of its icon once, which stops where it started", async ({
  page,
}) => {
  const icon = await hoverTheBadge(page);

  await expect
    .poll(() => animationsOf(icon))
    .toEqual(expect.arrayContaining(["icon-m-buzz", "icon-m-beat", "icon-m-beat-late"]));
  // Once played, the motion does not start again while the pointer stays.
  await expect.poll(() => animationsOf(icon), { timeout: 5_000 }).toEqual([]);
  expect(await transformsOf(icon)).toEqual(["none", "none", "none", "none", "none"]);
});

test("CPT-25.2 AC3: with reduced motion asked by the system, a badge hovered plays no motion", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  const icon = await hoverTheBadge(page);

  // Long enough for the first frames of a motion that would have started.
  await page.waitForTimeout(200);
  expect(await animationsOf(icon)).toEqual([]);
});
