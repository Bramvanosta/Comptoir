import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The journey of Rapport on the example data, on the set's today, 30 November 2026: six
// suppliers, and four prices changed since 1 September. Every figure and sentence the journey
// reads is the core's.

const mainOf = (page: Page) => page.getByRole("main");
const toolbarOf = (page: Page) => mainOf(page).locator(".ui-toolbar");
const subEntry = (page: Page, name: string) =>
  page
    .getByRole("navigation")
    .getByRole("link")
    .filter({ has: page.getByText(name, { exact: true }) });

test("CPT-15.3 AC1: Rapport chosen under Achats opens the report at its path, current in the sidebar, since 1 September, as the core reads the example data", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats/fournisseurs"));
  await subEntry(page, "Rapport").click();

  await expect(page).toHaveURL(/\/achats\/rapport$/u);
  await expect(subEntry(page, "Rapport")).toHaveAttribute("aria-current", "page");
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Rapport fournisseur");
  await expect(toolbarOf(page)).toContainText("6 fournisseurs, 4 prix changés depuis le 1er sept.");
  await expect(mainOf(page).getByRole("button", { name: /^Depuis /u })).toHaveText(
    /^Depuis\s*le 1er sept\. 2026$/u,
  );
  const suppliers = mainOf(page)
    .getByRole("table", { name: "Ce qui s'achète chez chaque fournisseur" })
    .locator("tbody tr");
  await expect(suppliers).toHaveCount(6);
  await expect(suppliers.first()).toContainText("Grossiste exemple");
  await expect(
    mainOf(page).getByRole("table", { name: "Prix changés" }).locator("tbody tr").first(),
  ).toContainText("Citron jaune");
  await checkAndKeepScreen(page, { screen: "supplier-report", state: "journey" });
});

test("CPT-15.12 AC1: the row of Laiterie exemple opens its page with its subtitle and Modifier, and back returns to the report on the same day, as the core reads the example data", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats/rapport"));
  await mainOf(page)
    .getByRole("button", { name: /^Depuis /u })
    .click();
  await page.getByRole("menuitemradio", { name: "le 1er oct. 2026" }).click();
  await expect(toolbarOf(page)).toContainText("6 fournisseurs, 4 prix changés depuis le 1er oct.");
  const laiterie = mainOf(page)
    .getByRole("table", { name: "Ce qui s'achète chez chaque fournisseur" })
    .locator("tbody tr")
    .filter({ hasText: "Laiterie exemple" });
  await laiterie.click();

  await expect(page).toHaveURL(/\/achats\/rapport\/fournisseurs\/[^/?]+\?depuis=2026-10-01$/u);
  await expect(subEntry(page, "Rapport")).toHaveAttribute("aria-current", "page");
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Laiterie exemple");
  await expect(toolbarOf(page)).toContainText("Minimum de commande : 60 €, 2 offres retenues");
  await expect(toolbarOf(page).getByRole("button", { name: "Modifier" })).toBeVisible();
  await expect(
    mainOf(page).getByRole("table", { name: "Ce qui s'achète ici" }).locator("tbody tr"),
  ).toHaveCount(2);
  await checkAndKeepScreen(page, { screen: "supplier-report", state: "one-supplier-journey" });

  await toolbarOf(page).getByRole("button", { name: "Précédent" }).click();

  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Rapport fournisseur");
  await expect(mainOf(page).getByRole("button", { name: /^Depuis /u })).toHaveText(
    /^Depuis\s*le 1er oct\. 2026$/u,
  );
  await expect(laiterie).toHaveAttribute("aria-current", "true");
});

/** A figure or a sentence of the core, its spaces before a unit or a sign written as it writes them. */
const written = (text: string): RegExp => new RegExp(`^${text.replaceAll(" ", "\\s")}$`, "u");

test("CPT-15.1 AC1 and AC4: Comparer les offres on the butter opens its comparison, the carton selected at -5,3 %; Retenir cette offre makes it Retenue, and the tart then costs 3,73 € par pièce, as the core reads the example data", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/achats/rapport"));
  await mainOf(page)
    .getByRole("button", { name: "Comparer les offres de Beurre doux 82 %" })
    .click();

  await expect(page).toHaveURL(/\/achats\/articles\/[^/?]+\/comparer\?offre=[^/?]+$/u);
  await expect(subEntry(page, "Articles")).toHaveAttribute("aria-current", "page");
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Beurre doux 82 %");
  await expect(toolbarOf(page)).toContainText("Comparer les offres, 2 offres");
  const offers = mainOf(page).getByRole("table", { name: "Offres" }).locator("tbody tr");
  const carton = offers.filter({ hasText: "Grossiste exemple" });
  await expect(offers.first()).toContainText("Laiterie exemple");
  await expect(offers.first().locator(".ui-rate")).toHaveText("Retenue");
  await expect(carton).toHaveAttribute("aria-current", "true");
  await expect(carton.locator(".ui-cell-price > b")).toHaveText(written("8,90 €"));
  await expect(carton.locator(".ui-cell-figure")).toHaveText(written("-5,3 %"));
  await checkAndKeepScreen(page, { screen: "article", state: "offers-compared-journey" });

  const inspector = page.getByRole("region", { name: "Offre choisie" });
  await inspector.getByRole("button", { name: "Retenir cette offre" }).click();

  await expect(carton.locator(".ui-rate")).toHaveText("Retenue");
  await expect(offers.first()).toContainText("Grossiste exemple");
  await expect(inspector.getByRole("button", { name: "Retenir cette offre" })).toHaveCount(0);

  await page.goto(exampleStation.address("/recettes/60000000-0000-4000-8000-000000000005"));
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(
    "Tartelette citron meringuée",
  );
  await expect(
    page.getByRole("region", { name: /^Coût de revient( complet)?$/u }).locator(".ui-figure"),
  ).toHaveText(written("3,73 € par pièce"));
});
