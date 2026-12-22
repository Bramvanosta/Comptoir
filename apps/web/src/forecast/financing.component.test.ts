import type { Page } from "@playwright/test";
import { Path } from "../routes/paths.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import {
  AID_1000,
  AID_ADDED,
  AID_BACK,
  AID_DELETED,
  AID_IN_JUNE,
  DEFERRAL_REFUSED,
  EMPRUNT,
  FINANCING,
  LOAN_ADDED,
  OWN_9000,
  OWN_REFUSED,
  PRET,
  PRET_WITHOUT_DEFERRAL,
} from "../testing/financing-of-the-forecast.ts";
import { answerTheForecast } from "../testing/forecast-of-the-example.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples: Financement on the fictional example data of M4, its venue made not subject to VAT, as
// the core answers it on the set's today (src/testing/financing-of-the-forecast.ts).

const NBSP = " ";
const NNBSP = " ";
const LIST = "Ce qui le paie";
const HONOUR_LOAN = "Prêt d'honneur";

const mainOf = (page: Page) => page.getByRole("main");
const listOf = (page: Page) => mainOf(page).getByRole("list", { name: LIST });
const rowOf = (page: Page, title: string) =>
  listOf(page)
    .getByRole("listitem")
    .filter({ has: page.locator(".ui-row-text b", { hasText: title }) });
const selectOf = (page: Page, title: string) => rowOf(page, title).getByRole("button");
const inspectorOf = (page: Page, name: string) => page.getByRole("region", { name });
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });

/** Financement as the core answers it: the financing and the inspectors of both loans. */
function answerTheFinancing(page: Page): void {
  answerTheForecast(page);
  answerCommand(page, { command: "readFinancing", arguments: [null], answer: FINANCING });
  answerCommand(page, { command: "readLoan", arguments: [PRET.id, null], answer: PRET });
  answerCommand(page, { command: "readLoan", arguments: [EMPRUNT.id, null], answer: EMPRUNT });
}

test("CPT-27.13 AC3 AC5: Financement says 14 150 € of needs at the start, the four rows and Au départ as the mockup draws them with 7 850 € left; the honour loan selected gives 4 000, 0 %, 48 and 6 months, 83,33 € a month from August 2027 and no interest", async ({
  page,
}) => {
  answerTheFinancing(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "financing",
    path: Path.ForecastFinancing,
  });

  const main = mainOf(page);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Financement");
  await expect(main).toContainText(`14${NNBSP}150${NBSP}€ de besoins au départ`);
  await expect(main).toContainText("Ce qui le paieapport, prêts et aides");
  await expect(listOf(page).locator(".ui-row-text b")).toHaveText([
    "Apport",
    "Emprunt bancaire",
    HONOUR_LOAN,
    "Aide à la création",
  ]);
  await expect(rowOf(page, "Apport")).toContainText(`le tien8${NNBSP}000${NBSP}€`);
  await expect(rowOf(page, "Emprunt bancaire")).toContainText(
    `4${NBSP}% sur 5 ans, 184${NBSP}€ par mois10${NNBSP}000${NBSP}€`,
  );
  await expect(rowOf(page, HONOUR_LOAN)).toContainText(
    `sans intérêt sur 4 ans, 83${NBSP}€ par mois dès août 20274${NNBSP}000${NBSP}€`,
  );
  await expect(rowOf(page, "Aide à la création")).toContainText(
    `versée en avril, rien à rembourser1${NNBSP}500${NBSP}€`,
  );
  await expect(
    listOf(page).getByRole("button", { name: "Ajouter un prêt ou une aide" }),
  ).toBeVisible();
  const start = main.locator(".ui-line");
  await expect(start.locator(".ui-line-label")).toHaveText([
    "Apport et prêts",
    "Investissementsceux retenus",
    "Démarragedépôt de garantie, stock de départ, frais de création",
    "Reste sur le compte au départ",
    "Aide à la créationversée en avril",
  ]);
  await expect(start.filter({ hasText: "Investissements" })).toContainText(
    `−${NBSP}12${NNBSP}500${NBSP}€`,
  );
  await expect(start.filter({ hasText: "Démarrage" })).toContainText(
    `−${NBSP}1${NNBSP}650${NBSP}€`,
  );
  await expect(start.filter({ hasText: "Reste sur le compte au départ" })).toContainText(
    `7${NNBSP}850${NBSP}€`,
  );
  await expect(start.filter({ hasText: "versée en avril" })).toContainText(
    `+${NBSP}1${NNBSP}500${NBSP}€`,
  );
  await expect(selectOf(page, "Apport")).toHaveAttribute("aria-current", "true");
  await expect(inspectorOf(page, "Apport").getByRole("textbox", { name: "Montant" })).toHaveValue(
    `8${NNBSP}000,00`,
  );
  await checkScreen(page);

  await selectOf(page, HONOUR_LOAN).click();
  await expect(selectOf(page, HONOUR_LOAN)).toHaveAttribute("aria-current", "true");
  const loan = inspectorOf(page, HONOUR_LOAN);
  await expect(loan).toContainText("Prêt sans intérêt");
  await expect(loan.getByRole("textbox", { name: "Montant" })).toHaveValue(`4${NNBSP}000,00`);
  await expect(loan.getByRole("textbox", { name: "Taux" })).toHaveValue("0");
  await expect(loan.getByRole("textbox", { name: "Durée" })).toHaveValue("48");
  await expect(loan.getByRole("textbox", { name: "Différé" })).toHaveValue("6");
  const lines = loan.locator(".ui-line");
  await expect(lines.filter({ hasText: "Par mois" })).toContainText("dès août 2027");
  await expect(lines.filter({ hasText: "Par mois" })).toContainText(`83,33${NBSP}€`);
  await expect(lines.filter({ hasText: "Intérêts sur la durée" })).toContainText(`0${NBSP}€`);
  await expect(loan.getByRole("textbox", { name: "Note" })).toHaveValue(
    "Sans intérêt, à ton nom, réseau d'accompagnement exemple",
  );
  // As the mockup draws it, the deferral focused.
  await loan.getByRole("textbox", { name: "Différé" }).focus();
  await keepScreen(page);
});

test("CPT-27.13 AC4 AC5: the honour loan's deferral typed 0 says dès février 2027 and its row follows; 30 is refused on its field", async ({
  page,
}) => {
  answerTheFinancing(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "financing-deferral",
    path: Path.ForecastFinancing,
  });
  await selectOf(page, HONOUR_LOAN).click();
  const loan = inspectorOf(page, HONOUR_LOAN);
  const deferral = loan.getByRole("textbox", { name: "Différé" });
  await expect(deferral).toHaveValue("6");

  const refused = failCommand(page, {
    command: "changeLoan",
    arguments: [PRET.id, { deferral: 30 }],
    refusal: DEFERRAL_REFUSED,
  });
  await deferral.fill("30");
  await deferral.blur();
  await expect(deferral).toHaveAccessibleDescription("Écris un différé de 0 à 24 mois.");
  expect(refused).toHaveLength(1);
  await checkScreen(page);

  const without = answerCommand(page, {
    command: "changeLoan",
    arguments: [PRET.id, { deferral: 0 }],
    answer: PRET_WITHOUT_DEFERRAL,
  });
  await deferral.fill("0");
  await deferral.blur();
  await expect(loan.locator(".ui-line").filter({ hasText: "Par mois" })).toContainText(
    "dès février 2027",
  );
  await expect(rowOf(page, HONOUR_LOAN)).toContainText(
    `sans intérêt sur 4 ans, 83${NBSP}€ par mois`,
  );
  await expect(rowOf(page, HONOUR_LOAN)).not.toContainText("dès");
  await expect(deferral).toHaveValue("0");
  expect(without).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-27.13 AC4 AC5: an aid added in June for 1 000 € is listed; deleted from its menu, the banner's Annuler brings it back", async ({
  page,
}) => {
  answerTheFinancing(page);
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "financing-aid",
    path: Path.ForecastFinancing,
  });

  await listOf(page).getByRole("button", { name: "Ajouter un prêt ou une aide" }).click();
  await expect(page.getByRole("menu").getByRole("menuitem")).toHaveText(["Un prêt", "Une aide"]);
  await checkScreen(page);
  await page.getByRole("menu").getByRole("menuitem", { name: "Une aide" }).click();
  const sheet = page.getByRole("dialog", { name: "Ajouter une aide" });
  await sheet.getByRole("textbox", { name: "Nom" }).fill("Aide exemple");
  const added = answerCommand(page, {
    command: "addAid",
    arguments: [
      { name: "Aide exemple", amount: "0", month: "2027-01", source: "to_estimate", note: null },
    ],
    answer: AID_ADDED,
  });
  await sheet.getByRole("button", { name: "Ajouter" }).click();
  await expect(selectOf(page, "Aide exemple")).toHaveAttribute("aria-current", "true");
  expect(added).toHaveLength(1);
  const aid = inspectorOf(page, "Aide exemple");
  await expect(aid).toContainText("Aide, rien à rembourser");
  const id = AID_ADDED.aids.find(({ name }) => name === "Aide exemple")?.id ?? "";

  const amount = answerCommand(page, {
    command: "changeAid",
    arguments: [id, { amount: "1000" }],
    answer: AID_1000,
  });
  await aid.getByRole("textbox", { name: "Montant" }).fill("1000");
  await aid.getByRole("textbox", { name: "Montant" }).blur();
  await expect(rowOf(page, "Aide exemple")).toContainText(`1${NNBSP}000${NBSP}€`);
  expect(amount).toHaveLength(1);

  const inJune = answerCommand(page, {
    command: "changeAid",
    arguments: [id, { month: "2027-06" }],
    answer: AID_IN_JUNE,
  });
  await aid.getByRole("button", { name: `Versée en${NNBSP}: janv. 2027` }).click();
  await checkScreen(page);
  await page.getByRole("menu").getByRole("menuitemradio", { name: "juin 2027" }).click();
  await expect(rowOf(page, "Aide exemple")).toContainText("versée en juin, rien à rembourser");
  await expect(aid.getByRole("button", { name: `Versée en${NNBSP}: juin 2027` })).toBeVisible();
  expect(inJune).toHaveLength(1);
  await keepScreen(page);

  const deleted = answerCommand(page, {
    command: "deleteAid",
    arguments: [id],
    answer: AID_DELETED,
  });
  answerCommand(page, { command: "readFinancing", arguments: [null], answer: AID_DELETED });
  await aid.getByRole("button", { name: "Actions de Aide exemple" }).click();
  await page.getByRole("menuitem", { name: "Supprimer" }).click();
  await expect(rowOf(page, "Aide exemple")).toHaveCount(0);
  await expect(selectOf(page, "Apport")).toHaveAttribute("aria-current", "true");
  await expect(banner(page)).toContainText(`Aide supprimée${NNBSP}: Aide exemple.`);
  expect(deleted).toHaveLength(1);
  await checkScreen(page);

  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "forecast_financing", id }],
    answer: null,
  });
  answerCommand(page, { command: "readFinancing", arguments: [null], answer: AID_BACK });
  await banner(page).getByRole("button", { name: "Annuler" }).click();
  await expect(rowOf(page, "Aide exemple")).toContainText("versée en juin, rien à rembourser");
  expect(undone).toHaveLength(1);
});

test("CPT-27.13 AC5: the own contribution typed 9 000 changes what is left at the start, -1 refused on its field; a loan added is listed and selected", async ({
  page,
}) => {
  answerTheFinancing(page);
  answerCommand(page, {
    command: "readLoan",
    arguments: [LOAN_ADDED.loan.id, null],
    answer: LOAN_ADDED.loan,
  });
  await openScreen(page, {
    screen: Screen.Forecast,
    state: "financing-own",
    path: Path.ForecastFinancing,
  });
  const own = inspectorOf(page, "Apport").getByRole("textbox", { name: "Montant" });

  const refused = failCommand(page, {
    command: "changeOwnContribution",
    arguments: ["-1"],
    refusal: OWN_REFUSED,
  });
  await own.fill("-1");
  await own.blur();
  await expect(own).toHaveAccessibleDescription("Écris une valeur de 0 ou plus.");
  expect(refused).toHaveLength(1);

  const changed = answerCommand(page, {
    command: "changeOwnContribution",
    arguments: ["9000"],
    answer: OWN_9000,
  });
  await own.fill("9000");
  await own.blur();
  await expect(rowOf(page, "Apport")).toContainText(`9${NNBSP}000${NBSP}€`);
  await expect(
    mainOf(page).locator(".ui-line").filter({ hasText: "Reste sur le compte au départ" }),
  ).toContainText(`8${NNBSP}850${NBSP}€`);
  expect(changed).toHaveLength(1);
  await checkScreen(page);

  await listOf(page).getByRole("button", { name: "Ajouter un prêt ou une aide" }).click();
  await page.getByRole("menu").getByRole("menuitem", { name: "Un prêt" }).click();
  const sheet = page.getByRole("dialog", { name: "Ajouter un prêt" });
  await sheet.getByRole("textbox", { name: "Nom" }).fill("Crédit exemple");
  await checkScreen(page);
  const added = answerCommand(page, {
    command: "addLoan",
    arguments: [
      {
        name: "Crédit exemple",
        amount: "0",
        yearlyRate: "0",
        months: 60,
        deferral: 0,
        source: "to_estimate",
        note: null,
      },
    ],
    answer: LOAN_ADDED,
  });
  await sheet.getByRole("button", { name: "Ajouter" }).click();
  await expect(selectOf(page, "Crédit exemple")).toHaveAttribute("aria-current", "true");
  await expect(
    inspectorOf(page, "Crédit exemple").getByRole("textbox", { name: "Durée" }),
  ).toHaveValue("60");
  expect(added).toHaveLength(1);
});
