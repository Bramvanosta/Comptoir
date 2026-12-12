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
  await expect(toolbarOf(page)).toContainText(
    "6 fournisseurs, 4 prix changés depuis le 1er sept.",
  );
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
