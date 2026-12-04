import type { Page } from "@playwright/test";
import { answerCommand, failToReachCommand } from "../testing/command-answers.ts";
import { AreaFixturePath } from "../testing/stage/fixture-paths.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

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

test("CPT-25.6 AC1: a screen sits beside the sidebar under its toolbar, which holds its title and subtitle, and its content keeps the left line of the title", async ({
  page,
}) => {
  await openScreen(page, { screen: Screen.Shell, state: "frame" });

  const navigation = navigationOf(page);
  const main = page.getByRole("main");
  const title = main.getByRole("heading", { level: 1, name: "Exemple de recettes" });
  const toolbar = main
    .locator("header")
    .filter({ has: page.getByRole("heading", { level: 1, name: "Exemple de recettes" }) });
  await expect(toolbar).toContainText("Exemple de sous-titre");
  const boxOf = async (located: ReturnType<Page["locator"]>) => {
    const box = await located.boundingBox();
    if (box === null) {
      throw new Error("an element of the frame is not drawn");
    }
    return box;
  };
  const sidebar = await boxOf(navigation);
  const bar = await boxOf(toolbar);
  const viewport = page.viewportSize();
  // The sidebar against the left edge and as high as the window, the toolbar at the top beside it.
  expect(sidebar.x).toBe(0);
  expect(sidebar.height).toBe(viewport?.height);
  expect(bar.y).toBe(0);
  expect(bar.x).toBe(sidebar.width);
  expect(bar.height).toBe(52);
  expect((await boxOf(title)).x).toBe((await boxOf(main.getByText("Exemple de contenu"))).x);
  await keepScreen(page);
});

test("CPT-25.6 AC1: the toolbar stays at the top of the window while the screen scrolls under it", async ({
  page,
}) => {
  await openScreen(page, {
    screen: Screen.Shell,
    state: "scrolled",
    path: AreaFixturePath.Activity,
  });

  await page.mouse.wheel(0, 600);
  await expect.poll(() => page.evaluate(() => window.scrollY)).toBeGreaterThan(0);
  const title = page.getByRole("heading", { level: 1, name: "Exemple d'activité" });
  await expect(title).toBeInViewport();
  await expect(navigationOf(page).getByRole("link", { name: "Recettes" })).toBeInViewport();
});

test("CPT-25.6 AC2: a page reached from a list goes back to the list, and forward to the page again", async ({
  page,
}) => {
  await openScreen(page, {
    screen: Screen.Shell,
    state: "history",
    path: AreaFixturePath.Purchasing,
  });
  const titled = (name: string) => page.getByRole("heading", { level: 1, name });

  await page.getByRole("link", { name: "Exemple d'article" }).click();
  await expect(titled("Exemple d'article")).toBeVisible();
  const back = page.getByRole("button", { name: "Précédent" });
  const forward = page.getByRole("button", { name: "Suivant" });
  await expect(forward).toBeDisabled();
  await checkScreen(page);

  await back.click();
  await expect(titled("Exemple d'achats")).toBeVisible();
  await expect(page).toHaveURL(new RegExp(`${AreaFixturePath.Purchasing}$`));
  await checkScreen(page);

  await forward.click();
  await expect(titled("Exemple d'article")).toBeVisible();
  await expect(forward).toBeDisabled();
});

test("CPT-25.6 AC2: a list has no history in its toolbar, and a page opened anew from it leaves none forward", async ({
  page,
}) => {
  await openScreen(page, {
    screen: Screen.Shell,
    state: "history-dropped",
    path: AreaFixturePath.Purchasing,
  });

  await expect(page.getByRole("button", { name: "Précédent" })).toHaveCount(0);
  await page.getByRole("link", { name: "Exemple d'article" }).click();
  await page.getByRole("button", { name: "Précédent" }).click();
  await expect(page.getByRole("button", { name: "Suivant" })).toBeEnabled();
  // Opened anew from the list, the page drops what was forward of it.
  await page.getByRole("link", { name: "Exemple d'article" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Exemple d'article" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Suivant" })).toBeDisabled();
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
  // Achats opens Articles, which asks the core for them.
  failToReachCommand(page, { command: "listArticles", arguments: [{ search: "", type: null }] });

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

test("CPT-25.26 AC1: with the system in dark, the frame takes the dark values, and the light ones once light is forced", async ({
  page,
}) => {
  await page.emulateMedia({ colorScheme: "dark" });
  await openScreen(page, { screen: Screen.Shell, state: "appearances" });

  const colours = () =>
    page.evaluate(() => {
      const navigation = document.querySelector('nav[aria-label="Navigation"]');
      return {
        ground: getComputedStyle(document.body).backgroundColor,
        text: getComputedStyle(document.body).color,
        sidebar: navigation === null ? "" : getComputedStyle(navigation).backgroundColor,
        scheme: getComputedStyle(document.documentElement).colorScheme,
      };
    });
  const forced = async (theme: "light" | "dark" | null) => {
    await page.evaluate((chosen) => {
      if (chosen === null) {
        document.documentElement.removeAttribute("data-theme");
      } else {
        document.documentElement.setAttribute("data-theme", chosen);
      }
    }, theme);
    return colours();
  };
  const ofTheSystem = await colours();
  expect(ofTheSystem.scheme).toBe("dark");
  // The dark values are those the gallery's references draw under `[data-theme="dark"]`.
  expect(await forced("dark")).toEqual(ofTheSystem);
  const light = await forced("light");
  expect(light.scheme).toBe("light");
  expect(light.ground).not.toBe(ofTheSystem.ground);
  expect(light.text).not.toBe(ofTheSystem.text);
  expect(light.sidebar).not.toBe(ofTheSystem.sidebar);
  await page.emulateMedia({ colorScheme: "light" });
  expect(await forced(null)).toEqual(light);
  await keepScreen(page);
});
