import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The journeys of Établissement on the example data. The target hourly rate changed from a date
// (CPT-12.4 AC3): the venue's rate is 20,00 € since 1 November 2026, 18,00 € from 1 September to
// 31 October; on the set's today, 30 November 2026, 21,00 € saved from 1 January 2027 waits for
// its day, the figure keeping today's rate. Every figure and sentence the journeys read is the
// core's.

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

// The journey of a fixed charge added (CPT-12.9 AC2), on the example data read on 1 December 2026,
// the day of the mockup: the seven charges make 1 035 € a month and the workshop 9,00 € an hour;
// "Entretien des machines", 420,00 € a year from that day, adds 35,00 € a month to them.
test.describe("on 1 December 2026", () => {
  test.use({ exampleDay: "2026-12-01" });

  const chargesOf = (page: Page) =>
    page
      .getByRole("region", { name: "Coût de l'atelier et charges fixes" })
      .locator(".venue-inspector-section")
      .filter({ has: page.getByRole("heading", { level: 2, name: "Charges fixes" }) });
  const workshopFigure = (page: Page) =>
    page
      .getByRole("region", { name: "Coût de l'atelier et charges fixes" })
      .locator(".venue-inspector-section")
      .filter({ has: page.getByRole("heading", { level: 2, name: "Coût horaire de l'atelier" }) })
      .locator(".ui-figure");

  test("CPT-12.9 AC2: Entretien des machines, 420,00 € par an from 1er déc. 2026, shows 35,00 € par mois as it is typed; added, its row shows 35,00 € with 420,00 € par an, the total 1 070 € par mois and the workshop 9,30 €, which the screen opened again holds", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(VENUE_PATH));
    const charges = chargesOf(page);
    await expect(charges.locator(".ui-section-meta")).toHaveText(/^1\s035\s€ par mois$/u);
    await expect(
      charges.getByRole("list", { name: "Charges fixes" }).getByRole("listitem"),
    ).toHaveCount(8);
    await expect(workshopFigure(page)).toHaveText(/^9,00\s€ de l'heure$/u);
    await checkAndKeepScreen(page, { screen: "profitability-venue", state: "journey-charges" });

    await charges.getByRole("button", { name: "Ajouter une charge" }).click();
    const form = charges.getByRole("form", { name: "Nouvelle charge" });
    await expect(form.getByRole("textbox", { name: "À partir du" })).toHaveValue("1er déc. 2026");
    await form.getByRole("textbox", { name: "Nom" }).fill("Entretien des machines");
    await form.getByRole("textbox", { name: "Montant" }).fill("420,00 €");
    await form.getByRole("radio", { name: "par an" }).click();
    await form.getByRole("textbox", { name: "À partir du" }).fill("1er déc. 2026");
    await expect(form.getByRole("textbox", { name: "À partir du" })).toHaveAccessibleDescription(
      /^35,00\s€ par mois$/u,
    );
    await checkAndKeepScreen(page, { screen: "profitability-venue", state: "journey-new-charge" });
    await form.getByRole("button", { name: "Ajouter la charge" }).click();

    await expect(form).toHaveCount(0);
    const added = charges.getByRole("button", { name: /^Entretien des machines/u });
    const row = /^Entretien des machines\s*420,00\s€ par an\s*35,00\s€$/u;
    await expect(added).toHaveText(row);
    await expect(charges.locator(".ui-section-meta")).toHaveText(/^1\s070\s€ par mois$/u);
    await expect(workshopFigure(page)).toHaveText(/^9,30\s€ de l'heure$/u);
    await checkAndKeepScreen(page, {
      screen: "profitability-venue",
      state: "journey-charge-added",
    });

    await page.reload();
    await expect(added).toHaveText(row);
    await expect(charges.locator(".ui-section-meta")).toHaveText(/^1\s070\s€ par mois$/u);
    await expect(workshopFigure(page)).toHaveText(/^9,30\s€ de l'heure$/u);
  });
});
