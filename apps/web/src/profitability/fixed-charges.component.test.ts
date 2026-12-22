import type { Locator, Page } from "@playwright/test";
import type { ShownFixedCharge, ShownFixedCharges } from "../api/bindings.ts";
import { MenuItem } from "../shell/menu-items.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import { chooseInTheMenu } from "../testing/menu-chosen.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import {
  ACCOUNTANT,
  answerTheVenueScreen,
  chargeAmount,
  INSURANCE,
  THE_CHARGES,
  WATER,
  workshopOf,
} from "../testing/venue-of-the-mockup.ts";

// Examples, on the fictional venue of the mockups `Etablissement` and `Rentabilite-charge-nouvelle`
// on 1 December 2026: the core is the test's, in the stage.

const mainOf = (page: Page) => page.getByRole("main");
const inspectorOf = (page: Page) => page.getByRole("region", { name: "Charge fixe" });

/** The section of the charges in the content. */
const chargesOf = (page: Page) =>
  mainOf(page)
    .locator(".ui-section")
    .filter({ has: page.getByRole("heading", { level: 2, name: "Charges fixes", exact: true }) });

const tableOf = (page: Page) => mainOf(page).getByRole("table", { name: "Charges fixes" });

/** The figure of the hourly cost of the workshop, in the head of the content. */
const workshopFigure = (page: Page) => mainOf(page).locator(".venue-head .ui-figure");

/** The row of a charge in the table, by its name. */
const rowOf = (page: Page, name: string): Locator =>
  tableOf(page)
    .locator("tbody tr")
    .filter({ has: page.locator(".ui-row-text > b", { hasText: new RegExp(`^${name}$`, "u") }) });

const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });

/** The charges of the mockup with one charge more, or one changed, in the order of their names. */
function chargesWith(
  charges: readonly ShownFixedCharge[],
  total: string,
  perHour: string,
): ShownFixedCharges {
  return {
    ...THE_CHARGES,
    totalPerMonth: `${total} €`,
    totalSaid: `${total} € par mois`,
    charges: [...charges].sort((one, other) => one.name.localeCompare(other.name, "fr")),
    workshopHourlyCost: workshopOf(total, perHour),
  };
}

/** The charges of the mockup with one of them replaced. */
const replacing = (charge: ShownFixedCharge): ShownFixedCharge[] =>
  THE_CHARGES.charges.map((one) => (one.id === charge.id ? charge : one));

/** "Entretien des machines", 420,00 € a year from 1 December 2026, as the core writes it. */
const MAINTENANCE: ShownFixedCharge = {
  id: "00000000-0000-4000-8000-000000012908",
  name: "Entretien des machines",
  perMonth: "35,00 €",
  said: "420,00 € par an",
  amounts: [
    chargeAmount("00000000-0000-4000-8000-000000012909", {
      date: "2026-12-01",
      day: "1er déc. 2026",
      value: "420,00",
      period: "year",
      perMonth: "35,00",
    }),
  ],
};

/** Answers the check of an amount as it is typed: its amount per month as the core writes it. */
function answerTheCheck(page: Page, amount: string, period: "month" | "year", perMonth: string) {
  return answerCommand(page, {
    command: "checkFixedChargeAmount",
    arguments: [{ amount, period }],
    answer: { perMonth: `${perMonth} €`, said: `${perMonth} € par mois` },
  });
}

test("CPT-12.9 AC1, CPT-35: on the example data of 1 December 2026, the table lists the seven charges, each its name, its amount and its period, its share per month and its day, their total, 1 035 € a month, and Ajouter une charge", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "charges" });

  const charges = chargesOf(page);
  await expect(charges.locator(".ui-section-meta")).toHaveText("1 035 € par mois");
  await expect(tableOf(page).locator("thead th")).toHaveText([
    "Charge",
    "Montant",
    "Part par mois",
    "Depuis le",
  ]);
  await expect(tableOf(page).locator("tbody tr")).toHaveText([
    "Abonnements35,00 €par mois35,00 €1er sept. 2026",
    "Assurance576,00 €par an48,00 €1er sept. 2026",
    "Banque et terminal90,00 € par mois avant100,00 €par mois100,00 €1er nov. 2026",
    "Eau22,00 €par mois22,00 €1er sept. 2026",
    "Électricité55,00 €par mois55,00 €1er sept. 2026",
    "Expert-comptable1 140,00 €par an95,00 €1er sept. 2026",
    "Loyer du laboratoire680,00 €par mois680,00 €1er sept. 2026",
  ]);
  await expect(charges.getByRole("button", { name: "Ajouter une charge" })).toBeVisible();
  // Every charge carries the same badge: a charge has no icon of its own.
  await expect(tableOf(page).locator(".ui-badge")).toHaveCount(7);
  await expect(workshopFigure(page)).toHaveText("9,00 € de l'heure");
  await checkScreen(page);
});

test("CPT-12.9 AC2, CPT-39: Entretien des machines, 420,00 € par an from 1er déc. 2026, shows 35,00 € par mois as it is typed; added, its row shows 35,00 € with 420,00 € par an, the total 1 070 € par mois and the workshop 9,30 €", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "new-charge" });
  const charges = chargesOf(page);

  await mainOf(page).getByRole("button", { name: "Nouvelle charge" }).click();
  const form = inspectorOf(page).getByRole("form", { name: "Nouvelle charge" });
  const name = form.getByRole("textbox", { name: "Nom" });
  const amount = form.getByRole("textbox", { name: "Montant" });
  const date = form.getByRole("textbox", { name: "À partir du" });
  await expect(name).toBeFocused();
  // While the charge is created, no row is selected: the row that adds is drawn as selected.
  await expect(tableOf(page).locator('tbody tr[aria-current="true"]')).toHaveCount(0);
  await expect(charges.locator(".ui-table-add")).toHaveAttribute("data-active", "");
  await expect(date).toHaveValue("1er déc. 2026");
  await expect(form.getByRole("radio", { name: "par mois" })).toHaveAttribute(
    "aria-checked",
    "true",
  );

  const monthly = answerTheCheck(page, "420,00 €", "month", "420,00");
  const yearly = answerTheCheck(page, "420,00 €", "year", "35,00");
  await name.fill("Entretien des machines");
  await amount.fill("420,00 €");
  await expect(date).toHaveAccessibleDescription("420,00 € par mois");
  await form.getByRole("radio", { name: "par an" }).click();
  await expect(date).toHaveAccessibleDescription("35,00 € par mois");
  expect(monthly.length).toBeGreaterThan(0);
  expect(yearly.length).toBeGreaterThan(0);
  await date.fill("1er déc. 2026");
  await name.focus();
  await keepScreen(page);

  const created = answerCommand(page, {
    command: "createFixedCharge",
    arguments: [
      { name: "Entretien des machines", amount: "420,00 €", period: "year", date: "1er déc. 2026" },
    ],
    answer: chargesWith([...THE_CHARGES.charges, MAINTENANCE], "1 070", "9,30"),
  });
  await form.getByRole("button", { name: "Ajouter la charge" }).click();

  await expect(form).toHaveCount(0);
  expect(created).toHaveLength(1);
  await expect(rowOf(page, "Entretien des machines")).toHaveText(
    "Entretien des machines420,00 €par an35,00 €1er déc. 2026",
  );
  // The charge created is the one selected, in the inspector.
  await expect(rowOf(page, "Entretien des machines")).toHaveAttribute("aria-current", "true");
  await expect(inspectorOf(page).getByRole("heading", { level: 2 })).toHaveText(
    "Entretien des machines",
  );
  await expect(charges.locator(".ui-section-meta")).toHaveText("1 070 € par mois");
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Établissement");
  await expect(mainOf(page)).toContainText("8 charges fixes, 1 070 € par mois");
  await expect(workshopFigure(page)).toHaveText("9,30 € de l'heure");
  await checkScreen(page);
});

test("CPT-12.9 AC3, CPT-35: the charge selected takes an amount from a day in the inspector, has it corrected then removed, its lines, the total and the workshop showing what the core answers", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "charge-opened" });
  const charges = chargesOf(page);

  await rowOf(page, "Assurance").click();
  const opened = inspectorOf(page);
  await expect(opened.getByRole("heading", { level: 2 })).toHaveText("Assurance");
  await expect(opened.locator(".venue-inspector-subtitle")).toHaveText(
    "576,00 € par an depuis le 1er sept. 2026",
  );
  await expect(opened.getByRole("heading", { level: 3 })).toHaveText([
    "La charge",
    "Montants1",
    "Changer à partir d'une date",
  ]);
  const name = opened.getByRole("textbox", { name: "Nom" });
  await expect(name).toHaveValue("Assurance");
  await expect(opened.locator(".ui-line")).toHaveText(["576,00 € par andepuis le 1er sept. 2026"]);

  // An amount from a day: 600,00 € a year from today.
  const added = { id: "00000000-0000-4000-8000-000000012912", value: "600,00" };
  const raised = (value: string, perMonth: string): ShownFixedCharge => {
    const latest = chargeAmount(added.id, {
      date: "2026-12-01",
      day: "1er déc. 2026",
      value,
      period: "year",
      perMonth,
    });
    const [first] = INSURANCE.amounts;
    return {
      ...INSURANCE,
      perMonth: latest.perMonth,
      said: latest.label,
      amounts: [
        latest,
        ...(first === undefined
          ? []
          : [{ ...first, held: "du 1er sept. au 30 nov.", standing: "past" as const }]),
      ],
    };
  };
  answerTheCheck(page, "600,00 €", "month", "600,00");
  answerTheCheck(page, "600,00 €", "year", "50,00");
  const addition = answerCommand(page, {
    command: "addFixedChargeAmount",
    arguments: [INSURANCE.id, { amount: "600,00 €", period: "year", date: "1er déc. 2026" }],
    answer: chargesWith(replacing(raised("600,00", "50,00")), "1 037", "9,02"),
  });
  const newAmount = opened.getByRole("form", { name: "Changer à partir d'une date" });
  await expect(newAmount.getByRole("textbox", { name: "À partir du" })).toHaveAccessibleDescription(
    "Les mois d'avant gardent leur montant.",
  );
  await newAmount.getByRole("textbox", { name: "Montant" }).fill("600,00 €");
  await newAmount.getByRole("radio", { name: "par an" }).click();
  await expect(newAmount.getByRole("textbox", { name: "À partir du" })).toHaveAccessibleDescription(
    "50,00 € par mois",
  );
  await keepScreen(page);
  await newAmount.getByRole("button", { name: "Ajouter le montant" }).click();

  expect(addition).toHaveLength(1);
  await expect(opened.locator(".ui-line")).toHaveText([
    "600,00 € par andepuis le 1er déc. 2026",
    "576,00 € par andu 1er sept. au 30 nov.",
  ]);
  await expect(newAmount.getByRole("textbox", { name: "Montant" })).toHaveValue("");
  await expect(charges.locator(".ui-section-meta")).toHaveText("1 037 € par mois");
  await expect(workshopFigure(page)).toHaveText("9,02 € de l'heure");

  // The amount corrected in place.
  const correction = answerCommand(page, {
    command: "correctFixedChargeAmount",
    arguments: [INSURANCE.id, added.id, { amount: "660,00 €", period: "year" }],
    answer: chargesWith(replacing(raised("660,00", "55,00")), "1 042", "9,06"),
  });
  await opened.getByRole("button", { name: "Corriger 600,00 € par an" }).click();
  const corrected = opened.getByRole("form", { name: "Correction de 600,00 € par an" });
  const corrective = corrected.getByRole("textbox", { name: "Montant" });
  await expect(corrective).toBeFocused();
  await expect(corrective).toHaveValue("600,00\u00a0€");
  await corrective.fill("660,00 €");
  await corrected.getByRole("button", { name: "Corriger" }).click();

  expect(correction).toHaveLength(1);
  await expect(corrected).toHaveCount(0);
  await expect(opened.locator(".ui-line").first()).toHaveText(
    "660,00 € par andepuis le 1er déc. 2026",
  );
  await expect(charges.locator(".ui-section-meta")).toHaveText("1 042 € par mois");
  await expect(workshopFigure(page)).toHaveText("9,06 € de l'heure");

  // The amount removed at once: the charge is back to its amount of September.
  const removal = answerCommand(page, {
    command: "removeFixedChargeAmount",
    arguments: [INSURANCE.id, added.id],
    answer: THE_CHARGES,
  });
  await opened.getByRole("button", { name: "Retirer 660,00 € par an" }).click();

  expect(removal).toHaveLength(1);
  await expect(opened.locator(".ui-line")).toHaveText(["576,00 € par andepuis le 1er sept. 2026"]);
  await expect(charges.locator(".ui-section-meta")).toHaveText("1 035 € par mois");
  await expect(workshopFigure(page)).toHaveText("9,00 € de l'heure");

  await checkScreen(page);
});

test("CPT-12.9 AC3, CPT-35: the charge selected is renamed on Return in the inspector, its row showing the name the core answers", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "charge-renamed" });

  await rowOf(page, "Assurance").click();
  const name = inspectorOf(page).getByRole("textbox", { name: "Nom" });
  const renamed = { ...INSURANCE, name: "Assurance du local" };
  const renaming = answerCommand(page, {
    command: "renameFixedCharge",
    arguments: [INSURANCE.id, { name: "Assurance du local" }],
    answer: chargesWith(replacing(renamed), "1 035", "9,00"),
  });
  await name.fill("Assurance du local");
  await name.press("Enter");
  await expect.poll(() => renaming.length).toBe(1);

  await expect(rowOf(page, "Assurance du local")).toHaveText(
    "Assurance du local576,00 €par an48,00 €1er sept. 2026",
  );
  await expect(rowOf(page, "Assurance du local")).toHaveAttribute("aria-current", "true");
  await expect(inspectorOf(page).getByRole("heading", { level: 2 })).toHaveText(
    "Assurance du local",
  );
  expect(renaming).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-12.9 AC4: Supprimer la charge deletes the charge at once behind the banner, the charges read again; Annuler has the core bring it back from the journal, and the banner closed sends nothing more", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "charge-deleted" });
  const charges = chargesOf(page);
  const withoutWater = chargesWith(
    THE_CHARGES.charges.filter(({ id }) => id !== WATER.id),
    "1 013",
    "8,81",
  );
  const deletion = answerCommand(page, {
    command: "deleteFixedCharge",
    arguments: [WATER.id],
    answer: withoutWater,
  });
  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "fixed_charge", id: WATER.id }],
    answer: null,
  });
  // Once the deletion is answered, the screen reads the charges again.
  answerCommand(page, { command: "listFixedCharges", arguments: [], answer: withoutWater });

  await rowOf(page, "Eau").click();
  await inspectorOf(page).getByRole("button", { name: "Supprimer la charge" }).click();

  await expect(rowOf(page, "Eau")).toHaveCount(0);
  await expect(banner(page)).toContainText("Charge fixe supprimée : Eau.");
  await expect.poll(() => deletion.length).toBe(1);
  await expect(charges.locator(".ui-section-meta")).toHaveText("1 013 € par mois");
  await expect(workshopFigure(page)).toHaveText("8,81 € de l'heure");
  await keepScreen(page);
  answerCommand(page, { command: "listFixedCharges", arguments: [], answer: THE_CHARGES });
  await page.getByRole("button", { name: "Annuler", exact: true }).click();

  await expect(banner(page)).toHaveCount(0);
  await expect(rowOf(page, "Eau")).toBeVisible();
  await expect(rowOf(page, "Eau")).toBeFocused();
  await expect(rowOf(page, "Eau")).toHaveAttribute("aria-current", "true");
  await expect(charges.locator(".ui-section-meta")).toHaveText(THE_CHARGES.totalSaid);
  expect(undone).toHaveLength(1);

  answerCommand(page, { command: "listFixedCharges", arguments: [], answer: withoutWater });
  // ⌘⌫ deletes the charge selected, the row having the focus.
  await rowOf(page, "Eau").click();
  await chooseInTheMenu(page, MenuItem.Delete);
  await expect(rowOf(page, "Eau")).toHaveCount(0);
  await expect.poll(() => deletion.length).toBe(2);
  await page.getByRole("button", { name: "Fermer", exact: true }).click();

  await expect(banner(page)).toHaveCount(0);
  await expect(rowOf(page, "Eau")).toHaveCount(0);
  await expect(charges.locator(".ui-section-meta")).toHaveText("1 013 € par mois");
  await expect(workshopFigure(page)).toHaveText("8,81 € de l'heure");
  expect(deletion).toHaveLength(2);
  expect(undone).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-12.9 AC5: a name taken, an amount below zero and a day not read are each said on their field, which takes the focus, and nothing is written", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "charge-refused" });
  const charges = chargesOf(page);
  await charges.getByRole("button", { name: "Ajouter une charge" }).click();
  const form = inspectorOf(page).getByRole("form", { name: "Nouvelle charge" });
  const name = form.getByRole("textbox", { name: "Nom" });
  const amount = form.getByRole("textbox", { name: "Montant" });
  const date = form.getByRole("textbox", { name: "À partir du" });
  answerTheCheck(page, "10", "month", "10,00");
  failCommand(page, {
    command: "checkFixedChargeAmount",
    arguments: [{ amount: "-5", period: "month" }],
    refusal: {
      kind: "invalid_input",
      message: "An amount of a fixed charge is zero or more.",
      data: { field: "amount", reason: "below_zero" },
    },
  });

  const taken = failCommand(page, {
    command: "createFixedCharge",
    arguments: [{ name: "assurance", amount: "10", period: "month", date: "1er déc. 2026" }],
    refusal: {
      kind: "fixed_charge_name_already_used",
      message:
        "The name is already used by another fixed charge, whatever its accents and the case of its letters.",
      data: { field: "name" },
    },
  });
  await name.fill("assurance");
  await amount.fill("10");
  await form.getByRole("button", { name: "Ajouter la charge" }).click();
  await expect(name).toHaveAccessibleDescription("Une autre charge porte déjà ce nom.");
  await expect(name).toHaveAttribute("aria-invalid", "true");
  await expect(name).toBeFocused();
  expect(taken).toHaveLength(1);

  const belowZero = failCommand(page, {
    command: "createFixedCharge",
    arguments: [{ name: "Divers", amount: "-5", period: "month", date: "1er déc. 2026" }],
    refusal: {
      kind: "invalid_input",
      message: "An amount of a fixed charge is zero or more.",
      data: { field: "amount", reason: "below_zero" },
    },
  });
  await name.fill("Divers");
  await amount.fill("-5");
  await form.getByRole("button", { name: "Ajouter la charge" }).click();
  await expect(amount).toHaveAccessibleDescription(
    "Écris un montant de zéro ou plus, comme 680,00 €.",
  );
  await expect(amount).toBeFocused();
  await expect(name).not.toHaveAttribute("aria-invalid");
  // An amount the core does not take writes nothing under the day.
  await expect(date).toHaveAccessibleDescription("");
  expect(belowZero).toHaveLength(1);

  const noDay = failCommand(page, {
    command: "createFixedCharge",
    arguments: [{ name: "Divers", amount: "10", period: "month", date: "31 nov." }],
    refusal: {
      kind: "invalid_input",
      message: "The day 31 nov. is not in the calendar.",
      data: { field: "date", reason: "not_a_day" },
    },
  });
  await amount.fill("10");
  await date.fill("31 nov.");
  await form.getByRole("button", { name: "Ajouter la charge" }).click();
  await expect(date).toHaveAccessibleDescription(
    /^10,00\s€ par mois Écris le jour comme 30 nov\. 2026, 30\/11\/2026 ou 30\/11\.$/u,
  );
  await expect(date).toBeFocused();
  expect(noDay).toHaveLength(1);
  await keepScreen(page);

  // Nothing written: the charges stay those the core read.
  await form.getByRole("button", { name: "Annuler" }).click();
  await expect(form).toHaveCount(0);
  await expect(tableOf(page).locator("tbody tr")).toHaveCount(7);
  await expect(charges.locator(".ui-section-meta")).toHaveText("1 035 € par mois");
  await expect(rowOf(page, ACCOUNTANT.name)).toBeVisible();
});

test("CPT-35: the first charge is selected as the page opens, the arrows move the selection, and the inspector follows it", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "charges-selected" });

  await expect(rowOf(page, "Abonnements")).toHaveAttribute("aria-current", "true");
  await expect(inspectorOf(page).getByRole("heading", { level: 2 })).toHaveText("Abonnements");
  await rowOf(page, "Abonnements").focus();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");

  await expect(rowOf(page, "Banque et terminal")).toBeFocused();
  await expect(rowOf(page, "Banque et terminal")).toHaveAttribute("aria-current", "true");
  const inspector = inspectorOf(page);
  await expect(inspector.getByRole("heading", { level: 2 })).toHaveText("Banque et terminal");
  await expect(inspector.locator(".venue-inspector-subtitle")).toHaveText(
    "100,00 € par mois depuis le 1er nov. 2026",
  );
  await expect(inspector.locator(".ui-line")).toHaveText([
    "100,00 € par moisdepuis le 1er nov. 2026",
    "90,00 € par moisdu 1er sept. au 31 oct.",
  ]);
  await keepScreen(page);
});

test("CPT-39: a row chosen while a charge is created closes the new charge and shows the charge chosen", async ({
  page,
}) => {
  answerTheVenueScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityVenue, state: "new-charge-left" });
  await mainOf(page).getByRole("button", { name: "Nouvelle charge" }).click();
  await expect(inspectorOf(page).getByRole("form", { name: "Nouvelle charge" })).toBeVisible();

  await rowOf(page, "Assurance").click();

  await expect(inspectorOf(page).getByRole("form", { name: "Nouvelle charge" })).toHaveCount(0);
  await expect(inspectorOf(page).getByRole("heading", { level: 2 })).toHaveText("Assurance");
  await expect(rowOf(page, "Assurance")).toHaveAttribute("aria-current", "true");
  await expect(chargesOf(page).locator(".ui-table-add")).not.toHaveAttribute("data-active");
});
