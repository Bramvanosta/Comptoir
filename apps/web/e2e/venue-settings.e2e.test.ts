import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The journey of the target hourly rate changed from a date (CPT-12.4 AC3), on the example data:
// the venue's rate is 20,00 € since 1 November 2026, 18,00 € from 1 September to 31 October; on
// the set's today, 30 November 2026, 21,00 € saved from 1 January 2027 waits for its day, the
// figure keeping today's rate. Every figure and sentence the journey reads is the core's.

const VENUE_PATH = "/rentabilite/etablissement";

const workOf = (page: Page) =>
  page
    .getByRole("main")
    .locator(".ui-section")
    .filter({ has: page.getByRole("heading", { level: 2, name: "Le travail", exact: true }) });

test("CPT-12.4 AC3: 21,00 € saved from 1er janv. 2027 on the rate of the example data closes the sheet, the figure keeps 20,00 € and the history gains its line, which the screen opened again holds", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address(VENUE_PATH));
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Établissement");
  const work = workOf(page);
  await expect(work.locator(".ui-figure")).toHaveText(/^20,00\s€ de l'heure$/u);
  await expect(work.locator(".ui-line")).toHaveText([
    /^20,00\s€ de l'heure\s*depuis le 1er nov\. 2026$/u,
    /^18,00\s€ de l'heure\s*du 1er sept\. au 31 oct\.$/u,
  ]);
  await checkAndKeepScreen(page, { screen: "profitability-venue", state: "journey-before" });

  await work.getByRole("button", { name: "Changer à partir d'une date" }).click();
  const sheet = page.getByRole("dialog", { name: "Changer le taux horaire cible" });
  await expect(sheet.getByRole("textbox", { name: "À partir du" })).toHaveValue("30 nov. 2026");
  await sheet.getByRole("textbox", { name: "À partir du" }).fill("1er janv. 2027");
  await sheet.getByRole("textbox", { name: "Taux horaire" }).fill("21,00 €");
  await checkAndKeepScreen(page, { screen: "profitability-venue", state: "journey-sheet" });
  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(sheet).toHaveCount(0);
  await expect(work.locator(".ui-figure")).toHaveText(/^20,00\s€ de l'heure$/u);
  const lines = [
    /^21,00\s€ de l'heure\s*à partir du 1er janv\. 2027$/u,
    /^20,00\s€ de l'heure\s*du 1er nov\. au 31 déc\.$/u,
    /^18,00\s€ de l'heure\s*du 1er sept\. au 31 oct\.$/u,
  ];
  await expect(work.locator(".ui-line")).toHaveText(lines);
  await checkAndKeepScreen(page, { screen: "profitability-venue", state: "journey-after" });

  await page.reload();
  await expect(work.locator(".ui-figure")).toHaveText(/^20,00\s€ de l'heure$/u);
  await expect(work.locator(".ui-line")).toHaveText(lines);
});
