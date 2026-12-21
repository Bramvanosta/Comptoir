import type { Locator, Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";
import { tokenColour } from "./testing/tokens.ts";

// The journeys of the settings of the venue and of Établissement on the example data. The target
// hourly rate changed from a date (CPT-12.4 AC3), in Réglages, on its pane Établissement since the
// acceptance of 0.3.0-rc.2 (CPT-35): the venue's rate is 20,00 € since 1 November 2026, 18,00 €
// from 1 September to 31 October; on the set's today, 30 November 2026, 21,00 € saved from
// 1 January 2027 waits for its day, the value of today keeping today's rate. Every figure and
// sentence the journeys read is the core's.

const VENUE_PATH = "/rentabilite/etablissement";
const VENUE_SETTINGS_PATH = "/reglages?onglet=venue";
const TART = "Tartelette citron meringuée";

/** A figure or a sentence of the core, its spaces before a unit or a sign written as it writes them. */
const written = (text: string): RegExp =>
  new RegExp(`^${text.replaceAll(" ", "\\s").replaceAll("(", "\\(").replaceAll(")", "\\)")}$`, "u");

const workOf = (page: Page) =>
  page
    .getByRole("main")
    .locator(".settings-section")
    .filter({ has: page.getByRole("heading", { level: 2, name: "Le travail", exact: true }) });
/** The rate of today at the end of its row, and the lines of its history. */
const todayOf = (work: Locator) => work.locator(".venue-today");
const historyOf = (work: Locator) => work.locator(".venue-history-line");

test("CPT-12.4 AC3, CPT-35: 21,00 € saved from 1er janv. 2027 on the rate of the example data in Réglages closes the sheet, today's value keeps 20,00 € and the history gains its line to come, which the pane opened again holds", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address(VENUE_SETTINGS_PATH));
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Établissement");
  const work = workOf(page);
  await expect(todayOf(work)).toHaveText(/^20,00\s€ de l'heure$/u);
  await expect(historyOf(work)).toHaveText([
    /^20,00\s€ de l'heure\s*depuis le 1er nov\. 2026$/u,
    /^18,00\s€ de l'heure\s*du 1er sept\. au 31 oct\.$/u,
  ]);
  await checkAndKeepScreen(page, { screen: "settings-venue", state: "journey-before" });

  await work.getByRole("button", { name: "Changer à partir d'une date" }).click();
  const sheet = page.getByRole("dialog", { name: "Changer le taux horaire cible" });
  await expect(sheet.getByRole("textbox", { name: "À partir du" })).toHaveValue("30 nov. 2026");
  await sheet.getByRole("textbox", { name: "À partir du" }).fill("1er janv. 2027");
  await sheet.getByRole("textbox", { name: "Taux horaire" }).fill("21,00 €");
  await checkAndKeepScreen(page, { screen: "settings-venue", state: "journey-sheet" });
  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(sheet).toHaveCount(0);
  await expect(todayOf(work)).toHaveText(/^20,00\s€ de l'heure$/u);
  const lines = [
    /^21,00\s€ de l'heure\s*à venir\s*à partir du 1er janv\. 2027$/u,
    /^20,00\s€ de l'heure\s*du 1er nov\. au 31 déc\.$/u,
    /^18,00\s€ de l'heure\s*du 1er sept\. au 31 oct\.$/u,
  ];
  await expect(historyOf(work)).toHaveText(lines);
  await checkAndKeepScreen(page, { screen: "settings-venue", state: "journey-after" });

  await page.reload();
  await expect(todayOf(work)).toHaveText(/^20,00\s€ de l'heure$/u);
  await expect(historyOf(work)).toHaveText(lines);

  // Établissement says the rate to come under the settings summed up.
  await page.goto(exampleStation.address(VENUE_PATH));
  await expect(page.getByRole("main").locator(".venue-summary-coming")).toHaveText(
    /^Le taux horaire passe à 21,00\s€ à partir du 1er janv\. 2027\.$/u,
  );
});

// The journey of the full cost moved by the rate (CPT-14.10 AC2): 21,00 € from the set's today,
// 30 November 2026, counts at once. The tart's 72 minutes of work, its own and those of its bases,
// cost 25,20 € the batch instead of 24,00 €, 2,10 € a piece instead of 2,00 €: 3,84 € a piece. At
// 6,90 € on Salon de thé, 6,27 € before tax, it leaves 2,43 €, 38,7 %, under the channel's 40 %:
// the list puts it in "À regarder".
const cardOn = (page: Page, channel: string): Locator =>
  page
    .getByRole("list", { name: "Canaux de la recette" })
    .getByRole("listitem")
    .filter({ hasText: channel });

test("CPT-14.10 AC2 and AC3: 21,00 € from the set's today in Réglages makes the tart 3,84 € a piece, 38,7 % in red on its card of Salon de thé, and puts it in À regarder, every screen accessible and kept", async ({
  page,
  exampleStation,
}) => {
  await page.goto(exampleStation.address());
  await expect(
    page.getByText("15 recettes, 2 à regarder sur Salon de thé", { exact: true }),
  ).toBeVisible();
  await expect(
    page.getByRole("list", { name: "Tartes et flans", exact: true }).getByRole("link", {
      name: /^Tartelette/u,
    }),
  ).toHaveText(written(`${TART}12 pièces40,3 %3,74 €/ pièceVendue 6,90 € TTC`));

  await page.goto(exampleStation.address(VENUE_SETTINGS_PATH));
  const work = workOf(page);
  await expect(todayOf(work)).toHaveText(/^20,00\s€ de l'heure$/u);
  await work.getByRole("button", { name: "Changer à partir d'une date" }).click();
  const sheet = page.getByRole("dialog", { name: "Changer le taux horaire cible" });
  await expect(sheet.getByRole("textbox", { name: "À partir du" })).toHaveValue("30 nov. 2026");
  await sheet.getByRole("textbox", { name: "Taux horaire" }).fill("21,00 €");
  await checkAndKeepScreen(page, { screen: "settings-venue", state: "journey-rate-today" });
  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(sheet).toHaveCount(0);
  await expect(todayOf(work)).toHaveText(/^21,00\s€ de l'heure$/u);
  await expect(historyOf(work)).toHaveText([
    /^21,00\s€ de l'heure\s*depuis le 30 nov\. 2026$/u,
    /^20,00\s€ de l'heure\s*du 1er nov\. au 29 nov\.$/u,
    /^18,00\s€ de l'heure\s*du 1er sept\. au 31 oct\.$/u,
  ]);
  await checkAndKeepScreen(page, { screen: "settings-venue", state: "journey" });

  // The main window, its recipes read again.
  await page.goto(exampleStation.address());
  await expect(
    page.getByText("15 recettes, 3 à regarder sur Salon de thé", { exact: true }),
  ).toBeVisible();
  const toLookAt = page.getByRole("list", { name: "À regarder", exact: true });
  const tart = toLookAt.getByRole("link", { name: /^Tartelette/u });
  await expect(tart).toHaveText(written(`${TART}12 pièces38,7 %3,84 €/ pièceVendue 6,90 € TTC`));
  await checkAndKeepScreen(page, { screen: "recipes-list", state: "journey-rate-changed" });

  await tart.click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(TART);
  const cost = page.getByRole("region", { name: "Coût de revient complet" });
  await expect(cost.locator(".ui-figure")).toHaveText(written("3,84 € par pièce"));
  await expect(cost.locator(".ui-line").filter({ hasText: /^Main d'oeuvre/u })).toHaveText(
    written("Main d'oeuvre1 h 12 de travail à 21,00 € de l'heure2,10 €"),
  );
  const teaRoom = cardOn(page, "Salon de thé");
  await expect(teaRoom.locator(".ui-line").filter({ hasText: "Coût complet" })).toHaveText(
    written("Coût complet3,84 €"),
  );
  const margin = teaRoom.locator(".ui-channel-margin");
  await expect(margin).toHaveAttribute("data-tone", "bad");
  await expect(margin.locator(".ui-channel-rate-value")).toHaveText(written("38,7 %"));
  await expect(margin.locator(".ui-channel-rate-value")).toHaveCSS(
    "color",
    await tokenColour("--bad"),
  );
  // The pointer off the components, which the click on the tile left over one, its note offered.
  await page.mouse.move(0, 0);
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "journey-rate-changed" });
});

// The journey of a fixed charge added (CPT-12.9 AC2), on the example data read on 1 December 2026,
// the day of the mockup: the seven charges make 1 035 € a month and the workshop 9,00 € an hour;
// "Entretien des machines", 420,00 € a year from that day, adds 35,00 € a month to them.
test.describe("on 1 December 2026", () => {
  test.use({ exampleDay: "2026-12-01" });

  const mainOf = (page: Page) => page.getByRole("main");
  const chargesOf = (page: Page) => mainOf(page).getByRole("table", { name: "Charges fixes" });
  const totalOf = (page: Page) =>
    mainOf(page)
      .locator(".ui-section")
      .filter({ has: page.getByRole("heading", { level: 2, name: "Charges fixes" }) })
      .locator(".ui-section-meta");
  const workshopFigure = (page: Page) => mainOf(page).locator(".venue-head .ui-figure");

  test("CPT-12.9 AC2: Entretien des machines, 420,00 € par an from 1er déc. 2026, shows 35,00 € par mois as it is typed; added, its row shows 35,00 € with 420,00 € par an, the total 1 070 € par mois and the workshop 9,30 €, which the screen opened again holds", async ({
    page,
    exampleStation,
  }) => {
    await page.goto(exampleStation.address(VENUE_PATH));
    const charges = chargesOf(page);
    await expect(totalOf(page)).toHaveText(/^1\s035\s€ par mois$/u);
    await expect(charges.locator("tbody tr")).toHaveCount(7);
    await expect(workshopFigure(page)).toHaveText(/^9,00\s€ de l'heure$/u);
    await checkAndKeepScreen(page, { screen: "profitability-venue", state: "journey-charges" });

    await mainOf(page).getByRole("button", { name: "Nouvelle charge" }).click();
    const form = page
      .getByRole("region", { name: "Charge fixe" })
      .getByRole("form", { name: "Nouvelle charge" });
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
    const added = charges.locator("tbody tr").filter({ hasText: /^Entretien des machines/u });
    const row = /^Entretien des machines\s*420,00\s€\s*par an\s*35,00\s€\s*1er déc\. 2026$/u;
    await expect(added).toHaveText(row);
    await expect(totalOf(page)).toHaveText(/^1\s070\s€ par mois$/u);
    await expect(workshopFigure(page)).toHaveText(/^9,30\s€ de l'heure$/u);
    await checkAndKeepScreen(page, {
      screen: "profitability-venue",
      state: "journey-charge-added",
    });

    await page.reload();
    await expect(added).toHaveText(row);
    await expect(totalOf(page)).toHaveText(/^1\s070\s€ par mois$/u);
    await expect(workshopFigure(page)).toHaveText(/^9,30\s€ de l'heure$/u);
  });
});
