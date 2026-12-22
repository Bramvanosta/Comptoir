import type { Page } from "@playwright/test";
import type { Sidebar } from "../api/bindings.ts";
import { THE_APPLIANCES } from "../testing/appliances-of-the-example.ts";
import { answerTheChannelsScreen } from "../testing/channels-of-the-mockup.ts";
import { answerCommand, failToReachCommand } from "../testing/command-answers.ts";
import {
  answerTheForecast,
  answerTheForecastNotStarted,
  COUNTED,
} from "../testing/forecast-of-the-example.ts";
import { AreaFixturePath } from "../testing/stage/fixture-paths.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { answerTheVenueScreen } from "../testing/venue-of-the-mockup.ts";

// The stage adds a fixture screen of each area to the screens of the application, so the
// navigation shows every entry; Rentabilité has its entries from the application.
const ENTRIES = ["Recettes", "Achats", "Rentabilité", "Prévisionnel", "Activité"];
// The entries of Rentabilité, under it while it is current.
const ENTRIES_OF_PROFITABILITY = ["Canaux", "Établissement", "Appareils"];
// The venue of the mockup, a fictional one.
const VENUE = "Pâtisserie exemple";
// What a background without a colour of its own computes to.
const NO_BACKGROUND = "rgba(0, 0, 0, 0)";

const navigationOf = (page: Page) => page.getByRole("navigation", { name: "Navigation" });

test("CPT-05.1 AC1: a screen shows the name of the product and the entries whose screens exist, in the order Recettes, Achats, Rentabilité, Prévisionnel, Activité", async ({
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
  expect(bar.height).toBe(60);
  expect((await boxOf(title)).x).toBe((await boxOf(main.getByText("Exemple de contenu"))).x);
  await keepScreen(page);
});

test("CPT-36: the toolbar is 60 points high, its title and subtitle 10 points under its top and 10 over its hairline, and the sidebar's name starts under it", async ({
  page,
}) => {
  await openScreen(page, { screen: Screen.Shell, state: "frame" });

  const measures = await page.evaluate(() => {
    const bar = document.querySelector(".ui-toolbar");
    const title = document.querySelector(".ui-toolbar-title > h1");
    const subtitle = document.querySelector(".ui-toolbar-title > p");
    const lights = document.querySelector(".ui-sidebar-lights");
    if (bar === null || title === null || subtitle === null || lights === null) {
      return undefined;
    }
    const of = (element: Element) => element.getBoundingClientRect();
    const hairline = Number.parseFloat(getComputedStyle(bar).borderBottomWidth);
    // The subtitle's line, without the room its box keeps below for the descenders.
    const subtitleLine = Number.parseFloat(getComputedStyle(subtitle).lineHeight);
    return {
      bar: of(bar).height,
      above: of(title).top - of(bar).top,
      below: of(bar).bottom - hairline - (of(subtitle).top + subtitleLine),
      lights: of(lights).height,
    };
  });
  expect(measures).toEqual({ bar: 60, above: 10, below: 10, lights: 60 });
});

test("CPT-25.6 AC1: the toolbar stays at the top of the window while the screen scrolls under it, and the window and its sidebar never move", async ({
  page,
}) => {
  await openScreen(page, {
    screen: Screen.Shell,
    state: "scrolled",
    path: AreaFixturePath.Activity,
  });

  await page.mouse.move(700, 400);
  await page.mouse.wheel(0, 600);
  // The main column scrolls on its own; the window does not, so the sidebar cannot bounce with it.
  await expect
    .poll(() => page.evaluate(() => document.querySelector(".ui-main")?.scrollTop ?? 0))
    .toBeGreaterThan(0);
  expect(await page.evaluate(() => window.scrollY)).toBe(0);
  const title = page.getByRole("heading", { level: 1, name: "Exemple d'activité" });
  await expect(title).toBeInViewport();
  await expect(navigationOf(page).getByRole("link", { name: "Recettes" })).toBeInViewport();
});

test("CPT-16: neither the window, nor the sidebar, nor the main column bounces at its ends, so the purple of the sidebar never leaves its top", async ({
  page,
}) => {
  await openScreen(page, {
    screen: Screen.Shell,
    state: "no-bounce",
    path: AreaFixturePath.Activity,
  });

  const bounces = await page.evaluate(() =>
    ["html", ".ui-sidebar", ".ui-main"].map((selector) => {
      const element = document.querySelector(selector);
      return element === null
        ? `${selector} missing`
        : `${selector} ${getComputedStyle(element).overscrollBehaviorY}`;
    }),
  );
  expect(bounces).toEqual(["html none", ".ui-sidebar none", ".ui-main none"]);
  await checkScreen(page);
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
  failToReachCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
  });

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

/** Answers the read of the sidebar with the venue named so, `null` for none, nothing counted. */
function answerTheVenue(page: Page, venueName: string | null): void {
  const sidebar: Sidebar = {
    venueName,
    recipes: { toLookAtShown: "0", categories: [] },
    purchasing: { articlesShown: "0", suppliersShown: "0", invoicesShown: "0" },
    profitability: { channelsShown: "0", appliancesShown: "0" },
    activity: { requestsShown: "0" },
    forecast: null,
  };
  answerCommand(page, { command: "readSidebar", arguments: [], answer: sidebar });
}

const entryOf = (page: Page, name: string) =>
  navigationOf(page).getByRole("link", { name, exact: true });

test("CPT-12.6 AC1: the sidebar shows Recettes, Achats, Rentabilité, Prévisionnel and Activité, and under Rentabilité, current, Canaux, Établissement and Appareils, as in the mockup", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "sidebar" });

  const navigation = navigationOf(page);
  await expect(navigation.getByRole("link")).toHaveText([
    "Recettes",
    "Achats",
    "Rentabilité",
    ...ENTRIES_OF_PROFITABILITY,
    "Prévisionnel",
    "Activité",
  ]);
  // Rentabilité's entries are a list in its item, after its link.
  const profitability = navigation
    .getByRole("listitem")
    .filter({ has: page.getByRole("link", { name: "Rentabilité", exact: true }) });
  await expect(profitability.getByRole("list").getByRole("link")).toHaveText(
    ENTRIES_OF_PROFITABILITY,
  );
  await expect(entryOf(page, "Établissement")).toHaveAttribute("aria-current", "page");
  await expect(navigation.getByText(VENUE, { exact: true })).toBeVisible();
  await keepScreen(page);
});

test("CPT-12.6 AC1: on a screen of another area, Rentabilité shows without its entries", async ({
  page,
}) => {
  await openScreen(page, { screen: Screen.Shell, state: "profitability-closed" });

  await expect(navigationOf(page).getByRole("link")).toHaveText(ENTRIES);
  await expect(entryOf(page, "Rentabilité")).toHaveAttribute("href", "/rentabilite/canaux");
});

test("CPT-27.10 AC1: before the forecast starts, Prévisionnel shows alone in the sidebar; once started, under it, current, its nine entries with what the core counts", async ({
  page,
}) => {
  answerTheForecastNotStarted(page);
  await openScreen(page, { screen: Screen.Forecast, state: "sidebar-before" });

  const navigation = navigationOf(page);
  await expect(navigation.getByRole("link")).toHaveText(ENTRIES);
  await expect(entryOf(page, "Prévisionnel")).toHaveAttribute("aria-current", "page");
  await expect(entryOf(page, "Prévisionnel")).toHaveAttribute("href", "/previsionnel");

  answerTheForecast(page);
  await page.goto(page.url().replace(/\/previsionnel$/u, "/previsionnel/annee"));
  await page.getByRole("main").waitFor();
  const forecast = navigation
    .getByRole("listitem")
    .filter({ has: page.getByRole("link", { name: "Prévisionnel", exact: true }) });
  await expect(forecast.getByRole("list").getByRole("link")).toHaveText([
    "Synthèse",
    `Ventes${COUNTED.salesShown}`,
    "L'année",
    "Charges",
    `Investissements${COUNTED.investmentsShown}`,
    "Financement",
    "Trésorerie",
    "Sur 3 ans",
    `Scénarios${COUNTED.scenariosShown}`,
  ]);
  await expect(entryOf(page, "L'année")).toHaveAttribute("aria-current", "page");
  await expect(entryOf(page, "Synthèse")).toHaveAttribute("href", "/previsionnel");
  await checkScreen(page);
});

test("CPT-12.6 AC2: an entry of Rentabilité chosen changes the address, is marked current to the eye and to a screen reader, and the address opened again shows it", async ({
  page,
}) => {
  // Canaux first: the sidebar is the venue's, which counts nothing, so each entry is its name.
  answerTheChannelsScreen(page);
  answerTheVenueScreen(page);
  answerCommand(page, { command: "readAppliancesPage", arguments: [], answer: THE_APPLIANCES });
  await openScreen(page, { screen: Screen.Shell, state: "profitability-entries" });
  const main = page.getByRole("main");

  await entryOf(page, "Rentabilité").click();
  await expect(page).toHaveURL(/\/rentabilite\/canaux$/u);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Canaux");
  await expect(main.getByRole("heading", { level: 2 }).first()).toHaveText(
    "Réglages du canal Marché",
  );
  await expect(entryOf(page, "Canaux")).toHaveAttribute("aria-current", "page");
  await checkScreen(page);

  for (const [name, path, said] of [
    ["Établissement", "etablissement", "Coût horaire de l'atelier"],
    ["Appareils", "appareils", "Nommés dans des étapes, sans appareil"],
  ] as const) {
    await entryOf(page, name).click();
    await expect(page).toHaveURL(new RegExp(`/rentabilite/${path}$`, "u"));
    await expect(main.getByRole("heading", { level: 1 })).toHaveText(name);
    await expect(main.getByRole("heading", { level: 2 }).first()).toHaveText(said);
    // The entry is the page, the one marked in the navigation; the others and the area are not.
    await expect(entryOf(page, name)).toHaveAttribute("aria-current", "page");
    await expect(navigationOf(page).locator("[aria-current]")).toHaveCount(1);
    await expect(entryOf(page, name)).not.toHaveCSS("background-color", NO_BACKGROUND);
    await expect(entryOf(page, "Canaux")).toHaveCSS("background-color", NO_BACKGROUND);
    // The area is current to the eye: its entries show under it.
    await expect(entryOf(page, "Canaux")).toBeVisible();
    await checkScreen(page);
  }
  await expect(main).toContainText("4 appareils dont l'énergie se compte à l'étape");
  await keepScreen(page);

  await page.reload();
  await expect(page).toHaveURL(/\/rentabilite\/appareils$/u);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Appareils");
  await expect(entryOf(page, "Appareils")).toHaveAttribute("aria-current", "page");
  await expect(entryOf(page, "Rentabilité")).not.toHaveAttribute("aria-current");
});

test("CPT-12.6 AC4: the name of the venue sits under Comptoir, and none shows while the venue has no name", async ({
  page,
}) => {
  answerTheVenue(page, VENUE);
  await openScreen(page, { screen: Screen.Shell, state: "venue" });

  const navigation = navigationOf(page);
  const product = navigation.getByText("Comptoir", { exact: true });
  const venue = navigation.getByText(VENUE, { exact: true });
  await expect(venue).toBeVisible();
  const boxOf = async (located: typeof venue) => {
    const box = await located.boundingBox();
    if (box === null) {
      throw new Error("a name of the sidebar is not drawn");
    }
    return box;
  };
  const [ofTheProduct, ofTheVenue, ofTheFirstEntry] = [
    await boxOf(product),
    await boxOf(venue),
    await boxOf(entryOf(page, "Recettes")),
  ];
  // Under "Comptoir" on its left line, above the entries.
  expect(ofTheVenue.x).toBe(ofTheProduct.x);
  expect(ofTheVenue.y).toBeGreaterThanOrEqual(ofTheProduct.y + ofTheProduct.height);
  expect(ofTheVenue.y + ofTheVenue.height).toBeLessThanOrEqual(ofTheFirstEntry.y);

  answerTheVenue(page, null);
  await page.reload();
  await expect(product).toBeVisible();
  await expect(venue).toHaveCount(0);
  await expect(navigation.locator(".ui-sidebar-venue")).toHaveCount(0);
});
