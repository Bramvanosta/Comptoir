import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import type {
  RecipeOnItsPage,
  ShownAppliance,
  StepCostsOnItsPage,
  StepOnItsPage,
} from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { aCategory } from "../testing/category-builder.ts";
import { answerCommand, commandsCalledBy, failCommand } from "../testing/command-answers.ts";
import { COUNTING_EVERY_PART } from "../testing/counted-parts.ts";
import {
  fullCostOfTheEntremets,
  STEP_COSTS_OF_THE_ENTREMETS,
  STEPS_OF_THE_ENTREMETS,
  STEPS_OF_THE_TART,
  stepCostsOfTheTart,
  UNKNOWN_OVEN,
  written,
} from "../testing/full-costs-of-the-mockup.ts";
import { aRecipe, aStep } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage, type RecipePageHeld } from "../testing/recipe-page-answered.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { withoutPointerEvents } from "../testing/without-pointer-events.ts";

// Examples, on the fictional tart and entremets of the mockups of M2 (Recette-etape-appareil,
// Recette-etape-inconnu, Recette-etape-creer-appareil): the core is the test's, in the stage, and
// every value it writes is a literal here, as the core writes it.

const NBSP = " ";
const NNBSP = " ";
const TARTS = aCategory().build();
const ENTREMETS = aCategory()
  .withId("00000000-0000-4000-8000-0000000003e4")
  .named("Entremets")
  .build();
const TART_ID = "00000000-0000-4000-8000-0000000007a1";
const ENTREMETS_ID = "00000000-0000-4000-8000-0000000007b1";

/** An appliance of the venue as the core lists it, its power in kW and its utilisation in %. */
const applianceOf = (
  idEnd: string,
  name: string,
  power: string,
  utilisation: string,
): ShownAppliance => ({
  id: `00000000-0000-4000-8000-0000000005${idEnd}`,
  name,
  power: `${power}${NBSP}kW`,
  powerValue: power.replace(",", "."),
  utilisation: `${utilisation}${NBSP}%`,
  utilisationValue: utilisation,
  icon: "flame",
});

// The four appliances of the venue of the mockups, in the order of their names, as the core lists them.
const MIXER = applianceOf("c3", "Batteur mélangeur", "0,8", "100");
const BLAST_CHILLER = applianceOf("c4", "Cellule de refroidissement", "1,2", "100");
const FAN_OVEN = applianceOf("c1", "Four ventilé", "6", "60");
const INDUCTION_HOB = applianceOf("c2", "Plaque à induction", "3,5", "100");
const APPLIANCES = [MIXER, BLAST_CHILLER, FAN_OVEN, INDUCTION_HOB];

const TART_TOTALS = "40 min de travail, 25 min de Four ventilé, 2 h de repos";
const tart = (steps: readonly StepOnItsPage[], totals: string): RecipeOnItsPage =>
  aRecipe().withId(TART_ID).inCategory(TARTS).withSteps(steps, totals).build();
const TART = tart(STEPS_OF_THE_TART, TART_TOTALS);

const ENTREMETS_TOTALS = "30 min de travail, 35 min de Four à sole";
const entremets = (steps: readonly StepOnItsPage[], totals: string): RecipeOnItsPage =>
  aRecipe()
    .withId(ENTREMETS_ID)
    .named("Entremets framboise pistache")
    .inCategory(ENTREMETS)
    .withSteps(steps, totals)
    .build();
const ENTREMETS_RECIPE = entremets(STEPS_OF_THE_ENTREMETS, ENTREMETS_TOTALS);

/** A step of the fixtures by its place, from 0. */
function stepAt(steps: readonly StepOnItsPage[], place: number): StepOnItsPage {
  const step = steps[place];
  if (step === undefined) {
    throw new Error(`No step at ${place}.`);
  }
  return step;
}
const BAKING = stepAt(STEPS_OF_THE_TART, 1);
const DECK_BAKING = stepAt(STEPS_OF_THE_ENTREMETS, 2);

async function openTheRecipe(page: Page, state: string, held: RecipePageHeld): Promise<void> {
  answerTheRecipePage(page, held);
  answerCommand(page, { command: "listAppliances", arguments: [], answer: APPLIANCES });
  await openScreen(page, {
    screen: Screen.RecipeEditing,
    state,
    path: generatePath(Path.Recipe, { id: held.recipe.id }),
  });
}

const openTheTart = (page: Page, state: string) =>
  openTheRecipe(page, state, {
    recipe: TART,
    cost: aRecipeCost().of(TART).build(),
    categories: [TARTS],
  });

const openTheEntremets = (page: Page, state: string) =>
  openTheRecipe(page, state, {
    recipe: ENTREMETS_RECIPE,
    cost: aRecipeCost().of(ENTREMETS_RECIPE).build(),
    categories: [ENTREMETS],
    fullCost: fullCostOfTheEntremets(ENTREMETS_ID),
    stepCosts: STEP_COSTS_OF_THE_ENTREMETS,
  });

const timesOf = (page: Page, number: string) =>
  page.getByRole("button", { name: new RegExp(`^Temps de l'étape ${number}\\s:`, "u") });
const popUpOf = (page: Page, number: string) =>
  page.getByRole("button", { name: new RegExp(`^Appareil de l'étape ${number}\\s:`, "u") });
const chooserOf = (page: Page, number: string) =>
  page.getByRole("dialog", { name: `Appareil de l'étape ${number}` });
const searchOf = (page: Page, number: string) =>
  chooserOf(page, number).getByRole("combobox", { name: "Chercher ou créer un appareil" });
const stepRow = (page: Page, number: string) =>
  page
    .getByRole("list", { name: "Étapes de la recette" })
    .locator("li.ui-step")
    .filter({ has: page.locator(".ui-step-number", { hasText: new RegExp(`^${number}$`, "u") }) });
const stepsHeading = (page: Page) => page.getByRole("heading", { name: /^Étapes/u });
const timesInTheInspector = (page: Page) =>
  page.getByRole("region", { name: "Les temps" }).locator(".ui-line");

/** The costs of the steps of the tart once step 2 bakes on the induction hob, with labour. */
function stepCostsOnTheHob(): StepCostsOnItsPage {
  const costs = stepCostsOfTheTart(COUNTING_EVERY_PART);
  return {
    steps: costs.steps.map((cost) =>
      cost.id === BAKING.id
        ? {
            ...cost,
            energy: { shown: written("Énergie 0,36 €"), isMissing: false },
            energyLine: written(`Énergie 0,36 € : 3,5${NBSP}kW × 25 min × 100 % × 0,25 € le kWh`),
          }
        : cost,
    ),
    heading: written(
      "6, avec 40 min de travail à 13,33 €, 25 min de Plaque à induction à 0,36 € et 2 h de repos",
    ),
    times: [
      costs.times[0] ?? { labelShown: "", detailShown: "", valueShown: "" },
      {
        labelShown: "Plaque à induction",
        detailShown: written("0,36 € d'énergie"),
        valueShown: "25 min",
      },
      costs.times[2] ?? { labelShown: "", detailShown: "", valueShown: "" },
    ],
  };
}

test("CPT-11.7 AC2: the pop-up of step 2 opens the appliances of the venue with their power and utilisation, the current one chosen; « plaque » and Enter make the step use the induction hob, and its energy, the heading and the cost panel follow", async ({
  page,
}) => {
  await openTheTart(page, "step-appliance");
  await timesOf(page, "2").click();
  // The page scrolled to its steps, as the mockup shows it: the popover drops under the pop-up.
  await stepsHeading(page).evaluate((heading) => heading.scrollIntoView({ block: "start" }));
  await popUpOf(page, "2").click();

  const chooser = chooserOf(page, "2");
  await expect(searchOf(page, "2")).toBeFocused();
  await expect(searchOf(page, "2")).toHaveAttribute("placeholder", "Chercher ou créer un appareil");
  const options = chooser.getByRole("option");
  await expect(options).toHaveText([
    written(`Batteur mélangeur0,8${NBSP}kW, 100 % d'utilisation`),
    written(`Cellule de refroidissement1,2${NBSP}kW, 100 % d'utilisation`),
    written(`Four ventilé6${NBSP}kW, 60 % d'utilisationchoisi`),
    written(`Plaque à induction3,5${NBSP}kW, 100 % d'utilisation`),
  ]);
  await expect(chooser.getByRole("option", { selected: true })).toContainText("Four ventilé");
  await expect(chooser).toContainText("↑ ↓ pour choisir⏎ pour retenir");
  await keepScreen(page);

  // The arrows walk the list, round from one end to the other.
  await page.keyboard.press("ArrowDown");
  await expect(chooser.getByRole("option", { selected: true })).toContainText("Plaque");
  await page.keyboard.press("ArrowDown");
  await expect(chooser.getByRole("option", { selected: true })).toContainText("Batteur");

  const onTheHob = aStep("02", "2", BAKING.text, {
    appliance: ["Plaque à induction", ["25", "25 min"]],
  });
  const sent = answerCommand(page, {
    command: "changeStep",
    arguments: [TART_ID, BAKING.id, { applianceId: INDUCTION_HOB.id, applianceTime: "25" }],
    answer: onTheHob,
  });
  const steps = STEPS_OF_THE_TART.map((step) => (step.id === BAKING.id ? onTheHob : step));
  answerCommand(page, {
    command: "readRecipe",
    arguments: [TART_ID],
    answer: tart(steps, "40 min de travail, 25 min de Plaque à induction, 2 h de repos"),
  });
  const costsRead = answerCommand(page, {
    command: "readStepCosts",
    arguments: [TART_ID, COUNTING_EVERY_PART],
    answer: stepCostsOnTheHob(),
  });

  await searchOf(page, "2").fill("plaque");
  await expect(options).toHaveText([
    written(`Plaque à induction3,5${NBSP}kW, 100 % d'utilisation`),
    `Créer l'appareil «${NNBSP}plaque${NNBSP}»Aucun appareil de ce nom`,
  ]);
  await page.keyboard.press("Enter");

  await expect(chooser).toBeHidden();
  await expect.poll(() => sent.length).toBe(1);
  await expect.poll(() => costsRead.length).toBeGreaterThan(0);
  await expect(popUpOf(page, "2")).toHaveText("Plaque à induction");
  await expect(popUpOf(page, "2")).toBeFocused();
  await expect(stepRow(page, "2").locator(".recipe-step-energy")).toHaveText(
    written(`Énergie 0,36 € : 3,5${NBSP}kW × 25 min × 100 % × 0,25 € le kWh`),
  );
  await expect(stepsHeading(page)).toHaveText(
    written(
      "Étapes 6, avec 40 min de travail à 13,33 €, 25 min de Plaque à induction à 0,36 € et 2 h de repos",
    ),
  );
  await expect(timesInTheInspector(page).nth(1)).toHaveText(
    written("Plaque à induction0,36 € d'énergie25 min"),
  );
});

test("CPT-11.7 AC3: step 3 of the entremets, on a name the venue does not have, shows its tag and its pop-up in the warning and the callout of the core, with Choisir l'appareil and Créer « Four à sole »", async ({
  page,
}) => {
  await openTheEntremets(page, "step-unknown");

  // A role named by a pattern that holds an apostrophe is not chained: the row is.
  const tag = stepRow(page, "3").locator(".recipe-step-times .ui-tag").first();
  await expect(tag).toHaveText("Four à sole 35 min");
  await expect(tag).toHaveAttribute("data-tone", "warn");
  await timesOf(page, "3").click();

  await expect(popUpOf(page, "3")).toHaveText("Four à sole");
  await expect(popUpOf(page, "3")).toHaveAttribute("data-warned", "");
  const callout = stepRow(page, "3").locator(".ui-callout");
  await expect(callout.locator("p")).toHaveText(UNKNOWN_OVEN.said);
  await expect(callout.getByRole("button")).toHaveText([
    "Choisir l'appareil",
    `Créer «${NNBSP}Four à sole${NNBSP}»`,
  ]);
  await expect(stepRow(page, "3").locator(".recipe-step-energy")).toHaveCount(0);
  await expect(stepsHeading(page)).toHaveText(
    written("Étapes 3, avec 30 min de travail à 10,00 € et 35 min d'appareil inconnu"),
  );
  await keepScreen(page);

  await callout.getByRole("button", { name: "Choisir l'appareil" }).click();
  await expect(searchOf(page, "3")).toBeFocused();
  // No appliance of the venue is the step's.
  await expect(chooserOf(page, "3").getByText("choisi", { exact: true })).toHaveCount(0);
  await page.keyboard.press("Escape");
  await expect(chooserOf(page, "3")).toBeHidden();
  await expect(popUpOf(page, "3")).toBeFocused();
  // Its own Escape closes the popover alone, the form of the times open.
  await expect(callout).toBeVisible();
});

test("CPT-11.7 AC4: Créer « Four à sole » with 9 kW says the energy of the step as the core writes it; Créer makes the appliance, the step uses it and the callout leaves; a power refused is said on its field", async ({
  page,
}) => {
  await openTheEntremets(page, "step-create-appliance");
  const deckOven = applianceOf("c5", "Four à sole", "9", "100");
  const utilisation = `100${NBSP}%`;
  answerCommand(page, {
    command: "checkApplianceEnergy",
    arguments: [{ power: "9 kW", utilisation, time: "35" }],
    answer: {
      said: written(`Énergie de l'étape${NNBSP}: 9${NBSP}kW × 35 min × 100 % × 0,25 € = 1,31 €`),
      isMissing: false,
    },
  });
  failCommand(page, {
    command: "checkApplianceEnergy",
    arguments: [{ power: "0", utilisation, time: "35" }],
    refusal: {
      kind: "invalid_input",
      message: "An example of a message.",
      data: { field: "power", reason: "not_above_zero" },
    },
  });
  failCommand(page, {
    command: "createAppliance",
    arguments: [{ name: "Four à sole", power: "0", utilisation }],
    refusal: {
      kind: "invalid_input",
      message: "An example of a message.",
      data: { field: "power", reason: "not_above_zero" },
    },
  });

  await timesOf(page, "3").click();
  await stepRow(page, "3")
    .getByRole("button", { name: `Créer «${NNBSP}Four à sole${NNBSP}»` })
    .click();
  const chooser = chooserOf(page, "3");
  await expect(chooser).toContainText(
    `Créer l'appareil «${NNBSP}Four à sole${NNBSP}»Aucun appareil de ce nom`,
  );
  const power = chooser.getByRole("textbox", { name: "Puissance" });
  await expect(power).toBeFocused();
  await expect(chooser.getByRole("textbox", { name: "Utilisation" })).toHaveValue(utilisation);

  await power.fill("9 kW");
  await expect(chooser.locator(".appliance-creation-energy")).toHaveText(
    written(`Énergie de l'étape${NNBSP}: 9${NBSP}kW × 35 min × 100 % × 0,25 € = 1,31 €`),
  );
  await keepScreen(page);

  await power.fill("0");
  await chooser.getByRole("button", { name: "Créer", exact: true }).click();
  await expect(power).toHaveAccessibleDescription(
    "Écris une puissance au-dessus de zéro, comme 6 kW.",
  );
  await expect(power).toBeFocused();
  await power.fill("9 kW");

  const made = answerCommand(page, {
    command: "createAppliance",
    arguments: [{ name: "Four à sole", power: "9 kW", utilisation }],
    answer: deckOven,
  });
  const linked = aStep("13", "3", DECK_BAKING.text, {
    appliance: ["Four à sole", ["35", "35 min"]],
  });
  const sent = answerCommand(page, {
    command: "changeStep",
    arguments: [ENTREMETS_ID, DECK_BAKING.id, { applianceId: deckOven.id, applianceTime: "35" }],
    answer: linked,
  });
  answerCommand(page, {
    command: "readRecipe",
    arguments: [ENTREMETS_ID],
    answer: ENTREMETS_RECIPE,
  });
  const energyLine = written(`Énergie 1,31 € : 9${NBSP}kW × 35 min × 100 % × 0,25 € le kWh`);
  answerCommand(page, {
    command: "readStepCosts",
    arguments: [ENTREMETS_ID, COUNTING_EVERY_PART],
    answer: {
      ...STEP_COSTS_OF_THE_ENTREMETS,
      steps: STEP_COSTS_OF_THE_ENTREMETS.steps.map((cost) =>
        cost.id === DECK_BAKING.id
          ? {
              ...cost,
              unknownAppliance: null,
              energy: { shown: written("Énergie 1,31 €"), isMissing: false },
              energyLine,
            }
          : cost,
      ),
      heading: written("3, avec 30 min de travail à 10,00 € et 35 min de Four à sole à 1,31 €"),
    },
  });

  await chooser.getByRole("button", { name: "Créer", exact: true }).click();

  await expect(chooser).toBeHidden();
  expect(made).toHaveLength(1);
  await expect.poll(() => sent.length).toBe(1);
  await expect(stepRow(page, "3").locator(".ui-callout")).toHaveCount(0);
  await expect(stepRow(page, "3").locator(".recipe-step-energy")).toHaveText(energyLine);
  await expect(popUpOf(page, "3")).not.toHaveAttribute("data-warned");
  await expect(popUpOf(page, "3")).toBeFocused();
  // Created, then linked to the step, then the recipe and what its steps cost read again.
  expect(
    commandsCalledBy(page).filter((command) =>
      ["create_appliance", "change_step", "read_recipe"].includes(command),
    ),
  ).toEqual(["read_recipe", "create_appliance", "create_appliance", "change_step", "read_recipe"]);
});

test("High Sierra: without pointer events, the appliance the pointer moves over is the one Enter would choose", async ({
  page,
}) => {
  await withoutPointerEvents(page);
  await openTheTart(page, "step-appliance");
  await timesOf(page, "2").click();
  await popUpOf(page, "2").click();
  const chooser = chooserOf(page, "2");
  await expect(chooser.getByRole("option", { selected: true })).toContainText("Four ventilé");

  await chooser.getByRole("option", { name: /^Batteur mélangeur/u }).hover();

  await expect(chooser.getByRole("option", { selected: true })).toContainText("Batteur");
});
