import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The parts a cost counts, chosen in Réglages (docs/decisions.md, "The parts a cost counts, chosen
// in Réglages"), on the example data and the shell of the journeys: the tart of the set costs
// 0,80 € of material and 2,00 € of labour a piece, 0,04 € of energy and 0,90 € of the share of the
// workshop; with the energy and the workshop left out it costs 2,80 €, the two parts gathered
// under the total, closed, and nothing beside the title. Every figure the journey reads is the one
// the core writes.

const inspector = (page: Page) => page.getByRole("region", { name: "Inspecteur de la recette" });
const lineOf = (page: Page, label: string) =>
  inspector(page)
    .locator(".ui-line")
    .filter({ hasText: new RegExp(`^${label}`, "u") });

test("rc.2 counted parts: the energy and the share of the workshop switched off in Réglages leave the tart at 2,80 € a piece, the two parts left out under the total, closed, the title alone", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address("/reglages"));
  const group = page
    .locator("section")
    .filter({ has: page.getByRole("heading", { name: "Ce que comptent les coûts" }) });
  await expect(group).toBeVisible();
  for (const name of ["Main d'oeuvre", "Énergie", "Part de l'atelier"]) {
    await expect(page.getByRole("switch", { name })).toHaveAttribute("aria-checked", "true");
  }
  await checkAndKeepScreen(page, { screen: "settings-general", state: "counted-parts" });

  await page.getByRole("switch", { name: "Énergie" }).click();
  await expect(page.getByRole("switch", { name: "Énergie" })).toHaveAttribute(
    "aria-checked",
    "false",
  );
  await page.getByRole("switch", { name: "Part de l'atelier" }).click();
  await expect(page.getByRole("switch", { name: "Part de l'atelier" })).toHaveAttribute(
    "aria-checked",
    "false",
  );

  // Kept for the station: read back once the window opens again.
  await page.reload();
  await expect(page.getByRole("switch", { name: "Énergie" })).toHaveAttribute(
    "aria-checked",
    "false",
  );
  await expect(page.getByRole("switch", { name: "Main d'oeuvre" })).toHaveAttribute(
    "aria-checked",
    "true",
  );

  await page.goto(exampleStation.address());
  await page
    .getByRole("link", { name: /^Tartelette citron meringuée / })
    .last()
    .click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(
    "Tartelette citron meringuée",
  );
  const cost = page.getByRole("region", { name: /^Coût de revient( complet)?$/u });
  await expect(cost).not.toContainText("sans énergie");
  await expect(cost).toContainText(/2,80\s€/u);
  await expect(lineOf(page, "Main d'oeuvre")).not.toContainText("hors du coût");
  await expect(lineOf(page, "Énergie")).toHaveCount(0);
  const leftOut = cost.getByRole("button", { name: "2 parties hors du coût" });
  await expect(leftOut).toHaveAttribute("aria-expanded", "false");
  await checkAndKeepScreen(page, {
    screen: "recipe-editing",
    state: "energy-and-workshop-left-out",
  });
  await leftOut.click();
  await expect(lineOf(page, "Énergie")).toContainText("hors du coût");
  await expect(lineOf(page, "Part de l'atelier")).toContainText("hors du coût");
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "parts-left-out-open" });
});
