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

test("CPT-25.1 AC3: the text is in the system font, the titles in Bricolage Grotesque, and DM Sans is not loaded", async ({
  page,
}) => {
  await openScreen(page, { screen: Screen.Shell, state: "default" });

  const familyOf = (located: ReturnType<Page["locator"]>) =>
    located.evaluate((element) => getComputedStyle(element).fontFamily);
  expect(await familyOf(page.locator("body"))).toMatch(
    /^-apple-system, (?:BlinkMacSystemFont|"?system-ui"?),/u,
  );
  expect(await familyOf(page.getByRole("heading", { level: 1 }))).toMatch(
    /^"Bricolage Grotesque Variable"/,
  );
  const families = await page.evaluate(() => [...document.fonts].map((face) => face.family));
  expect(families.join(" ")).not.toContain("DM Sans");
});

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
