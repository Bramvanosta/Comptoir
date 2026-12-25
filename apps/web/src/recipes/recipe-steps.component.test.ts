import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import type {
  RecipeOnItsPage,
  ShownAppliance,
  ShownRecipeSheet,
  StepCostsOnItsPage,
  StepOnItsPage,
  TypedStepChange,
} from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { aCategory } from "../testing/category-builder.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  commandsCalledBy,
  failCommand,
  failToReachCommand,
} from "../testing/command-answers.ts";
import { COUNTING_EVERY_PART, COUNTING_NO_LABOUR } from "../testing/counted-parts.ts";
import { aRecipe, aStep } from "../testing/recipe-builder.ts";
import {
  ENERGY_OF_THE_BAKING,
  STEPS_OF_THE_TART,
  written,
} from "../testing/full-costs-of-the-mockup.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage, type RecipePageHeld } from "../testing/recipe-page-answered.ts";
import { boxOf } from "../testing/geometry.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional tart of the mockup (m1.html, view 3, the block Étapes): the core is
// the test's, in the stage. Every value the core writes is a literal here, as
// the core writes it (`src-tauri/tests/steps_on_its_page.rs` pins the same texts).
const MESSAGE = "An example of a message.";

const TARTS = aCategory().build();
const TART_ID = "00000000-0000-4000-8000-0000000007a1";

const ROLL = aStep(
  "01",
  "1",
  "Abaisser la pâte sucrée à 2,5 mm entre deux feuilles et la laisser reposer 10 minutes au froid. Détailler douze disques de 10 cm, foncer les cercles de 8 cm en chassant l'air dans les angles, puis araser le bord au couteau. Piquer le fond.",
  { workingTime: ["15", "15 min"] },
);
const BAKE = aStep(
  "02",
  "2",
  "Cuire à blanc à 160 °C, four ventilé, sur plaque perforée, jusqu'à une couleur blonde uniforme. Décercler à la sortie du four et laisser refroidir sur grille.",
  { appliance: ["Four", ["25", "25 min"]] },
);
const FILL = aStep(
  "03",
  "3",
  "Détendre la crème citron au fouet pour la lisser. Garnir chaque fond à ras bord à la poche, puis lisser à la spatule coudée.",
);
const TOTALS = "15 min de travail, 25 min de Four";

/** The oven of the venue the tests choose, an appliance as the core lists it. */
const OVEN: ShownAppliance = {
  id: "00000000-0000-4000-8000-0000000005c1",
  name: "Four",
  power: "6\u00a0kW",
  powerValue: "6",
  utilisation: "60\u00a0%",
  utilisationValue: "60",
  icon: "four",
};

/** Answers the appliances of the venue, the oven alone, from now on. */
const answerTheAppliances = (page: Page) =>
  answerCommand(page, { command: "listAppliances", arguments: [], answer: [OVEN] });

// The totals of the times of the steps as "Les temps" of the inspector shows them (CPT-14.3), each
// with what it costs, read from the costs of the steps, by the totals of the recipe they follow.
const TIMES_OF: Readonly<Record<string, readonly (readonly [string, string, string])[]>> = {
  [TOTALS]: [
    ["Travail", "5,00 € la fournée", "15 min"],
    ["Four", "0,38 € d'énergie", "25 min"],
  ],
  "25 min de travail, 30 min de Four, 2 h de repos": [
    ["Travail", "8,33 € la fournée", "25 min"],
    ["Four", "0,45 € d'énergie", "30 min"],
    ["Repos", "non compté", "2 h"],
  ],
  "25 min de Four": [["Four", "0,38 € d'énergie", "25 min"]],
  "15 min de travail": [["Travail", "5,00 € la fournée", "15 min"]],
};

// The heading of the steps the core writes, by the totals of the recipe it follows.
const HEADING_OF: Readonly<Record<string, string>> = {
  [TOTALS]: "3, avec 15 min de travail à 5,00 € et 25 min de Four à 0,38 €",
  "25 min de travail, 30 min de Four, 2 h de repos":
    "3, avec 25 min de travail à 8,33 €, 30 min de Four à 0,45 € et 2 h de repos",
  "25 min de Four": "3, avec 15 min de travail à 5,00 € et 25 min de Four à 0,38 €",
  "15 min de travail": "2, avec 15 min de travail à 5,00 €",
};

/** The costs of the steps that follow the totals given, none for none. */
function stepCostsFollowing(totals: string | null): StepCostsOnItsPage {
  return {
    steps: [],
    heading: totals === null ? "0" : written(HEADING_OF[totals] ?? ""),
    times: (totals === null ? [] : (TIMES_OF[totals] ?? [])).map(([label, detail, value]) => ({
      labelShown: label,
      detailShown: written(detail),
      valueShown: value,
    })),
  };
}

/** Answers the costs of the steps of the tart that follow the totals given, from now on. */
function answerTheTimes(page: Page, totals: string | null): void {
  for (const counted of [COUNTING_EVERY_PART, COUNTING_NO_LABOUR]) {
    answerCommand(page, {
      command: "readStepCosts",
      arguments: [TART_ID, counted],
      answer: stepCostsFollowing(totals),
    });
  }
}

const tartWith = (steps: readonly StepOnItsPage[], totals: string | null): RecipeOnItsPage =>
  aRecipe().withId(TART_ID).inCategory(TARTS).withSteps(steps, totals).build();

const TART = tartWith([ROLL, BAKE, FILL], TOTALS);
const THE_TART: RecipePageHeld = {
  recipe: TART,
  cost: aRecipeCost().of(TART).build(),
  categories: [TARTS],
  stepCosts: stepCostsFollowing(TOTALS),
};

const PATH_OF_THE_TART = generatePath(Path.Recipe, { id: TART_ID });

async function openTheTart(page: Page, state: string, held = THE_TART): Promise<void> {
  answerTheRecipePage(page, held);
  await openScreen(page, {
    screen: Screen.RecipeEditing,
    state,
    path: PATH_OF_THE_TART,
  });
}

/**
 * Answers the recipe read again after a write of a step with the recipe given, and the costs of
 * its steps that follow its totals, from now on.
 */
const answerTheReadAgain = (page: Page, recipe: RecipeOnItsPage) => {
  answerTheTimes(page, recipe.stepTotals);
  return answerCommand(page, { command: "readRecipe", arguments: [TART_ID], answer: recipe });
};

/** Answers the change of a step with the step given, from now on. */
const answerTheChange = (
  page: Page,
  step: StepOnItsPage,
  change: TypedStepChange,
  answer: StepOnItsPage,
) => answerCommand(page, { command: "changeStep", arguments: [TART_ID, step.id, change], answer });

const stepList = (page: Page) => page.getByRole("list", { name: "Étapes de la recette" });
const numbers = (page: Page) => stepList(page).locator(".ui-step-number");
const textOf = (page: Page, number: string) =>
  page.getByRole("textbox", { name: `Texte de l'étape ${number}`, exact: true });
const handleOf = (page: Page, number: string) =>
  page.getByRole("button", { name: `Déplacer l'étape ${number}`, exact: true });
const timesOf = (page: Page, number: string) =>
  // The name of a control collapses the narrow space before the colon into a space.
  page.getByRole("button", { name: new RegExp(`^Temps de l'étape ${number}\\s:`, "u") });
const stepsHeading = (page: Page) => page.getByRole("heading", { name: /^Étapes/u });
/** What "Les temps" says without a time, in the inspector. */
const noTimeShown = (page: Page) => page.getByRole("region", { name: "Les temps" }).locator("p");
/** The totals of the times of the steps, in the inspector, as they follow the totals given. */
const expectTheTotals = (page: Page, totals: string) =>
  expect(page.getByRole("region", { name: "Les temps" }).locator(".ui-line")).toHaveText(
    (TIMES_OF[totals] ?? []).map(([label, detail, value]) => `${label}${written(detail)}${value}`),
  );
const adder = (page: Page) => page.getByRole("textbox", { name: "Ajouter une étape", exact: true });
const timeField = (page: Page, name: string) => page.getByRole("textbox", { name, exact: true });
const said = (page: Page) => page.locator(".recipe-steps > [aria-live='polite']");

test("CPT-07.9: the steps take the full width under the components and the cost, each with its number, its text, its times as pills, its handle and its bin, and the totals in the inspector", async ({
  page,
}) => {
  await openTheTart(page, "step-pills");

  await expect(stepsHeading(page)).toHaveText(
    written("Étapes 3, avec 15 min de travail à 5,00 € et 25 min de Four à 0,38 €"),
  );
  await expectTheTotals(page, TOTALS);
  await expect(numbers(page)).toHaveText(["1", "2", "3"]);
  await expect(textOf(page, "1")).toHaveValue(ROLL.text);
  await expect(timesOf(page, "1")).toContainText("Travail 15 min");
  await expect(timesOf(page, "2")).toContainText("Four 25 min");
  await expect(timesOf(page, "3")).toContainText("Ajouter un temps");
  await expect(handleOf(page, "3")).toBeVisible();
  await expect(
    page.getByRole("button", { name: "Supprimer l'étape 2", exact: true }),
  ).toBeVisible();
  await expect(adder(page)).toBeVisible();
  // Under the components, as wide as them.
  const steps = await page.locator(".recipe-steps").boundingBox();
  const components = await page.locator(".component-lines").boundingBox();
  expect(steps?.width).toBe(components?.width);
  expect(steps?.y ?? 0).toBeGreaterThan((components?.y ?? 0) + (components?.height ?? 0) - 1);
  await keepScreen(page);
});

test("CPT-07.9: the text of a step and the name of an appliance take no more than the core reads", async ({
  page,
}) => {
  await openTheTart(page, "step-lengths");
  answerTheAppliances(page);

  // 2000 characters and 80 for the spaces the core trims; a name, 120 and 80.
  await expect(textOf(page, "1")).toHaveAttribute("maxlength", "2080");
  await expect(adder(page)).toHaveAttribute("maxlength", "2080");
  await timesOf(page, "1").click();
  await page.getByRole("button", { name: /^Appareil de l'étape 1/u }).click();
  await expect(
    page.getByRole("combobox", { name: "Chercher ou créer un appareil" }),
  ).toHaveAttribute("maxlength", "200");
});

test("CPT-07.9: a recipe without a step says so, and the inspector has no totals", async ({
  page,
}) => {
  const bare = tartWith([], null);
  await openTheTart(page, "no-step", {
    ...THE_TART,
    recipe: bare,
    stepCosts: stepCostsFollowing(null),
  });

  await expect(stepsHeading(page)).toHaveText("Étapes");
  await expect(page.getByText("Aucune étape pour l'instant.")).toBeVisible();
  await expect(noTimeShown(page)).toHaveText("Aucune étape n'a de temps pour l'instant.");
});

test("CPT-07.9 AC1: a step added with its text typed is the last step, and keeps its text once the page is reopened", async ({
  page,
}) => {
  await openTheTart(page, "step-added");
  const text = "Au moment de servir, zester le citron vert au-dessus de chaque tartelette.";
  const zest = aStep("04", "4", text);
  const added = answerCommand(page, {
    command: "addStep",
    arguments: [TART_ID, { text }],
    answer: zest,
  });
  const withTheZest = tartWith([ROLL, BAKE, FILL, zest], TOTALS);
  const read = answerTheReadAgain(page, withTheZest);

  await adder(page).fill(text);
  await adder(page).press("Control+Enter");

  await expect.poll(() => read.length).toBe(1);
  expect(added).toHaveLength(1);
  await expect(numbers(page)).toHaveText(["1", "2", "3", "4"]);
  await expect(textOf(page, "4")).toHaveValue(text);
  // Emptied for the next step, the focus kept on it.
  await expect(adder(page)).toHaveValue("");
  await expect(adder(page)).toBeFocused();
  expect(commandsCalledBy(page).slice(-2)).toEqual(["add_step", "read_recipe"]);

  answerTheRecipePage(page, { ...THE_TART, recipe: withTheZest });
  await page.reload();
  await expect(textOf(page, "4")).toHaveValue(text);
});

test("CPT-07.9 AC1: a text the core refuses is said beside the adder, which keeps what was typed and adds nothing", async ({
  page,
}) => {
  await openTheTart(page, "step-refused");
  failCommand(page, {
    command: "addStep",
    arguments: [TART_ID, { text: "  " }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "text", reason: "empty" },
    },
  });

  await adder(page).fill("  ");
  await adder(page).press("Control+Enter");

  await expect(adder(page)).toHaveAccessibleDescription("Écris le texte de l'étape.");
  await expect(adder(page)).toHaveValue("  ");
  await expect(numbers(page)).toHaveText(["1", "2", "3"]);
  // Read once, when the page opened: a refused addition is not followed by a read.
  expect(commandsCalledBy(page).filter((command) => command === "read_recipe")).toHaveLength(1);
});

test("CPT-07.9 AC1: leaving the adder empty sends nothing", async ({ page }) => {
  await openTheTart(page, "step-not-added");

  await adder(page).focus();
  await adder(page).blur();

  expect(commandsCalledBy(page)).not.toContain("add_step");
});

test("CPT-07.9 AC1: a text changed in place is sent as typed, and the recipe is read again", async ({
  page,
}) => {
  await openTheTart(page, "step-text");
  const text = "Garnir chaque fond à la poche.";
  const filled = { ...FILL, text };
  answerTheChange(page, FILL, { text }, filled);
  const read = answerTheReadAgain(page, tartWith([ROLL, BAKE, filled], TOTALS));

  await textOf(page, "3").fill(text);
  await textOf(page, "3").blur();

  await expect.poll(() => read.length).toBe(1);
  await expect(textOf(page, "3")).toHaveValue(text);
});

test("CPT-07.9 AC2, CPT-11.7: a working time, an appliance chosen with its duration and a resting time set on a step show on its pills, and the totals of the heading follow", async ({
  page,
}) => {
  await openTheTart(page, "step-times");
  answerTheAppliances(page);
  const timed = aStep("03", "3", FILL.text, {
    workingTime: ["10", "10 min"],
    appliance: ["Four", ["5", "5 min"]],
    restingTime: ["120", "2 h"],
  });
  const sent = answerTheChange(
    page,
    FILL,
    { workingTime: "10", applianceId: OVEN.id, applianceTime: "5", restingTime: "120" },
    timed,
  );
  const totals = "25 min de travail, 30 min de Four, 2 h de repos";
  const read = answerTheReadAgain(page, tartWith([ROLL, BAKE, timed], totals));

  await timesOf(page, "3").click();
  await expect(timeField(page, "Travail")).toBeFocused();
  await timeField(page, "Travail").fill("10");
  // Chosen while no duration is typed, the appliance waits for the times.
  await page.getByRole("button", { name: /^Appareil de l'étape 3\s: Aucun appareil$/u }).click();
  await page.getByRole("option", { name: /^Four/u }).click();
  await expect(timeField(page, "Durée de l'appareil")).toBeFocused();
  expect(commandsCalledBy(page)).not.toContain("change_step");
  await timeField(page, "Durée de l'appareil").fill("5");
  await timeField(page, "Repos").fill("120");
  await page.getByRole("button", { name: "Enregistrer", exact: true }).click();

  await expect.poll(() => read.length).toBe(1);
  expect(sent).toHaveLength(1);
  await expect(timesOf(page, "3")).toContainText("Travail 10 min");
  await expect(timesOf(page, "3")).toContainText("Four 5 min");
  await expect(timesOf(page, "3")).toContainText("Repos 2 h");
  await expectTheTotals(page, totals);
  // The form closes, the focus back on what opened it.
  await expect(timeField(page, "Repos")).toHaveCount(0);
  await expect(timesOf(page, "3")).toBeFocused();
});

test("CPT-07.9 AC2: the form of the times starts from the times the step has, and a time left blank is sent blank to be removed", async ({
  page,
}) => {
  await openTheTart(page, "step-time-removed");
  const untimed = aStep("01", "1", ROLL.text);
  answerTheChange(page, ROLL, { workingTime: "", applianceTime: "", restingTime: "" }, untimed);
  answerTheReadAgain(page, tartWith([untimed, BAKE, FILL], "25 min de Four"));

  await timesOf(page, "1").click();
  await expect(timeField(page, "Travail")).toHaveValue("15");
  await timeField(page, "Travail").fill("");
  await page.getByRole("button", { name: "Enregistrer", exact: true }).click();

  await expect(timesOf(page, "1")).toContainText("Ajouter un temps");
  await expectTheTotals(page, "25 min de Four");
});

test("CPT-07.9 AC2, CPT-11.7: the duration of an appliance left blank removes the appliance with it", async ({
  page,
}) => {
  await openTheTart(page, "step-appliance-removed");
  const unbaked = aStep("02", "2", BAKE.text);
  const sent = answerTheChange(
    page,
    BAKE,
    { workingTime: "", appliance: "", applianceTime: "", restingTime: "" },
    unbaked,
  );
  answerTheReadAgain(page, tartWith([ROLL, unbaked, FILL], "15 min de travail"));

  await timesOf(page, "2").click();
  await expect(timeField(page, "Durée de l'appareil")).toHaveValue("25");
  await timeField(page, "Durée de l'appareil").fill("");
  await page.getByRole("button", { name: "Enregistrer", exact: true }).click();

  await expect(timesOf(page, "2")).toContainText("Ajouter un temps");
  expect(sent).toHaveLength(1);
});

test("CPT-07.9 AC2: a time the core refuses is said beside its field, which takes the focus, and the form stays open", async ({
  page,
}) => {
  await openTheTart(page, "step-time-refused");
  failCommand(page, {
    command: "changeStep",
    arguments: [TART_ID, BAKE.id, { workingTime: "", applianceTime: "0", restingTime: "" }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "applianceTime", reason: "not_a_duration" },
    },
  });

  await timesOf(page, "2").click();
  await timeField(page, "Durée de l'appareil").fill("0");
  await page.getByRole("button", { name: "Enregistrer", exact: true }).click();

  const appliance = timeField(page, "Durée de l'appareil");
  await expect(appliance).toHaveAccessibleDescription(
    "Écris un nombre entier de minutes, de 1 à 43\u202f200, comme 15 ou 120.",
  );
  await expect(appliance).toBeFocused();
  await expect(appliance).toHaveValue("0");
  await keepScreen(page);
});

test("CPT-07.9 AC2: a time that is no whole number of minutes is said beside its field as the core refused it", async ({
  page,
}) => {
  await openTheTart(page, "step-time-not-a-duration");
  failCommand(page, {
    command: "changeStep",
    arguments: [TART_ID, FILL.id, { workingTime: "", applianceTime: "", restingTime: "1,5" }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "restingTime", reason: "not_a_duration" },
    },
  });

  await timesOf(page, "3").click();
  await timeField(page, "Repos").fill("1,5");
  await timeField(page, "Repos").press("Enter");

  await expect(timeField(page, "Repos")).toHaveAccessibleDescription(
    "Écris un nombre entier de minutes, de 1 à 43\u202f200, comme 15 ou 120.",
  );
});

test("CPT-07.9 AC2: Escape closes the form of the times without sending them", async ({ page }) => {
  await openTheTart(page, "step-times-cancelled");

  await timesOf(page, "2").click();
  await timeField(page, "Repos").fill("30");
  await timeField(page, "Repos").press("Escape");

  await expect(timeField(page, "Repos")).toHaveCount(0);
  await expect(timesOf(page, "2")).toBeFocused();
  expect(commandsCalledBy(page)).not.toContain("change_step");
});

/** The steps the core answers once the third is moved first, numbered in the new order. */
const MOVED_FIRST = [
  { ...FILL, number: "1" },
  { ...ROLL, number: "2" },
  { ...BAKE, number: "3" },
];

test("CPT-07.9 AC3: the third step dragged by its handle onto the first goes first, and the numbers follow the new order", async ({
  page,
}) => {
  await openTheTart(page, "step-dragged");
  const sent = answerCommand(page, {
    command: "moveStep",
    arguments: [TART_ID, FILL.id, { position: 1 }],
    answer: { steps: MOVED_FIRST },
  });
  answerTheReadAgain(page, tartWith(MOVED_FIRST, TOTALS));

  const from = await handleOf(page, "3").boundingBox();
  const target = await handleOf(page, "1").boundingBox();
  if (from === null || target === null) {
    throw new Error("The handles are not drawn.");
  }
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down();
  await page.mouse.move(target.x + target.width / 2, target.y + 2, { steps: 5 });
  await page.mouse.up();

  await expect.poll(() => sent.length).toBe(1);
  await expect(numbers(page)).toHaveText(["1", "2", "3"]);
  await expect(textOf(page, "1")).toHaveValue(FILL.text);
  await expect(textOf(page, "2")).toHaveValue(ROLL.text);
  await expect(textOf(page, "3")).toHaveValue(BAKE.text);
});

test("CPT-07.9 AC3: a drag starts from the main button of the pointer only", async ({ page }) => {
  await openTheTart(page, "step-not-dragged");

  const from = await handleOf(page, "3").boundingBox();
  const target = await handleOf(page, "1").boundingBox();
  if (from === null || target === null) {
    throw new Error("The handles are not drawn.");
  }
  await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
  await page.mouse.down({ button: "middle" });
  await page.mouse.move(target.x + target.width / 2, target.y + 2, { steps: 5 });
  await page.mouse.up({ button: "middle" });

  expect(commandsCalledBy(page)).not.toContain("move_step");
});

test("CPT-07.9 AC4: the third step moved first with the keyboard alone, up twice, is sent one move after the other, the numbers follow and the new place is said", async ({
  page,
}) => {
  await openTheTart(page, "step-moved");
  const once = [
    { ...ROLL, number: "1" },
    { ...FILL, number: "2" },
    { ...BAKE, number: "3" },
  ];
  const first = answerCommandOnceReleased(page, {
    command: "moveStep",
    arguments: [TART_ID, FILL.id, { position: 2 }],
    answer: { steps: once },
  });
  const firstRead = answerTheReadAgain(page, tartWith(once, TOTALS));

  await handleOf(page, "3").focus();
  await expect(handleOf(page, "3")).toHaveAccessibleDescription(
    "Flèche haut ou bas pour la déplacer d'une place.",
  );
  await page.keyboard.press("ArrowUp");
  await expect.poll(() => first.received.length).toBe(1);
  await page.keyboard.press("ArrowUp");
  const second = answerCommandOnceReleased(page, {
    command: "moveStep",
    arguments: [TART_ID, FILL.id, { position: 1 }],
    answer: { steps: MOVED_FIRST },
  });
  expect(second.received).toHaveLength(0);
  first.release();
  // The second move is sent once the first was answered and the recipe read again after it.
  await expect.poll(() => second.received.length).toBe(1);
  expect(firstRead).toHaveLength(1);
  answerTheReadAgain(page, tartWith(MOVED_FIRST, TOTALS));
  second.release();

  await expect(numbers(page)).toHaveText(["1", "2", "3"]);
  await expect(textOf(page, "1")).toHaveValue(FILL.text);
  await expect(textOf(page, "2")).toHaveValue(ROLL.text);
  await expect(textOf(page, "3")).toHaveValue(BAKE.text);
  await expect(handleOf(page, "1")).toBeFocused();
  await expect(said(page)).toHaveText("Étape déplacée, c'est maintenant l'étape 1.");
});

test("CPT-07.9 AC4: the first step does not go up, nor the last down: nothing is sent and it is said", async ({
  page,
}) => {
  await openTheTart(page, "step-not-moved");

  await handleOf(page, "1").press("ArrowUp");
  await expect(said(page)).toHaveText("C'est déjà la première étape.");
  // Said again, the region changes, so that a screen reader says it again.
  const once = await said(page).textContent();
  await handleOf(page, "1").press("ArrowUp");
  await expect.poll(() => said(page).textContent()).not.toBe(once);
  await expect(said(page)).toHaveText("C'est déjà la première étape.");
  const twice = await said(page).textContent();
  await handleOf(page, "1").press("ArrowUp");
  await expect.poll(() => said(page).textContent()).not.toBe(twice);
  await handleOf(page, "3").press("ArrowDown");
  await expect(said(page)).toHaveText("C'est déjà la dernière étape.");

  await expect(handleOf(page, "3")).toBeFocused();
  expect(commandsCalledBy(page)).not.toContain("move_step");
});

test("CPT-07.9 AC4: the first step moved down with the keyboard has the focus back on its handle as soon as the steps the core answered show, wherever its row went, before the recipe is read again", async ({
  page,
}) => {
  await openTheTart(page, "step-moved-down");
  const rollSecond = [
    { ...BAKE, number: "1" },
    { ...ROLL, number: "2" },
    { ...FILL, number: "3" },
  ];
  const moved = answerCommandOnceReleased(page, {
    command: "moveStep",
    arguments: [TART_ID, ROLL.id, { position: 2 }],
    answer: { steps: rollSecond },
  });
  const read = answerCommandOnceReleased(page, {
    command: "readRecipe",
    arguments: [TART_ID],
    answer: tartWith(rollSecond, TOTALS),
  });

  await handleOf(page, "1").press("ArrowDown");
  await expect.poll(() => moved.received.length).toBe(1);
  // The focus lost, as an engine loses it on a row it moves: it is brought back all the same.
  await page.evaluate(() => {
    if (document.activeElement instanceof HTMLElement) {
      document.activeElement.blur();
    }
  });
  moved.release();

  await expect(textOf(page, "2")).toHaveValue(ROLL.text);
  await expect(handleOf(page, "2")).toBeFocused();
  await expect(said(page)).toHaveText("Étape déplacée, c'est maintenant l'étape 2.");
  expect(read.received).toHaveLength(1);
  read.release();
});

test("CPT-07.9 AC4: a move that does not reach the core is said, and the order stays", async ({
  page,
}) => {
  await openTheTart(page, "step-move-failed");
  failToReachCommand(page, {
    command: "moveStep",
    arguments: [TART_ID, FILL.id, { position: 2 }],
  });

  await handleOf(page, "3").press("ArrowUp");

  await expect(page.locator(".recipe-steps > .recipe-steps-refusal")).toHaveText(/ne répond pas/u);
  await expect(textOf(page, "3")).toHaveValue(FILL.text);
});

const binOf = (page: Page, number: string) =>
  page.getByRole("button", { name: `Supprimer l'étape ${number}`, exact: true });

test("CPT-07.9 AC5, CPT-07.12: a step whose bin is pressed is hidden at once, the focus on the bin of the step now at its place, and sent at once: the core removes it, numbered as it answers, and the totals follow; its banner closed sends nothing more", async ({
  page,
}) => {
  await openTheTart(page, "step-removed");
  const fillSecond = { ...FILL, number: "2" };
  const removed = answerCommandOnceReleased(page, {
    command: "removeStep",
    arguments: [TART_ID, BAKE.id],
    answer: { steps: [ROLL, fillSecond] },
  });
  answerTheTimes(page, "15 min de travail");
  const read = answerCommandOnceReleased(page, {
    command: "readRecipe",
    arguments: [TART_ID],
    answer: tartWith([ROLL, fillSecond], "15 min de travail"),
  });

  await binOf(page, "2").click();
  // Hidden, the others numbered as the core last wrote them until it answered the removal.
  await expect(numbers(page)).toHaveText(["1", "3"]);
  await expect(binOf(page, "3")).toBeFocused();
  await expect.poll(() => removed.received.length).toBe(1);
  removed.release();

  // The steps the removal answered, numbered by the core, before the recipe is read again.
  await expect.poll(() => read.received.length).toBe(1);
  await expect(numbers(page)).toHaveText(["1", "2"]);
  await expect(textOf(page, "2")).toHaveValue(FILL.text);
  await expect(binOf(page, "2")).toBeFocused();
  read.release();
  await expectTheTotals(page, "15 min de travail");

  // The banner had the focus: it goes back to the bin of the step now at its place.
  await page.getByRole("button", { name: "Fermer" }).focus();
  await page.keyboard.press("Enter");
  await expect(binOf(page, "2")).toBeFocused();
  expect(removed.received).toHaveLength(1);
});

test("CPT-07.9 AC5, CPT-07.12: the last step hidden gives the focus to the bin of the step before it, and the only step to the line that adds one", async ({
  page,
}) => {
  await openTheTart(page, "steps-removed-to-none");
  const kept = [ROLL, { ...BAKE, number: "2" }];
  answerCommand(page, {
    command: "removeStep",
    arguments: [TART_ID, FILL.id],
    answer: { steps: kept },
  });
  answerTheReadAgain(page, tartWith(kept, TOTALS));

  await binOf(page, "3").click();

  await expect(numbers(page)).toHaveText(["1", "2"]);
  await expect(binOf(page, "2")).toBeFocused();

  // The second removal replaces the banner of the first, each sent at once.
  answerCommand(page, {
    command: "removeStep",
    arguments: [TART_ID, BAKE.id],
    answer: { steps: [ROLL] },
  });
  answerTheReadAgain(page, tartWith([ROLL], "15 min de travail"));
  await binOf(page, "2").click();
  await expect(numbers(page)).toHaveText(["1"]);
  await expect(binOf(page, "1")).toBeFocused();

  answerCommand(page, {
    command: "removeStep",
    arguments: [TART_ID, ROLL.id],
    answer: { steps: [] },
  });
  answerTheReadAgain(page, tartWith([], null));
  await binOf(page, "1").click();
  await expect(page.getByText("Aucune étape pour l'instant.")).toBeVisible();
  await expect(adder(page)).toBeFocused();
});

test("CPT-07.9 AC5: when the recipe cannot be read again after a removal, the step stays removed and the section says so", async ({
  page,
}) => {
  await openTheTart(page, "step-removed-stale");
  answerCommand(page, {
    command: "removeStep",
    arguments: [TART_ID, BAKE.id],
    answer: { steps: [ROLL, { ...FILL, number: "2" }] },
  });
  failToReachCommand(page, { command: "readRecipe", arguments: [TART_ID] });

  await page.getByRole("button", { name: "Supprimer l'étape 2", exact: true }).click();

  await expect(page.locator(".recipe-steps > .recipe-steps-refusal")).toHaveText(
    "La recette n'a pas pu être relue. Recharge la page pour la voir à jour.",
  );
  await expect(numbers(page)).toHaveCount(2);
  // The totals stay the core's last: the page sums nothing.
  await expectTheTotals(page, TOTALS);
});

test("CPT-07.9 AC4, CPT-07.12: a step moved while the core has not answered the removal of the one above it goes to the place it takes among the steps shown, sent once the removal is answered", async ({
  page,
}) => {
  await openTheTart(page, "step-moved-past-a-hidden-one");
  const movedFirst = [
    { ...FILL, number: "1" },
    { ...ROLL, number: "2" },
  ];
  const moved = answerCommandOnceReleased(page, {
    command: "moveStep",
    arguments: [TART_ID, FILL.id, { position: 1 }],
    answer: { steps: movedFirst },
  });
  const removedLeft = [ROLL, { ...FILL, number: "2" }];
  answerTheReadAgain(page, tartWith(removedLeft, "15 min de travail"));
  const removed = answerCommandOnceReleased(page, {
    command: "removeStep",
    arguments: [TART_ID, BAKE.id],
    answer: { steps: removedLeft },
  });

  await binOf(page, "2").click();
  await expect(numbers(page)).toHaveText(["1", "3"]);
  await expect.poll(() => removed.received.length).toBe(1);
  await handleOf(page, "3").press("ArrowUp");
  expect(moved.received).toHaveLength(0);
  removed.release();

  // Sent as its place among the steps the core answered the removal with.
  await expect.poll(() => moved.received.length).toBe(1);
  answerTheReadAgain(page, tartWith(movedFirst, "15 min de travail"));
  moved.release();
  await expect(numbers(page)).toHaveText(["1", "2"]);
  await expect(textOf(page, "1")).toHaveValue(FILL.text);
  expect(commandsCalledBy(page).filter((command) => command === "remove_step")).toHaveLength(1);
});

test("Recette rc.5, entry 18: « Ajouter une étape », its « + » and its keys stand on one line, centred together", async ({
  page,
}) => {
  await openTheTart(page, "adder-centred");

  const row = page.locator(".recipe-step-adder");
  // The middle of the first line of the field: its top, its padding, half its line.
  const textMiddle = await adder(page).evaluate((field) => {
    const style = getComputedStyle(field);
    return (
      field.getBoundingClientRect().top +
      Number.parseFloat(style.paddingTop) +
      Number.parseFloat(style.lineHeight) / 2
    );
  });
  const middleOf = async (located: ReturnType<Page["locator"]>) => {
    const box = await boxOf(located);
    return box.y + box.height / 2;
  };

  expect(
    Math.abs((await middleOf(row.locator(".recipe-step-adder-mark"))) - textMiddle),
  ).toBeLessThanOrEqual(0.5);
  expect(Math.abs((await middleOf(row.locator(".ui-kbd"))) - textMiddle)).toBeLessThanOrEqual(0.5);
});

/** The tart of the mockups with its six steps, its costs and its full cost those of the mockups. */
const MOCKUP_TOTALS = "40 min de travail, 25 min de Four ventilé, 2 h de repos";
const MOCKUP_TART = tartWith(STEPS_OF_THE_TART, MOCKUP_TOTALS);
const THE_MOCKUP_TART: RecipePageHeld = {
  recipe: MOCKUP_TART,
  cost: aRecipeCost().of(MOCKUP_TART).build(),
  categories: [TARTS],
};
/**
 * The tags of the step of the number given, its times and their costs: from its row, a role named
 * by a pattern that holds an apostrophe being no selector to chain.
 */
const tagsOf = (page: Page, number: string) =>
  stepList(page)
    .locator("li.ui-step")
    .nth(Number(number) - 1)
    .locator(".recipe-step-times .ui-tag");

test("CPT-11.7 AC1: the steps of the tart show their labour and their energy, the heading what they cost, and step 2 opened the line of the computation of its energy, as in Recette-edition", async ({
  page,
}) => {
  await openTheTart(page, "steps", THE_MOCKUP_TART);

  await expect(stepsHeading(page)).toHaveText(
    written(
      "Étapes 6, avec 40 min de travail à 13,33 €, 25 min de Four ventilé à 0,38 € et 2 h de repos",
    ),
  );
  await expect(tagsOf(page, "1")).toHaveText(["Travail 15 min", written("Main d'oeuvre 5,00 €")]);
  await expect(tagsOf(page, "2")).toHaveText(["Four ventilé 25 min", written("Énergie 0,38 €")]);
  await expect(tagsOf(page, "3")).toHaveText(["Travail 10 min", written("Main d'oeuvre 3,33 €")]);
  await expect(tagsOf(page, "4")).toHaveText(["Repos 2 h"]);
  await expect(tagsOf(page, "6")).toHaveText(["Ajouter un temps"]);

  await timesOf(page, "2").click();
  const opened = stepList(page).locator("li.ui-step").nth(1);
  await expect(opened).toHaveAttribute("data-selected", "");
  await expect(opened.locator(".recipe-step-energy")).toHaveText(ENERGY_OF_THE_BAKING);
  await expect(
    opened.getByRole("button", { name: /^Appareil de l'étape 2\s: Four ventilé$/u }),
  ).toHaveText("Four ventilé");
  await expect(opened.getByRole("group", { name: "Appareil et durée" })).toBeVisible();
  await expect(timeField(page, "Durée de l'appareil")).toHaveValue("25");
  await expect(timeField(page, "Travail")).toHaveValue("");
  // Its tags give their place to its form.
  await expect(tagsOf(page, "2")).toHaveCount(0);
  await keepScreen(page);
});

/** The technical sheet of the tart of the mockups, its six steps as the page in editing has them. */
const SHEET_OF_THE_TART: ShownRecipeSheet = {
  id: TART_ID,
  name: MOCKUP_TART.name,
  categoryId: TARTS.id,
  icon: "tartelette",
  batchShown: "12 pièces",
  facts: [{ kind: "batch", value: "12", said: "pièces" }],
  bases: [],
  basesShown: "",
  ingredients: [],
  ingredientsShown: "",
  steps: [...STEPS_OF_THE_TART],
  stepTotals: MOCKUP_TOTALS,
  allergens: {
    countShown: "aucun sur 14",
    contained: [],
    traces: [],
    noneShown: "Ne contient aucun des 14, ni trace.",
    toType: [],
  },
  values: { state: "none", shown: "aucune" },
  dayShown: "30 nov. 2026",
  venueName: null,
  printAvailable: true,
};

test("CPT-11.7 AC5: with labour left out no step shows labour, the heading says the working time without its cost, and the technical sheet of the tart shows no cost", async ({
  page,
}) => {
  answerCommand(page, {
    command: "readStationPreferences",
    arguments: [],
    answer: { countedParts: { labour: false, energy: true, workshop: true }, channelId: null },
  });
  await openTheTart(page, "steps-without-labour", THE_MOCKUP_TART);

  await expect(stepsHeading(page)).toHaveText(
    written("Étapes 6, avec 40 min de travail, 25 min de Four ventilé à 0,38 € et 2 h de repos"),
  );
  await expect(tagsOf(page, "1")).toHaveText(["Travail 15 min"]);
  await expect(tagsOf(page, "2")).toHaveText(["Four ventilé 25 min", written("Énergie 0,38 €")]);
  await expect(stepList(page).locator(".ui-tag", { hasText: "Main d'oeuvre" })).toHaveCount(0);
  await keepScreen(page);

  answerCommand(page, {
    command: "readRecipeSheet",
    arguments: [TART_ID],
    answer: SHEET_OF_THE_TART,
  });
  const calledBefore = commandsCalledBy(page).length;
  await page.getByRole("radio", { name: "Fiche technique" }).click();

  const sheet = page.locator(".recipe-sheet");
  await expect(sheet.getByText(STEPS_OF_THE_TART[1]?.text ?? "")).toBeVisible();
  await expect(sheet.getByText("Four ventilé 25 min")).toBeVisible();
  await expect(sheet).not.toContainText("€");
  await expect(sheet).not.toContainText("Main d'oeuvre");
  await expect(sheet).not.toContainText("Énergie");
  expect(commandsCalledBy(page).slice(calledBefore)).not.toContain("read_step_costs");
});
