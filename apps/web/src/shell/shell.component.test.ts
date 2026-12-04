import type { Page } from "@playwright/test";
import { answerCommand } from "../testing/command-answers.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { AreaFixturePath } from "../testing/stage/fixture-paths.ts";

// The stage adds a fixture screen of each area to the screens of the application, so the
// navigation shows every entry.
const ENTRIES = ["Recettes", "Achats", "Activité", "Réglages"];
// What a background without a colour of its own computes to.
const NO_BACKGROUND = "rgba(0, 0, 0, 0)";

const navigationOf = (page: Page) => page.getByRole("navigation", { name: "Navigation" });

test("CPT-05.1 AC1: a screen shows the name of the product and the entries whose screens exist, in the order Recettes, Achats, Activité, Réglages", async ({
  page,
}) => {
  await openScreen(page, { screen: Screen.Shell, state: "default" });

  const navigation = navigationOf(page);
  await expect(navigation.getByText("Comptoir", { exact: true })).toBeVisible();
  await expect(navigation.getByRole("link")).toHaveText(ENTRIES);
  await expect(page.getByRole("main")).toContainText("Exemple de recettes");
  await keepScreen(page);
});

test("CPT-05.1 AC2: on a screen of Purchasing, the entry Achats is marked as current, to the eye and to a screen reader", async ({
  page,
}) => {
  await openScreen(page, {
    screen: Screen.Shell,
    state: "purchasing",
    path: AreaFixturePath.Purchasing,
  });

  const navigation = navigationOf(page);
  const current = navigation.getByRole("link", { name: "Achats" });
  await expect(current).toHaveAttribute("aria-current", "page");
  await expect(navigation.locator("[aria-current]")).toHaveCount(1);
  const other = navigation.getByRole("link", { name: "Recettes" });
  await expect(other).toHaveCSS("background-color", NO_BACKGROUND);
  await expect(current).not.toHaveCSS("background-color", NO_BACKGROUND);
  const colourOf = (link: typeof current) => link.evaluate((at) => getComputedStyle(at).color);
  expect(await colourOf(current)).not.toBe(await colourOf(other));
});

test("CPT-05.1 AC2: a screen of no area marks no entry as current", async ({ page }) => {
  await openScreen(page, { screen: Screen.NotFound, state: "no-area" });

  await expect(navigationOf(page).getByRole("link")).toHaveText(ENTRIES);
  await expect(navigationOf(page).locator("[aria-current]")).toHaveCount(0);
});

test("a bare screen shows no navigation and its own single main", async ({ page }) => {
  await openScreen(page, { screen: Screen.Bare, state: "default" });

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Exemple d'écran sans cadre");
  await expect(page.getByRole("navigation")).toHaveCount(0);
  await expect(page.getByRole("main")).toHaveCount(1);
});

test("CPT-05.1 AC4: with the keyboard alone, the link to the content comes first, then the entries in their order", async ({
  page,
}) => {
  await openScreen(page, { screen: Screen.Shell, state: "keyboard" });

  await page.keyboard.press("Tab");
  await expect(page.getByRole("link", { name: "Aller au contenu" })).toBeFocused();
  for (const name of ENTRIES) {
    await page.keyboard.press("Tab");
    await expect(navigationOf(page).getByRole("link", { name })).toBeFocused();
  }
});

test("CPT-05.1 AC4: the link to the content shows once the keyboard reaches it, and takes the focus to the screen", async ({
  page,
}) => {
  await openScreen(page, { screen: Screen.Shell, state: "skip-to-content" });

  const skip = page.getByRole("link", { name: "Aller au contenu" });
  await expect(skip).toHaveCSS("clip-path", "inset(50%)");
  await page.keyboard.press("Tab");
  await expect(skip).toHaveCSS("clip-path", "none");
  await checkScreen(page);
  await page.keyboard.press("Enter");

  await expect(page.getByRole("main")).toBeFocused();
});

test("CPT-23.17 AC2: an entry shows its focus ring once the keys reach it, and none once pressed", async ({
  page,
}) => {
  await openScreen(page, { screen: Screen.Shell, state: "entry-ring" });
  const entry = (name: string) => navigationOf(page).getByRole("link", { name });

  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await expect(entry("Recettes")).toBeFocused();
  await expect(entry("Recettes")).toHaveCSS("outline-style", "solid");

  await entry("Achats").click();
  await expect(entry("Achats")).toBeFocused();
  await expect(entry("Achats")).toHaveCSS("outline-style", "none");
});

// The height of an example of a phone, under the width the test gives.
const PHONE_HEIGHT = 844;
// The padding of a screen on a phone in the mockup (`m1.html`, `.screen`), the token `--pad-phone`.
const PHONE_PADDING = 14;
// The smallest side of a control under a finger, the token `--touch-min`.
const TOUCH_MIN = 40;

for (const width of [760, 390]) {
  test(`CPT-05.1 AC3: at ${width} pixels wide, the navigation is a bar under the content, its entries in a row and each large enough for a finger`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: PHONE_HEIGHT });
    await openScreen(page, {
      screen: Screen.Shell,
      state: `phone-${width}`,
      path: AreaFixturePath.Activity,
    });

    const bar = await boxOf(navigationOf(page));
    expect(bar.y + bar.height).toBeLessThanOrEqual(PHONE_HEIGHT);
    expect(bar.y).toBeGreaterThan(PHONE_HEIGHT / 2);
    expect(bar.width).toBeGreaterThan(width / 2);
    await expect(navigationOf(page).getByText("Comptoir", { exact: true })).toBeHidden();
    for (const name of ENTRIES) {
      const entry = await boxOf(navigationOf(page).getByRole("link", { name }));
      expect(entry.y, name).toBeGreaterThanOrEqual(bar.y);
      expect(entry.y + entry.height, name).toBeLessThanOrEqual(bar.y + bar.height);
      expect(entry.width, name).toBeGreaterThanOrEqual(TOUCH_MIN);
      expect(entry.height, name).toBeGreaterThanOrEqual(TOUCH_MIN);
    }
  });

  test(`CPT-05.1 AC3: at ${width} pixels wide, the bar hides none of the content, scrolled to its end`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: PHONE_HEIGHT });
    await openScreen(page, {
      screen: Screen.Shell,
      state: `phone-end-${width}`,
      path: AreaFixturePath.Activity,
    });

    // As far as the window scrolls: the page is longer than the window.
    await page.mouse.wheel(0, PHONE_HEIGHT * 2);
    const scrolledToTheEnd = () =>
      page.evaluate(
        () =>
          window.scrollY > 0 &&
          window.scrollY + window.innerHeight >= document.documentElement.scrollHeight,
      );
    await expect.poll(scrolledToTheEnd).toBe(true);
    const last = page.getByRole("main").getByRole("listitem").last();
    await expect(last).toBeInViewport();
    const bar = await boxOf(navigationOf(page));
    const lastLine = await boxOf(last);
    expect(lastLine.y + lastLine.height).toBeLessThanOrEqual(bar.y);
  });
}

test("CPT-05.1 AC3: on a phone, a control the keyboard reaches behind the bar is scrolled above it (WCAG 2.4.11)", async ({
  page,
}) => {
  const width = 390;
  await page.setViewportSize({ width, height: PHONE_HEIGHT });
  await openScreen(page, {
    screen: Screen.Shell,
    state: "phone-focus",
    path: AreaFixturePath.Activity,
  });
  const bar = await boxOf(navigationOf(page));
  const controls = page.getByRole("main").getByRole("button");
  const bottoms = await controls.evaluateAll((all) =>
    all.map((control) => control.getBoundingClientRect().bottom),
  );
  const behind = bottoms.findIndex((bottom) => bottom > bar.y);
  expect(behind).toBeGreaterThan(0);
  await controls.nth(behind - 1).focus();

  await page.keyboard.press("Tab");

  const reached = controls.nth(behind);
  await expect(reached).toBeFocused();
  const box = await boxOf(reached);
  expect(box.y + box.height).toBeLessThanOrEqual(bar.y);
});

for (const width of [320, 390]) {
  test(`CPT-05.1 AC3: at ${width} pixels wide, each entry of the bar holds its text and the page does not scroll sideways`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: PHONE_HEIGHT });
    await openScreen(page, { screen: Screen.Shell, state: `phone-fit-${width}` });

    for (const name of ENTRIES) {
      const entry = navigationOf(page).getByRole("link", { name });
      const overflow = await entry.evaluate((link) => link.scrollWidth - link.clientWidth);
      expect(overflow, name).toBeLessThanOrEqual(0);
    }
    const sideways = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(sideways).toBeLessThanOrEqual(0);
  });
}

test("CPT-05.1 AC1: on a phone, while no screen of an area exists, there is no navigation", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: PHONE_HEIGHT });
  await openScreen(page, {
    screen: Screen.NotFound,
    state: "no-area",
    withoutScreensOfAreas: true,
  });

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Page introuvable");
  await expect(page.getByRole("navigation")).toHaveCount(0);
});

test("CPT-05.1 AC3: on a phone, the screen has the padding of the mockup's phone, 14 pixels", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: PHONE_HEIGHT });
  await openScreen(page, { screen: Screen.Shell, state: "phone-padding" });

  const title = await boxOf(page.getByRole("heading", { level: 1 }));
  expect(title.x).toBe(PHONE_PADDING);
  expect(title.y).toBe(PHONE_PADDING);
});

test("CPT-05.1 AC3: wider than 760 pixels, the navigation stays a band beside the content", async ({
  page,
}) => {
  await page.setViewportSize({ width: 761, height: PHONE_HEIGHT });
  await openScreen(page, { screen: Screen.Shell, state: "side-761" });

  const side = await boxOf(navigationOf(page));
  const content = await boxOf(page.getByRole("main"));
  expect(side.x + side.width).toBeLessThanOrEqual(content.x);
  await expect(navigationOf(page).getByText("Comptoir", { exact: true })).toBeVisible();
});

async function boxOf(
  located: ReturnType<Page["locator"]>,
): Promise<{ x: number; y: number; width: number; height: number }> {
  const box = await located.boundingBox();
  if (box === null) {
    throw new Error("The element is not shown.");
  }
  return box;
}

test("CPT-24.2 AC4: the entry Réglages opens the Réglages on their tab Assistant", async ({
  page,
}) => {
  answerCommand(page, {
    command: "readAssistantSettings",
    arguments: [],
    answer: { on: false, keyEnding: null },
  });
  await openScreen(page, { screen: Screen.Shell, state: "default" });

  await navigationOf(page).getByRole("link", { name: "Réglages" }).click();

  await expect(page).toHaveURL(/\/reglages$/);
  await expect(page.getByRole("tab", { name: "Assistant" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await checkScreen(page);
});

test("CPT-24.2 AC4: the event of Réglages… (⌘,) in the menu opens the Réglages", async ({
  page,
}) => {
  answerCommand(page, {
    command: "readAssistantSettings",
    arguments: [],
    answer: { on: false, keyEnding: null },
  });
  await openScreen(page, { screen: Screen.Shell, state: "default" });

  // What the desktop shell runs in the window when the item is chosen (src-tauri/src/desktop.rs).
  await page.evaluate(() => window.dispatchEvent(new CustomEvent("comptoir:open-settings")));

  await expect(page).toHaveURL(/\/reglages$/);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Réglages");
  await checkScreen(page);
});
