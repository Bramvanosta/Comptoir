import type { Locator, Page } from "@playwright/test";
import { generatePath } from "react-router";
import type {
  ComponentChange,
  ComponentOnItsPage,
  QuantityNudge,
  RecipeChange,
  RecipeOnItsPage,
  ShownFullCost,
} from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  answerEveryCall,
  commandsCalledBy,
  failCommand,
  failToReachCommand,
} from "../testing/command-answers.ts";
import { COUNTING_EVERY_PART, COUNTING_NO_LABOUR } from "../testing/counted-parts.ts";
import { anArticle } from "../testing/article-builder.ts";
import { answerTheArticle } from "../testing/article-page-answered.ts";
import { aRecipe, type LineQuantity, nudgedTo } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { aShownOffer } from "../testing/shown-offer-builder.ts";
import {
  DARK_CHOCOLATE,
  DELICATESSEN_70,
  FIFTY,
  MILL,
  PLAIN_FLOUR,
  SEVENTY,
  SIXTY_FOUR,
  SUPERMARKET_64,
  T45,
  T55,
  WHOLESALER_64,
} from "../testing/variants-of-the-mockup.ts";
import {
  answerTheFullCost,
  answerTheRecipePage,
  type RecipePageHeld,
} from "../testing/recipe-page-answered.ts";
import { answerTheAppliancesScreen } from "../testing/appliances-of-the-example.ts";
import {
  ENERGY_AND_WORKSHOP_LEFT_OUT,
  fullCostOfTheEntremets,
  fullCostOfTheTart,
  fullCostOfTheTartWithoutEnergyNorWorkshop,
  fullCostOfTheTartWithAnOfferWithoutAPrice,
  fullCostOfTheTartWithAVariantWithoutAnOffer,
  fullCostOfTheTartWithoutAKwhPrice,
  RASPBERRY_PUREE,
  STEP_COSTS_OF_THE_ENTREMETS,
  stepCostsOfTheTart,
  written,
} from "../testing/full-costs-of-the-mockup.ts";
import { answerNoRecipe } from "../testing/recipes-answered.ts";
import {
  TARTS,
  TART_ID,
  TART,
  BASES,
  LEMON_CURD,
  PASTRY,
  MERINGUE,
  BUTTER,
  LIME,
  FULL_TART,
  CURD_LINE,
  PASTRY_LINE,
  MERINGUE_LINE,
  BUTTER_LINE,
  LIME_LINE,
  SHARES_OF_THE_PRICED_TART,
  SHARES_SAID_OF_THE_PRICED_TART,
  costOfTheFullTart,
  THE_FULL_TART,
  THE_TART_PRICED,
} from "../testing/tart-of-the-mockup.ts";
import { boxOf, roomAcross, scrollingBeyondTheColumns } from "../testing/geometry.ts";
import {
  CUP_COUNTED,
  CUP_ID,
  CUP_ON_DEMAND,
  type CupHeld,
  DRINKS,
  MILK_LINE,
  MILK_ON_DEMAND,
} from "../testing/cup-of-the-mockup.ts";
import { chooseInTheMenu } from "../testing/menu-chosen.ts";
import { CATEGORIES } from "../testing/recipes-of-the-mockup.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional tart of the mockup (m1.html, view 3): the core is the test's, in the
// stage.
const MESSAGE = "An example of a message.";

const COST = aRecipeCost().of(TART).build();
const THE_TART: RecipePageHeld = {
  recipe: TART,
  cost: COST,
  categories: [TARTS],
};

const PATH_OF_THE_TART = generatePath(Path.Recipe, { id: TART_ID });

/** Answers the change of the tart given with the recipe given, from now on. */
const answerTheChange = (page: Page, change: RecipeChange, recipe: RecipeOnItsPage) =>
  answerCommand(page, { command: "changeRecipe", arguments: [TART_ID, change], answer: recipe });

/** Answers the cost of the tart read again with the cost given, from now on. */
const answerTheCost = (page: Page, cost: RecipePageHeld["cost"]) =>
  answerCommand(page, { command: "readRecipeCost", arguments: [TART_ID], answer: cost });

async function openTheTart(page: Page, state: string, held = THE_TART): Promise<void> {
  answerTheRecipePage(page, held);
  await openScreen(page, {
    screen: Screen.RecipeEditing,
    state,
    path: PATH_OF_THE_TART,
  });
}

const nameField = (page: Page) => page.getByRole("textbox", { name: "Nom de la recette" });
const yieldChip = (page: Page) => page.getByRole("button", { name: /par fournée$/u });
const field = (page: Page, name: string) => page.getByRole("textbox", { name, exact: true });

test("CPT-07.6 AC1, CPT-25.17 AC1, CPT-25.18 AC3: the toolbar shows the recipe's icon, its name edited in place, under it its batch, and the chip of its category; the sidebar shows its category current", async ({
  page,
}) => {
  await openTheTart(page, "head");

  const toolbar = page.locator(".ui-toolbar");
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(
    "Tartelette citron meringuée",
  );
  await expect(toolbar.getByRole("textbox", { name: "Nom de la recette" })).toHaveValue(
    "Tartelette citron meringuée",
  );
  await expect(toolbar.locator("p")).toHaveText("12 pièces par fournée");
  await expect(
    toolbar.getByRole("button", { name: "Catégorie\u202f: Tartes et flans" }),
  ).toHaveText("Tartes et flans");
  await expect(yieldChip(page)).toHaveText("12 pièces par fournée");
  await expect(yieldChip(page)).toHaveAccessibleName("Rendement : 12 pièces par fournée");
  // The recipe's own icon, in the hue of its category.
  await expect(toolbar.locator("> .ui-badge")).toHaveAttribute("data-colour", "gold");
  await expect(toolbar.getByRole("button", { name: "Précédent" })).toBeVisible();
  const recipes = page.getByRole("navigation").getByRole("link", { name: /^Recettes/u });
  await expect(recipes).not.toHaveAttribute("aria-current", "page");
  await expect(
    page.getByRole("navigation").getByRole("link", { name: /^Tartes et flans/u }),
  ).toHaveAttribute("aria-current", "page");
  // The recipe alone is complete: no "À compléter" in the sidebar.
  await expect(page.getByRole("navigation").getByText("À compléter")).toHaveCount(0);
});

test("CPT-07.6 AC1: a recipe in no category says so in the chip of its category", async ({
  page,
}) => {
  const loose = aRecipe().withId(TART_ID).build();
  await openTheTart(page, "without-category", {
    recipe: loose,
    cost: COST,
  });

  await expect(page.getByText("Sans catégorie", { exact: true })).toBeVisible();
});

test("CPT-07.6 AC1, CPT-25.17 AC3: a name typed in place in the toolbar and sent with Enter is the name of the recipe once the page is reopened, and the cost is read again", async ({
  page,
}) => {
  await openTheTart(page, "renamed");
  const renamed = { ...TART, name: "Tartelette citron vert" };
  // Sent as typed: the core trims the name.
  const sent = answerTheChange(page, { name: "  Tartelette citron vert " }, renamed);
  const costs = answerTheCost(page, COST);

  await nameField(page).fill("  Tartelette citron vert ");
  await nameField(page).press("Enter");

  await expect.poll(() => costs.length).toBe(1);
  expect(sent).toHaveLength(1);
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(
    "Tartelette citron vert",
  );

  answerTheRecipePage(page, { ...THE_TART, recipe: renamed });
  await page.reload();
  await expect(nameField(page)).toHaveValue("Tartelette citron vert");
});

test("CPT-07.6 AC1: leaving the name field sends what was typed, once", async ({ page }) => {
  await openTheTart(page, "renamed-on-leaving");
  const renamed = { ...TART, name: "Tartelette exemple" };
  const sent = answerTheChange(page, { name: "Tartelette exemple" }, renamed);
  answerTheCost(page, COST);

  await nameField(page).fill("Tartelette exemple");
  await nameField(page).press("Enter");
  await nameField(page).press("Tab");

  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName("Tartelette exemple");
  expect(sent).toHaveLength(1);

  await nameField(page).fill("Tartelette exemple bis");
  const second = answerTheChange(
    page,
    { name: "Tartelette exemple bis" },
    { ...TART, name: "Tartelette exemple bis" },
  );
  await nameField(page).blur();
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(
    "Tartelette exemple bis",
  );
  expect(second).toHaveLength(1);
  expect(sent).toHaveLength(1);
});

test("CPT-07.6 AC1: a name typed again while the one sent is kept stays, and leaving the field sends it", async ({
  page,
}) => {
  await openTheTart(page, "renamed-again-while-kept");
  const first = answerCommandOnceReleased(page, {
    command: "changeRecipe",
    arguments: [TART_ID, { name: "Tartelette exemple" }],
    answer: { ...TART, name: "Tartelette exemple" },
  });
  answerTheCost(page, COST);

  await nameField(page).fill("Tartelette exemple");
  await nameField(page).press("Enter");
  await expect.poll(() => first.received.length).toBe(1);
  await nameField(page).fill("Tartelette exemple bis");
  first.release();
  await first.handedBack();

  await expect(nameField(page)).toHaveValue("Tartelette exemple bis");
  const second = answerTheChange(
    page,
    { name: "Tartelette exemple bis" },
    { ...TART, name: "Tartelette exemple bis" },
  );
  await nameField(page).blur();
  await expect.poll(() => second.length).toBe(1);
  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName(
    "Tartelette exemple bis",
  );
});

test("CPT-07.6 AC1: Escape puts the name back and sends nothing", async ({ page }) => {
  await openTheTart(page, "rename-cancelled");
  const sent = answerTheChange(page, { name: "Tartelette exemple" }, TART);

  await nameField(page).fill("Tartelette exemple");
  await nameField(page).press("Escape");
  await nameField(page).blur();

  await expect(nameField(page)).toHaveValue("Tartelette citron meringuée");
  expect(sent).toHaveLength(0);
});

test("CPT-07.6 AC1, CPT-25.17 AC3: a name another recipe has is said beside the field, and the name typed stays", async ({
  page,
}) => {
  await openTheTart(page, "name-used");
  failCommand(page, {
    command: "changeRecipe",
    arguments: [TART_ID, { name: "flan vanille" }],
    refusal: {
      kind: "recipe_name_already_used",
      message: MESSAGE,
      data: { recipe: { id: "00000000-0000-4000-8000-0000000007a2", name: "Flan vanille" } },
    },
  });

  await nameField(page).fill("flan vanille");
  await nameField(page).press("Enter");

  await expect(nameField(page)).toHaveAccessibleDescription(
    "Ce nom est déjà celui de la recette « Flan vanille ».",
  );
  await expect(nameField(page)).toHaveValue("flan vanille");
  // Said where it appears, politely, to assistive technology.
  await expect(
    page.getByText("Ce nom est déjà celui de la recette « Flan vanille ».").locator(".."),
  ).toHaveAttribute("aria-live", "polite");
  await keepScreen(page);

  // Escape gives the name kept back, and the refusal goes with what was typed.
  await nameField(page).press("Escape");
  await expect(nameField(page)).toHaveAccessibleDescription("");
});

test("CPT-07.6 AC1: after a refused name, Enter on the same text sends it again, and leaving the field does not", async ({
  page,
}) => {
  await openTheTart(page, "rename-again");
  const sent = failCommand(page, {
    command: "changeRecipe",
    arguments: [TART_ID, { name: "Tartelette exemple" }],
    refusal: { kind: "database", message: MESSAGE },
  });

  await nameField(page).fill("Tartelette exemple");
  await nameField(page).press("Enter");
  await expect(nameField(page)).toHaveAccessibleDescription(
    "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
  );
  await nameField(page).press("Enter");
  await expect.poll(() => sent.length).toBe(2);
  await nameField(page).blur();

  await expect(nameField(page)).toHaveAccessibleDescription(/ce n'est pas de ton fait/u);
  expect(sent).toHaveLength(2);
});

test("CPT-07.6 AC1: after a change of the name that did not reach the core, Enter sends it again", async ({
  page,
}) => {
  await openTheTart(page, "rename-unreachable-again");
  const sent = failToReachCommand(page, {
    command: "changeRecipe",
    arguments: [TART_ID, { name: "Tartelette exemple" }],
  });

  await nameField(page).fill("Tartelette exemple");
  await nameField(page).press("Enter");
  await expect(nameField(page)).toHaveAccessibleDescription(/Comptoir ne répond pas/u);
  await nameField(page).press("Enter");

  await expect.poll(() => sent.length).toBe(2);
});

test("CPT-07.6 AC1, CPT-23.9 AC4: an empty name, sent as typed, is refused by the core as empty and said beside the field", async ({
  page,
}) => {
  await openTheTart(page, "name-empty");
  const refused = failCommand(page, {
    command: "changeRecipe",
    arguments: [TART_ID, { name: "   " }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "name", reason: "empty" },
    },
  });

  await nameField(page).fill("   ");
  await nameField(page).press("Enter");

  await expect(nameField(page)).toHaveAccessibleDescription("Écris le nom de la recette.");
  expect(refused).toHaveLength(1);
});

test("CPT-07.6 AC1: a change of the name that does not reach the core is said beside the field", async ({
  page,
}) => {
  await openTheTart(page, "rename-unreachable");
  failToReachCommand(page, {
    command: "changeRecipe",
    arguments: [TART_ID, { name: "Tartelette exemple" }],
  });

  await nameField(page).fill("Tartelette exemple");
  await nameField(page).press("Enter");

  await expect(nameField(page)).toHaveAccessibleDescription(
    "Comptoir ne répond pas. Vérifie ta connexion à Internet, puis réessaie.",
  );
});

async function chooseUnit(page: Page, unit: string): Promise<void> {
  await page.getByRole("combobox", { name: "Unité", exact: true }).click();
  await page.getByRole("option", { name: unit, exact: true }).click();
}

test("CPT-07.6 AC1, CPT-25.17 AC3: the yield changed from the popover of the subtitle is the yield of the recipe once the page is reopened, and the cost is read again", async ({
  page,
}) => {
  await openTheTart(page, "yield");
  const changed = aRecipe()
    .withId(TART_ID)
    .inCategory(TARTS)
    .yielding("24", "piece", "24 pièces", "pièces")
    .build();
  const sent = answerTheChange(
    page,
    {
      yield: { value: "24", unit: "piece" },
      yieldNoun: "pièces",
    },
    changed,
  );
  const costs = answerTheCost(page, COST);

  await yieldChip(page).click();
  await expect(field(page, "Rendement")).toHaveValue("12");
  await expect(field(page, "Nom d'une pièce")).toHaveValue("pièces");
  await keepScreen(page);
  await field(page, "Rendement").fill("24");
  await page.getByRole("button", { name: "Enregistrer" }).click();

  await expect(yieldChip(page)).toHaveText("24 pièces par fournée");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(sent).toHaveLength(1);
  await expect.poll(() => costs.length).toBe(1);

  answerTheRecipePage(page, { ...THE_TART, recipe: changed });
  await page.reload();
  await expect(yieldChip(page)).toHaveText("24 pièces par fournée");
});

test("CPT-07.6 AC1: a yield in kilograms is sent without the noun of a piece", async ({ page }) => {
  await openTheTart(page, "yield-in-kilograms");
  const changed = aRecipe().withId(TART_ID).yielding("1,5", "kilogram", "1,5 kg").build();
  const sent = answerTheChange(
    page,
    { yield: { value: "1,5", unit: "kilogram" }, yieldNoun: null },
    changed,
  );
  answerTheCost(page, COST);

  await yieldChip(page).click();
  await field(page, "Rendement").fill("1,5");
  await chooseUnit(page, "Kilogramme");
  await expect(field(page, "Nom d'une pièce")).toHaveCount(0);
  await page.getByRole("button", { name: "Enregistrer" }).click();

  await expect(yieldChip(page)).toHaveText("1,5 kg par fournée");
  expect(sent).toHaveLength(1);
});

test("CPT-23.13 AC3: Escape in the list of a select inside a popover closes the list alone, the popover open and the focus on the select", async ({
  page,
}) => {
  await openTheTart(page, "yield-unit-escape");
  const unit = page.getByRole("combobox", { name: "Unité", exact: true });

  await yieldChip(page).click();
  await unit.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("listbox")).toBeVisible();
  await page.keyboard.press("Escape");

  await expect(page.getByRole("listbox")).toHaveCount(0);
  await expect(page.getByRole("dialog")).toBeVisible();
  await expect(unit).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

test("CPT-07.6 AC1: a change of the dimension of the yield of a recipe other recipes hold is said on the unit, with those recipes", async ({
  page,
}) => {
  const curd = aRecipe()
    .withId(TART_ID)
    .named("Crème citron")
    .yielding("1,5", "kilogram", "1,5 kg")
    .build();
  await openTheTart(page, "yield-dimension-kept", { recipe: curd, cost: COST });
  failCommand(page, {
    command: "changeRecipe",
    arguments: [
      TART_ID,
      {
        yield: { value: "12", unit: "piece" },
        yieldNoun: "pièces",
      },
    ],
    refusal: {
      kind: "recipe_used_as_a_component",
      message: MESSAGE,
      data: {
        uses: [
          { kind: "recipe", name: "Tartelette citron meringuée" },
          { kind: "recipe", name: "Tarte exemple" },
        ],
        // As the core joins them, the quotes held to each name by a narrow no-break space.
        usesShown: "«\u202FTartelette citron meringuée\u202F» et «\u202FTarte exemple\u202F»",
      },
    },
  });

  await yieldChip(page).click();
  await field(page, "Rendement").fill("12");
  await chooseUnit(page, "Pièce");
  await page.getByRole("button", { name: "Enregistrer" }).click();

  await expect(page.getByRole("combobox", { name: "Unité" })).toHaveAccessibleDescription(
    "Cette recette est dans «\u202FTartelette citron meringuée\u202F» et «\u202FTarte exemple\u202F» : son rendement reste une masse, en grammes ou en kilogrammes.",
  );
  await expect(yieldChip(page)).toHaveText("1,5 kg par fournée");
  await keepScreen(page);
});

test("CPT-07.6 AC1, CPT-23.9 AC1, CPT-25.17 AC3: a yield of zero, sent as typed, is refused by the core and said on its field", async ({
  page,
}) => {
  await openTheTart(page, "yield-refused");
  const refused = failCommand(page, {
    command: "changeRecipe",
    arguments: [TART_ID, { yield: { value: "0", unit: "piece" }, yieldNoun: "pièces" }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "yield", reason: "not_above_zero" },
    },
  });

  await yieldChip(page).click();
  await field(page, "Rendement").fill("0");
  await page.getByRole("button", { name: "Enregistrer" }).click();

  await expect(field(page, "Rendement")).toHaveAccessibleDescription(
    "Écris un nombre plus grand que zéro, comme 12 ou 1,5.",
  );
  expect(refused).toHaveLength(1);
});

// Each refusal of the core, its field and why, said beside the field it names (CPT-23.9 AC4).
const YIELD_REFUSALS = [
  [
    "yield.value",
    "ambiguous",
    "Rendement",
    "Écris un nombre plus grand que zéro, comme 12 ou 1,5.",
  ],
  ["yield.value", "empty", "Rendement", "Écris ce que donne la recette, comme 12 ou 1,5."],
  [
    "yieldNoun",
    "too_long",
    "Nom d'une pièce",
    "Écris un nom d'une ligne, de 40 caractères au plus.",
  ],
  ["yieldNoun", "empty", "Nom d'une pièce", "Écris comment s'appelle une pièce, comme parts."],
] as const;

for (const [refused, reason, label, said] of YIELD_REFUSALS) {
  test(`CPT-07.25, CPT-23.9 AC4: a yield whose argument ${refused} the core refuses as ${reason} is said beside the field ${label}`, async ({
    page,
  }) => {
    await openTheTart(page, "yield-refused-by-the-core");
    failCommand(page, {
      command: "changeRecipe",
      arguments: [
        TART_ID,
        {
          yield: { value: "24", unit: "piece" },
          yieldNoun: "pièces",
        },
      ],
      refusal: { kind: "invalid_input", message: MESSAGE, data: { field: refused, reason } },
    });

    await yieldChip(page).click();
    await field(page, "Rendement").fill("24");
    await page.getByRole("button", { name: "Enregistrer" }).click();

    // The field of the noun keeps its hint before what is said.
    await expect(field(page, label)).toHaveAccessibleDescription(
      new RegExp(`(^|\\. )${RegExp.escape(said)}$`, "u"),
    );
    // Said on that field alone.
    for (const [, , other] of YIELD_REFUSALS.filter(([, , shown]) => shown !== label)) {
      await expect(field(page, other)).not.toHaveAttribute("aria-invalid", "true");
    }
    await expect(yieldChip(page)).toHaveText("12 pièces par fournée");
  });
}

// Examples, on the fictional pastry shop of the example data: the Paris-brest, not yet weighed
// after baking (mockup AL-M1-rendement), the crème citron, a base yielding a mass, and the drinks
// an infusion stands for, marked without nutrition values (AL-M13-rendement).
const PARIS_BREST = aRecipe()
  .withId(TART_ID)
  .named("Paris-brest individuel")
  .yielding("10", "piece", "10 pièces", "pièces")
  .build();
const WEIGHT_AFTER_BAKING = "Poids d'une pièce après cuisson";
const WITHOUT_VALUES = "Sans valeurs nutritionnelles";
const withoutValuesBox = (page: Page) =>
  page.getByRole("checkbox", { name: WITHOUT_VALUES, exact: true });

test("CPT-26.23 AC1, AC4: 70 g typed in the weight of a piece after baking of the Paris-brest is sent with its yield, and the subtitle then ends with the weight the core writes", async ({
  page,
}) => {
  await openTheTart(page, "yield-weight-after-baking", { ...THE_TART, recipe: PARIS_BREST });
  const weighed = aRecipe()
    .withId(TART_ID)
    .named("Paris-brest individuel")
    .yielding("10", "piece", "10 pièces", "pièces")
    .weighing("70", "10 pièces de 70 g")
    .build();
  const sent = answerTheChange(
    page,
    {
      yield: { value: "10", unit: "piece" },
      yieldNoun: "pièces",
      pieceWeightAfterBaking: { value: "70", unit: "gram" },
    },
    weighed,
  );
  answerTheCost(page, COST);

  await yieldChip(page).click();
  await expect(field(page, WEIGHT_AFTER_BAKING)).toHaveValue("");
  await expect(field(page, WEIGHT_AFTER_BAKING)).toHaveAccessibleDescription(
    "Pèse une pièce cuite, une fois. Les valeurs pour 100 g en ont besoin.",
  );
  await expect(withoutValuesBox(page)).not.toBeChecked();
  await field(page, WEIGHT_AFTER_BAKING).fill("70");
  await keepScreen(page);
  await page.getByRole("button", { name: "Enregistrer" }).click();

  await expect(yieldChip(page)).toHaveText("10 pièces de 70 g par fournée");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(sent).toHaveLength(1);

  // Opened again, the form holds the weight kept; nothing changed sends it again.
  await yieldChip(page).click();
  await expect(field(page, WEIGHT_AFTER_BAKING)).toHaveValue("70");
});

test("CPT-26.23 AC2, AC4: 0 g typed in the weight after baking is refused by the core and said on its field, and nothing is kept", async ({
  page,
}) => {
  await openTheTart(page, "yield-weight-after-baking-refused", {
    ...THE_TART,
    recipe: PARIS_BREST,
  });
  const refused = failCommand(page, {
    command: "changeRecipe",
    arguments: [
      TART_ID,
      {
        yield: { value: "10", unit: "piece" },
        yieldNoun: "pièces",
        pieceWeightAfterBaking: { value: "0", unit: "gram" },
      },
    ],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "pieceWeightAfterBaking", reason: "not_above_zero" },
    },
  });

  await yieldChip(page).click();
  await field(page, WEIGHT_AFTER_BAKING).fill("0");
  await page.getByRole("button", { name: "Enregistrer" }).click();

  // The field keeps its hint before what is said.
  await expect(field(page, WEIGHT_AFTER_BAKING)).toHaveAccessibleDescription(
    /(^|\. )Écris un poids plus grand que zéro, comme 70 ou 1,5, ou vide le champ\.$/u,
  );
  await expect(field(page, WEIGHT_AFTER_BAKING)).toHaveAttribute("aria-invalid", "true");
  await expect(field(page, "Rendement")).not.toHaveAttribute("aria-invalid", "true");
  await expect(page.getByRole("dialog")).toBeVisible();
  await expect(yieldChip(page)).toHaveText("10 pièces par fournée");
  expect(refused).toHaveLength(1);
  await keepScreen(page);
});

test("CPT-26.23 AC3, AC4: the crème citron, whose yield is 1,5 kg, has no weight after baking in its form, and leaving pieces sends none", async ({
  page,
}) => {
  const curd = aRecipe()
    .withId(TART_ID)
    .named("Crème citron")
    .yielding("1,5", "kilogram", "1,5 kg")
    .build();
  await openTheTart(page, "yield-in-a-mass", { ...THE_TART, recipe: curd });

  await yieldChip(page).click();
  await expect(field(page, "Rendement")).toHaveValue("1,5");
  await expect(field(page, WEIGHT_AFTER_BAKING)).toHaveCount(0);
  await expect(withoutValuesBox(page)).toBeVisible();
  await keepScreen(page);

  // The Paris-brest weighed, its yield changed to a mass: the field goes, and no weight is sent,
  // the core giving it up with the pieces.
  await page.keyboard.press("Escape");
  const weighed = aRecipe()
    .withId(TART_ID)
    .named("Paris-brest individuel")
    .yielding("10", "piece", "10 pièces", "pièces")
    .weighing("70", "10 pièces de 70 g")
    .build();
  answerTheRecipePage(page, { ...THE_TART, recipe: weighed });
  await page.reload();
  const sent = answerTheChange(
    page,
    { yield: { value: "1", unit: "kilogram" }, yieldNoun: null },
    aRecipe()
      .withId(TART_ID)
      .named("Paris-brest individuel")
      .yielding("1", "kilogram", "1 kg")
      .build(),
  );
  answerTheCost(page, COST);
  await yieldChip(page).click();
  await expect(field(page, WEIGHT_AFTER_BAKING)).toHaveValue("70");
  await field(page, "Rendement").fill("1");
  await chooseUnit(page, "Kilogramme");
  await expect(field(page, WEIGHT_AFTER_BAKING)).toHaveCount(0);
  await page.getByRole("button", { name: "Enregistrer" }).click();
  await expect(yieldChip(page)).toHaveText("1 kg par fournée");
  expect(sent).toHaveLength(1);
});

test('CPT-26.23 AC3, AC4: "Sans valeurs nutritionnelles" checked on the café crème is sent with its yield, and the recipe comes back marked', async ({
  page,
}) => {
  const coffee = aRecipe()
    .withId(TART_ID)
    .named("Café crème")
    .yielding("1", "piece", "1 tasse", "tasse")
    .build();
  await openTheTart(page, "yield-without-values", { ...THE_TART, recipe: coffee });
  const marked = aRecipe()
    .withId(TART_ID)
    .named("Café crème")
    .yielding("1", "piece", "1 tasse", "tasse")
    .withoutNutritionValues()
    .build();
  const sent = answerTheChange(
    page,
    { yield: { value: "1", unit: "piece" }, yieldNoun: "tasse", withoutNutritionValues: true },
    marked,
  );
  answerTheCost(page, COST);

  await yieldChip(page).click();
  await expect(withoutValuesBox(page)).toHaveAccessibleDescription(
    "Pour une infusion, dont les valeurs ne se tirent pas des feuilles\u202f: ses allergènes seuls, sur l'onglet Étiquette et les étiquettes.",
  );
  await withoutValuesBox(page).check();
  await expect(withoutValuesBox(page)).toBeChecked();
  // The weight stays, empty (call 7 of "The missing mockups of AL").
  await expect(field(page, WEIGHT_AFTER_BAKING)).toHaveValue("");
  await keepScreen(page);
  await page.getByRole("button", { name: "Enregistrer" }).click();

  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(sent).toHaveLength(1);
  await yieldChip(page).click();
  await expect(withoutValuesBox(page)).toBeChecked();

  // Unchecked on the recipe marked, the mark is taken away.
  const unmarked = answerTheChange(
    page,
    { yield: { value: "1", unit: "piece" }, yieldNoun: "tasse", withoutNutritionValues: false },
    coffee,
  );
  await page.getByText(WITHOUT_VALUES, { exact: true }).click();
  await expect(withoutValuesBox(page)).not.toBeChecked();
  await page.getByRole("button", { name: "Enregistrer" }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(unmarked).toHaveLength(1);
});

test("CPT-07.25: a name another recipe has, the core naming none, is said beside the field without a name", async ({
  page,
}) => {
  await openTheTart(page, "name-used-by-another");
  failCommand(page, {
    command: "changeRecipe",
    arguments: [TART_ID, { name: "Flan vanille" }],
    refusal: { kind: "recipe_name_already_used", message: MESSAGE, data: {} },
  });

  await nameField(page).fill("Flan vanille");
  await nameField(page).press("Enter");

  await expect(nameField(page)).toHaveAccessibleDescription(
    "Ce nom est déjà celui d'une autre recette.",
  );
});

test("CPT-07.6: a recipe no longer there is said, with the way back to the recipes", async ({
  page,
}) => {
  const unknown = { kind: "unknown_recipe", message: MESSAGE } as const;
  failCommand(page, { command: "readRecipe", arguments: [TART_ID], refusal: unknown });
  failCommand(page, { command: "readRecipeCost", arguments: [TART_ID], refusal: unknown });
  // The page asks for the categories of its badges, then the way back opens the list.
  answerCommand(page, { command: "listCategories", arguments: [], answer: { categories: [] } });
  answerNoRecipe(page);
  await openScreen(page, {
    screen: Screen.RecipeEditing,
    state: "unknown",
    path: PATH_OF_THE_TART,
  });

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recette introuvable");
  await page.getByRole("link", { name: "Revenir aux recettes" }).click();
  await expect(page).toHaveURL(/\/$/u);
});

test("CPT-07.6: when the core fails to give the recipe, the page says so and asks again on demand", async ({
  page,
}) => {
  answerTheRecipePage(page, THE_TART);
  failCommand(page, {
    command: "readRecipeCost",
    arguments: [TART_ID],
    refusal: { kind: "database", message: MESSAGE },
  });
  await openScreen(page, {
    screen: Screen.RecipeEditing,
    state: "failed",
    path: PATH_OF_THE_TART,
  });

  await expect(page.getByRole("alert")).toHaveText("La recette n'a pas pu être chargée.");

  answerTheCost(page, COST);
  await page.getByRole("button", { name: "Réessayer" }).click();
  await expect(nameField(page)).toHaveValue("Tartelette citron meringuée");
});

const grams = (value: string): ComponentChange => ({ quantity: { value, unit: "gram" } });

/** The lines of the components, without the row that adds one, last. */
const lines = (page: Page) =>
  page
    .getByRole("region", { name: /^Composants/u })
    .locator("li.ui-row:not([data-add], [data-sunken])");
const lineOf = (page: Page, name: string) => lines(page).filter({ hasText: name });
/** The arguments of the change of a line of the tart. */
const changeOf = (
  line: ComponentOnItsPage,
  change: ComponentChange,
): [string, string, ComponentChange] => [TART_ID, line.id, change];

/** Answers a change of a line of the tart with the line given, from now on. */
const answerTheLineChange = (
  page: Page,
  line: ComponentOnItsPage,
  change: ComponentChange,
  answered: ComponentOnItsPage = line,
) =>
  answerCommand(page, {
    command: "changeComponent",
    arguments: changeOf(line, change),
    answer: answered,
  });

/** Answers a nudge of a line of the tart with the line given, from now on. */
const answerTheNudge = (
  page: Page,
  line: ComponentOnItsPage,
  nudge: QuantityNudge,
  answered: ComponentOnItsPage,
) =>
  answerCommand(page, {
    command: "nudgeComponentQuantity",
    arguments: [TART_ID, line.id, nudge],
    answer: answered,
  });

/**
 * Answers the removal of a line of the full tart, and the tart read again without it, its count
 * as the core writes it, from now on; returns the arguments of each removal.
 */
const answerTheRemoval = (page: Page, line: ComponentOnItsPage, componentsShown: string) => {
  const components = FULL_TART.components.filter(({ id }) => id !== line.id);
  answerCommand(page, {
    command: "readRecipe",
    arguments: [TART_ID],
    answer: { ...FULL_TART, componentsShown, components },
  });
  return answerCommand(page, {
    command: "removeComponent",
    arguments: [TART_ID, line.id],
    answer: null,
  });
};

async function openTheFullTart(page: Page, state: string, held = THE_FULL_TART): Promise<void> {
  await openTheTart(page, state, held);
}

const quantityField = (page: Page, name: string) =>
  page.getByRole("textbox", { name: `Quantité de ${name}`, exact: true });
const noteField = (page: Page, name: string) =>
  page.getByRole("textbox", { name: `Note de ${name}`, exact: true });
const lossField = (page: Page, name: string) =>
  page.getByRole("textbox", { name: `Perte de ${name}, en pourcentage`, exact: true });

test("CPT-07.6 AC2: each component is a line with its name, its note, what it is, its loss, its quantity and what it costs", async ({
  page,
}) => {
  await openTheFullTart(page, "lines");

  await expect(page.getByRole("heading", { level: 2, name: "Composants 5" })).toBeVisible();
  await expect(lines(page)).toHaveCount(5);
  await expect(
    lineOf(page, "Crème citron").getByRole("link", { name: "Crème citron" }),
  ).toHaveAttribute("href", `/recettes/${LEMON_CURD.id}`);
  await expect(
    lineOf(page, "Beurre doux").getByRole("link", { name: "Beurre doux" }),
  ).toHaveAttribute("href", `/achats/articles/${BUTTER.id}`);
  await expect(quantityField(page, "Crème citron")).toHaveValue("600");
  await expect(lineOf(page, "Crème citron")).toContainText("Recette, Bases");
  await expect(lineOf(page, "Crème citron")).toContainText("6,15 €");
  await expect(noteField(page, "Beurre doux")).toHaveValue("pour les moules");
  await expect(lineOf(page, "Beurre doux")).toContainText("Ingrédient");
  await expect(quantityField(page, "Citron vert")).toHaveValue("1");
  await expect(lineOf(page, "Citron vert")).toContainText("pièce");
  await expect(lossField(page, "Citron vert")).toHaveValue("60");
  await expect(lineOf(page, "Citron vert")).toContainText("manque");
  await expect(lossField(page, "Crème citron")).toHaveCount(0);
});

test("Recette rc.5 A: the preferred offer, unseen, leaves no room before the loss, which reads right after the type", async ({
  page,
}) => {
  await openTheFullTart(page, "loss-after-kind");
  const lime = lineOf(page, "Citron vert");
  const kind = await lime.locator(".component-line-kind").boundingBox();
  const loss = await lime.locator(".component-line-loss").boundingBox();
  const offer = await lime.locator(".component-line-offer").boundingBox();

  expect(kind).not.toBeNull();
  expect(loss).not.toBeNull();
  expect(offer).not.toBeNull();
  // "Ingrédient" is under 80 wide: the loss starts there, and the offer only after it.
  expect((loss?.x ?? 0) - (kind?.x ?? 0)).toBeLessThan(80);
  expect(offer?.x ?? 0).toBeGreaterThanOrEqual((loss?.x ?? 0) + (loss?.width ?? 0) - 1);
  await keepScreen(page);
});

test("CPT-07.6 AC2: an empty note and a missing loss show nothing until their line is hovered or focused, as in the mockup", async ({
  page,
}) => {
  await openTheFullTart(page, "empty-fields");
  const curdNote = noteField(page, "Crème citron");
  const butterLoss = lineOf(page, "Beurre doux").locator(".component-line-loss");

  await expect(curdNote).toHaveCSS("width", "24px");
  await expect(butterLoss).toHaveCSS("opacity", "0");
  await expect(lineOf(page, "Citron vert").locator(".component-line-loss")).toHaveCSS(
    "opacity",
    "1",
  );

  await lossField(page, "Beurre doux").focus();
  await expect(butterLoss).toHaveCSS("opacity", "1");
  await lineOf(page, "Crème citron").hover();
  await expect(curdNote).toHaveAttribute("placeholder", "ajouter une note");
  await expect(curdNote).not.toHaveCSS("width", "24px");
  await lossField(page, "Beurre doux").focus();
  await keepScreen(page);
});

test("CPT-07.6 AC2: a quantity typed in place is sent in the unit of the line, and the line shows what the cost read again says", async ({
  page,
}) => {
  await openTheFullTart(page, "quantity");
  const changed = nudgedTo(BUTTER_LINE, ["25", "gram", "g"]);
  const sent = answerTheLineChange(page, BUTTER_LINE, grams("25"), changed);
  const recosted = aRecipeCost()
    .of(FULL_TART)
    .withLine(BUTTER_LINE, "0,24 €", ["3 %", "0", "2.6"])
    .build();
  answerTheCost(page, recosted);

  await quantityField(page, "Beurre doux").fill("25");
  await quantityField(page, "Beurre doux").press("Enter");

  await expect(lineOf(page, "Beurre doux")).toContainText("0,24 €");
  await expect(quantityField(page, "Beurre doux")).toHaveValue("25");
  // Answered only for the line of the butter, of the tart, in grams.
  expect(sent).toHaveLength(1);
});

test("CPT-07.6 AC2: plus adds 10 grams to a quantity in grams, minus takes a piece from a quantity in pieces, never down to zero", async ({
  page,
}) => {
  await openTheFullTart(page, "steps");
  const sent = answerTheNudge(page, CURD_LINE, "up", nudgedTo(CURD_LINE, ["610", "gram", "g"]));
  answerTheCost(page, THE_FULL_TART.cost);

  await page.getByRole("button", { name: "Augmenter la quantité de Crème citron" }).click();
  await expect.poll(() => sent.length).toBe(1);
  await expect(quantityField(page, "Crème citron")).toHaveValue("610");
  await expect(
    page.getByRole("button", { name: "Diminuer la quantité de Citron vert" }),
  ).toBeDisabled();
});

test("CPT-07.6 AC2: two clicks on plus before the first answer add two steps, sent one after the other", async ({
  page,
}) => {
  await openTheFullTart(page, "steps-in-a-row");
  const held = answerCommandOnceReleased(page, {
    command: "nudgeComponentQuantity",
    arguments: [TART_ID, CURD_LINE.id, "up"],
    answer: nudgedTo(CURD_LINE, ["610", "gram", "g"]),
  });
  answerTheCost(page, THE_FULL_TART.cost);
  const plus = page.getByRole("button", { name: "Augmenter la quantité de Crème citron" });

  await plus.click();
  await expect.poll(() => held.received.length).toBe(1);
  // The answer given last answers the second nudge, which the core takes from 610 g.
  const second = answerTheNudge(page, CURD_LINE, "up", nudgedTo(CURD_LINE, ["620", "gram", "g"]));
  await plus.click();
  // The second step waits for the first to be answered.
  expect(second).toHaveLength(0);
  held.release();

  await expect.poll(() => second.length).toBe(1);
  expect(held.received).toHaveLength(1);
  await expect(quantityField(page, "Crème citron")).toHaveValue("620");
});

test("CPT-07.6 AC2: a step after a quantity typed in place starts from what was typed", async ({
  page,
}) => {
  await openTheFullTart(page, "typed-then-step");
  const held = answerCommandOnceReleased(page, {
    command: "changeComponent",
    arguments: changeOf(CURD_LINE, grams("700")),
    answer: nudgedTo(CURD_LINE, ["700", "gram", "g"]),
  });
  const second = answerTheNudge(page, CURD_LINE, "up", nudgedTo(CURD_LINE, ["710", "gram", "g"]));
  answerTheCost(page, THE_FULL_TART.cost);

  await quantityField(page, "Crème citron").fill("700");
  await quantityField(page, "Crème citron").press("Enter");
  await page.getByRole("button", { name: "Augmenter la quantité de Crème citron" }).click();
  await expect.poll(() => held.received.length).toBe(1);
  expect(second).toHaveLength(0);
  held.release();

  await expect.poll(() => second.length).toBe(1);
  expect(held.received).toHaveLength(1);
  await expect(quantityField(page, "Crème citron")).toHaveValue("710");
});

test("CPT-07.6 AC2: when minus reaches the smallest quantity it is disabled, and the focus goes to plus", async ({
  page,
}) => {
  const { twoLimes, line: twoLimesLine } = twoLimesTart();
  await openTheFullTart(page, "minus-floor", { ...THE_FULL_TART, recipe: twoLimes });
  const sent = answerTheNudge(
    page,
    twoLimesLine,
    "down",
    nudgedTo(twoLimesLine, ["1", "piece", "pièce"], false),
  );
  answerTheCost(page, THE_FULL_TART.cost);
  const minus = page.getByRole("button", { name: "Diminuer la quantité de Citron vert" });

  await minus.focus();
  await page.keyboard.press("Enter");

  await expect(minus).toBeDisabled();
  await expect(
    page.getByRole("button", { name: "Augmenter la quantité de Citron vert" }),
  ).toBeFocused();
  expect(sent).toHaveLength(1);
});

/** The tart of two limes, a line in pieces one nudge above the smallest quantity, and that line. */
function twoLimesTart() {
  const twoLimes = aRecipe()
    .withId(TART_ID)
    .withIngredient(LIME, ["2", "piece", "pièces"])
    .counting("1")
    .build();
  const line = twoLimes.components[0];
  if (line === undefined) {
    throw new Error("The recipe of the limes has a line.");
  }
  return { twoLimes, line };
}

test("CPT-23.8: a second click on minus before the first is answered, which reaches the smallest quantity, sends nothing and says nothing", async ({
  page,
}) => {
  const { twoLimes, line } = twoLimesTart();
  await openTheFullTart(page, "minus-floor-twice", { ...THE_FULL_TART, recipe: twoLimes });
  const held = answerCommandOnceReleased(page, {
    command: "nudgeComponentQuantity",
    arguments: [TART_ID, line.id, "down"],
    answer: nudgedTo(line, ["1", "piece", "pièce"], false),
  });
  answerTheCost(page, THE_FULL_TART.cost);
  const minus = page.getByRole("button", { name: "Diminuer la quantité de Citron vert" });

  await minus.click();
  await minus.click();
  await expect.poll(() => held.received.length).toBe(1);
  held.release();

  await expect(minus).toBeDisabled();
  await expect(quantityField(page, "Citron vert")).toHaveValue("1");
  await expect(quantityField(page, "Citron vert")).toHaveAccessibleDescription("");
  await expect(lineOf(page, "Citron vert").getByRole("alert")).toHaveCount(0);
  expect(held.received).toHaveLength(1);
});

test("CPT-23.8: when minus reaches the smallest quantity after the focus left it, the focus stays where it went", async ({
  page,
}) => {
  const { twoLimes, line } = twoLimesTart();
  await openTheFullTart(page, "minus-floor-focus-left", { ...THE_FULL_TART, recipe: twoLimes });
  const held = answerCommandOnceReleased(page, {
    command: "nudgeComponentQuantity",
    arguments: [TART_ID, line.id, "down"],
    answer: nudgedTo(line, ["1", "piece", "pièce"], false),
  });
  answerTheCost(page, THE_FULL_TART.cost);
  const minus = page.getByRole("button", { name: "Diminuer la quantité de Citron vert" });

  await minus.click();
  await expect.poll(() => held.received.length).toBe(1);
  await noteField(page, "Citron vert").focus();
  held.release();

  await expect(minus).toBeDisabled();
  await expect(noteField(page, "Citron vert")).toBeFocused();
});

test("CPT-07.6 AC2: a note changed in place is sent as typed, and one emptied is sent empty, which removes it", async ({
  page,
}) => {
  await openTheFullTart(page, "note");
  const changed = answerTheLineChange(page, BUTTER_LINE, { note: " pour les cercles " });
  const removed = answerTheLineChange(page, BUTTER_LINE, { note: "" });
  answerTheCost(page, THE_FULL_TART.cost);

  await noteField(page, "Beurre doux").fill(" pour les cercles ");
  await noteField(page, "Beurre doux").press("Enter");
  await expect.poll(() => changed.length).toBe(1);
  await noteField(page, "Beurre doux").fill("");
  await noteField(page, "Beurre doux").press("Enter");
  await expect.poll(() => removed.length).toBe(1);
  expect(changed).toHaveLength(1);
});

test("CPT-07.6 AC2, CPT-23.9 AC2: a loss changed in place is sent as typed, one emptied is sent empty, which removes it, and one of 100 the core refuses is said beside the field", async ({
  page,
}) => {
  await openTheFullTart(page, "loss");
  const refused = failCommand(page, {
    command: "changeComponent",
    arguments: changeOf(LIME_LINE, { loss: "100" }),
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "loss", reason: "not_below_a_hundred" },
    },
  });
  const changed = answerTheLineChange(page, LIME_LINE, { loss: "12,5" });
  const removed = answerTheLineChange(page, LIME_LINE, { loss: "" });
  answerTheCost(page, THE_FULL_TART.cost);

  await lossField(page, "Citron vert").fill("100");
  await lossField(page, "Citron vert").press("Enter");
  await expect(lossField(page, "Citron vert")).toHaveAccessibleDescription(
    "Écris un pourcentage d'au moins 0 et de moins de 100, comme 20.",
  );
  await keepScreen(page);
  expect(refused).toHaveLength(1);
  await lossField(page, "Citron vert").fill("12,5");
  await lossField(page, "Citron vert").press("Enter");
  await expect.poll(() => changed.length).toBe(1);
  await lossField(page, "Citron vert").fill("");
  await lossField(page, "Citron vert").press("Enter");
  await expect.poll(() => removed.length).toBe(1);
  expect(changed).toHaveLength(1);
});

// The offers of the butter, as listOffersOfArticle answers them: the plaque of the dairy, the
// preferred one, and the carton of the wholesaler, without a price.
const DAIRY_PLAQUE = aShownOffer().build();
const WHOLESALER_CARTON = aShownOffer()
  .withId("00000000-0000-4000-8000-0000000007b2")
  .from("Grossiste exemple")
  .inAPack("carton de 10 kg", "Carton de 10 kg")
  .withoutAPrice()
  .notPreferred()
  .build();
const offerOf = (page: Page, name: string) =>
  lineOf(page, name).getByRole("button", { name: new RegExp(`^Offre de ${name}`) });

test("Recette rc.5 A: the offer of an ingredient is said under the pointer, its menu lists the offers of its article with their unit prices, and an offer chosen is sent and said with a lock", async ({
  page,
}) => {
  await openTheFullTart(page, "offer-choice");
  answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER.id],
    answer: {
      offers: [DAIRY_PLAQUE, WHOLESALER_CARTON],
      variants: [],
      canBeCompared: true,
      todayShown: "30 nov. 2026",
    },
  });
  const pinnedLine: ComponentOnItsPage =
    BUTTER_LINE.kind === "ingredient"
      ? { ...BUTTER_LINE, offerId: WHOLESALER_CARTON.id }
      : BUTTER_LINE;
  const chosen = answerTheLineChange(
    page,
    BUTTER_LINE,
    { offerId: WHOLESALER_CARTON.id },
    pinnedLine,
  );
  answerTheCost(page, THE_FULL_TART.cost);
  const offer = lineOf(page, "Beurre doux").locator(".component-line-offer");

  await expect(offer).toHaveCSS("opacity", "0");
  await lineOf(page, "Beurre doux").hover();
  await expect(offer).toHaveCSS("opacity", "1");
  await expect(offerOf(page, "Beurre doux")).toHaveText("offre retenue");
  await offerOf(page, "Beurre doux").click();
  const menu = page.getByRole("menu");
  await expect(menu.getByRole("menuitemradio")).toHaveText([
    /L'offre retenue de l'article.*Laiterie exemple aujourd'hui.*9,40/,
    /Laiterie exemple, plaque de 1 kg.*9,40/,
    /Grossiste exemple, carton de 10 kg.*sans prix/,
  ]);
  await expect(menu.getByRole("menuitemradio", { checked: true })).toHaveCount(1);
  await keepScreen(page);
  await menu.getByRole("menuitemradio", { name: /Grossiste exemple/ }).click();

  await expect.poll(() => chosen.length).toBe(1);
  await expect(offerOf(page, "Beurre doux")).toHaveText("Grossiste exemple, sans prix");
  await expect(offer).toHaveAttribute("data-tone", "warn");
  await page.mouse.move(0, 0);
  await expect(offer).toHaveCSS("opacity", "1");
});

// The carton of the wholesaler with a brand, a range, a label and a note, which the butter line is
// pinned on, and the plaque of the dairy with a note alone.
const DETAILED_CARTON = aShownOffer()
  .withId(WHOLESALER_CARTON.id)
  .from("Grossiste exemple")
  .inAPack("carton de 10 kg", "Carton de 10 kg")
  .notPreferred()
  .detailed({ brand: "Marque exemple", range: "Baratte", label: "bio", note: "Épuisé en décembre" })
  .build();
const NOTED_PLAQUE = aShownOffer().detailed({ note: "Livrée le mardi" }).build();

/** The full tart, its butter pinned on the detailed carton, whose offers are answered. */
async function openTheTartPinnedOnTheCarton(page: Page, state: string): Promise<void> {
  const recipe = {
    ...FULL_TART,
    components: FULL_TART.components.map((line) =>
      line.id === BUTTER_LINE.id && line.kind === "ingredient"
        ? { ...line, offerId: DETAILED_CARTON.id }
        : line,
    ),
  };
  answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER.id],
    answer: {
      offers: [NOTED_PLAQUE, DETAILED_CARTON],
      variants: [],
      canBeCompared: true,
      todayShown: "30 nov. 2026",
    },
  });
  await openTheFullTart(page, state, { ...THE_FULL_TART, recipe });
}

test("Recette rc.5 A: a line pinned on an offer says its tags and its note under its subtitle, its quantity and its cost on the line of its name", async ({
  page,
}) => {
  await openTheTartPinnedOnTheCarton(page, "offer-details");
  const butter = lineOf(page, "Beurre doux");

  await expect(page.getByRole("heading", { level: 2, name: /^Composants/u })).toHaveAccessibleName(
    "Composants 5, dont 1 sur une offre choisie",
  );
  await expect(butter.locator(".offer-tag")).toHaveText(["Marque exemple", "Baratte", "bio"]);
  await expect(butter.locator(".component-line-offer-note")).toHaveText("Épuisé en décembre");
  await expect(lineOf(page, "Citron vert").locator(".component-line-offer-details")).toHaveCount(0);
  const [offer, details, name, quantity] = await Promise.all([
    butter.locator(".component-line-offer").boundingBox(),
    butter.locator(".component-line-offer-details").boundingBox(),
    butter.getByRole("link", { name: "Beurre doux" }).boundingBox(),
    quantityField(page, "Beurre doux").boundingBox(),
  ]);
  expect(details?.y).toBeGreaterThanOrEqual((offer?.y ?? 0) + (offer?.height ?? 0));
  // At the top of the line, as the mockup draws it, not in the middle of its height.
  expect(quantity?.y).toBeLessThan((name?.y ?? 0) + (name?.height ?? 0));
  await keepScreen(page);
});

test("Recette rc.5 A: the menu says the brand, range, label and note of each offer under it", async ({
  page,
}) => {
  await openTheTartPinnedOnTheCarton(page, "offer-details-menu");

  await offerOf(page, "Beurre doux").click();
  const menu = page.getByRole("menu");
  await expect(menu.getByRole("menuitemradio")).toHaveText([
    /L'offre retenue de l'article/,
    /Laiterie exemple, plaque de 1 kg.*«\u202fLivrée le mardi\u202f»/,
    /Grossiste exemple, carton de 10 kg.*Marque exemple, Baratte, bio\. «\u202fÉpuisé en décembre\u202f»/,
  ]);
  await keepScreen(page);
});

const FLOUR = { id: "00000000-0000-4000-8000-0000000006a4", name: "Farine T55" } as const;
const SUGAR = { id: "00000000-0000-4000-8000-0000000006a5", name: "Sucre semoule" } as const;

/**
 * The full tart whose cost is costed at the butter of 28 juil., 130 days ago, the flour of the
 * pastry of 2 juin, 186 days ago, and the sugar of the meringue of 3 nov., 32 days ago.
 */
async function openTheTartWithOldPrices(page: Page, state: string): Promise<void> {
  const cost = costOfTheFullTart()
    .datedPrice(BUTTER_LINE, BUTTER, "28 juil.", 130)
    .datedPrice(PASTRY_LINE, FLOUR, "2 juin", 186, "Pâte sucrée")
    .datedPrice(MERINGUE_LINE, SUGAR, "3 nov.", 32, "Meringue italienne")
    .build();
  await openTheFullTart(page, state, { ...THE_FULL_TART, cost });
}

const oldPricesOf = (page: Page) => page.getByRole("list", { name: "Prix anciens" });

test("Recette rc.5 E: a price older than the days the station sets is said on its line, counted in the heading and the subtitle, and listed in the inspector with Relever", async ({
  page,
}) => {
  await openTheTartWithOldPrices(page, "old-prices");

  await expect(page.getByRole("heading", { level: 2, name: /^Composants/u })).toHaveAccessibleName(
    "Composants 5, dont 2 avec un prix ancien",
  );
  await expect(page.locator(".recipe-header-old")).toHaveText(", 2 prix anciens");
  await expect(lineOf(page, "Beurre doux").locator(".component-line-aged")).toHaveText(
    ", prix du 28 juil.",
  );
  await expect(lineOf(page, "Pâte sucrée").locator(".component-line-aged")).toHaveText(
    ", 1 prix ancien",
  );
  await expect(lineOf(page, "Meringue italienne").locator(".component-line-aged")).toHaveCount(0);
  await expect(oldPricesOf(page).getByRole("listitem")).toHaveText([
    /^Beurre douxdu 28 juil\., il y a 130 jours/u,
    /^Farine T55, dans Pâte sucréedu 2 juin, il y a 186 jours/u,
  ]);
  await expect(page.getByRole("button", { name: "Relever le prix de Farine T55" })).toBeVisible();
  await expect(page.getByRole("heading", { level: 2, name: "Prix anciens 2" })).toBeVisible();
  await expect(
    page.getByText("Un prix devient ancien après 90 jours, réglable dans Réglages."),
  ).toBeVisible();
  await keepScreen(page);
});

test("Recette rc.5 E: a price is old only after the days the station sets, and no part says them when none is", async ({
  page,
}) => {
  answerEveryCall(page, "read_old_price_setting", { days: 200 });
  await openTheTartWithOldPrices(page, "old-prices-none");

  await expect(page.getByRole("heading", { level: 2, name: "Composants 5" })).toBeVisible();
  await expect(page.locator(".component-line-aged")).toHaveCount(0);
  await expect(page.locator(".recipe-header-old")).toHaveCount(0);
  await expect(oldPricesOf(page)).toHaveCount(0);
});

test("CPT-07.6 AC2, CPT-23.9 AC4: a quantity the core refuses is said beside the field", async ({
  page,
}) => {
  await openTheFullTart(page, "quantity-refused");
  failCommand(page, {
    command: "changeComponent",
    arguments: changeOf(CURD_LINE, grams("2")),
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "quantity" },
    },
  });

  await quantityField(page, "Crème citron").fill("2");
  await quantityField(page, "Crème citron").press("Enter");

  await expect(quantityField(page, "Crème citron")).toHaveAccessibleDescription(
    "Écris un nombre plus grand que zéro, comme 20 ou 1,5.",
  );
});

test("CPT-07.6 AC2, CPT-07.12: the bin hides the line at once, the focus on the heading of the components, and sends its removal at once, the recipe and the cost read again; its banner closed sends nothing more", async ({
  page,
}) => {
  await openTheFullTart(page, "removed");
  const removed = answerTheRemoval(page, MERINGUE_LINE, "4");
  const costs = answerTheCost(page, THE_FULL_TART.cost);

  await page.getByRole("button", { name: "Retirer Meringue italienne de la recette" }).click();

  await expect(lines(page)).toHaveCount(4);
  await expect(lineOf(page, "Meringue italienne")).toHaveCount(0);
  // The count is the core's, read again once it answered the removal.
  await expect(page.getByRole("heading", { level: 2, name: /^Composants/u })).toBeFocused();
  await expect.poll(() => costs.length).toBe(1);
  await expect(page.getByRole("heading", { level: 2, name: "Composants 4" })).toBeFocused();
  // Answered only for the line of the meringue, of the tart.
  expect(removed).toHaveLength(1);

  await page.getByRole("button", { name: "Fermer" }).click();
  expect(removed).toHaveLength(1);
  expect(commandsCalledBy(page)).not.toContain("undo_deletion");
});

test("CPT-07.6 AC2, CPT-07.12: the focus goes back to the heading of the components when the banner that had it closes, before the cost is read again", async ({
  page,
}) => {
  await openTheFullTart(page, "removed-focus-at-once");
  answerTheRemoval(page, BUTTER_LINE, "4");
  const costs = answerCommandOnceReleased(page, {
    command: "readRecipeCost",
    arguments: [TART_ID],
    answer: THE_FULL_TART.cost,
  });

  await page.getByRole("button", { name: "Retirer Beurre doux de la recette" }).click();
  await page.getByRole("button", { name: "Fermer" }).click();
  await expect.poll(() => costs.received.length).toBe(1);

  await expect(page.getByRole("heading", { level: 2, name: /^Composants/u })).toBeFocused();
  costs.release();
});

test("CPT-07.6 AC2, CPT-07.12: a removal that does not reach the core brings its line back at its place, closes its banner, and says why where it was", async ({
  page,
}) => {
  await openTheFullTart(page, "removal-unreachable");
  failToReachCommand(page, { command: "removeComponent", arguments: [TART_ID, BUTTER_LINE.id] });

  await page.getByRole("button", { name: "Retirer Beurre doux de la recette" }).click();
  await expect(page.getByRole("button", { name: "Annuler", exact: true })).toHaveCount(0);

  await expect(page.getByRole("alert").filter({ hasText: "Beurre doux" })).toHaveText(
    "Le composant «\u202fBeurre doux\u202f» n'a pas été retiré. Comptoir ne répond pas. Vérifie ta connexion à Internet, puis réessaie.",
  );
  await expect(lines(page)).toHaveCount(5);
  await expect(lines(page).nth(3)).toContainText("Beurre doux");
});

// The tart with its four priced components, the lime left out: a complete cost, 9,20 € the batch
// of 12, 0,77 € a piece.
const PRICED_TART = aRecipe()
  .withId(TART_ID)
  .inCategory(TARTS)
  .withRecipe(LEMON_CURD, ["600", "gram", "g"], { category: BASES })
  .withRecipe(PASTRY, ["360", "gram", "g"], { category: BASES })
  .withRecipe(MERINGUE, ["300", "gram", "g"], { category: BASES })
  .withIngredient(BUTTER, ["20", "gram", "g"], { note: "pour les moules" })
  .counting("4")
  .build();

type PricedTartCost = {
  readonly curd: string;
  readonly total: string;
  readonly shares: readonly (readonly [string, string, string])[];
  readonly sharesSaid: string;
};

// The priced tart once its curd costs 3,05 €, then 1 €, as the core writes each cost.
const CURD_AT_3_05: PricedTartCost = {
  curd: "3,05 €",
  total: "6,10 €",
  shares: [
    ["50 %", "0", "50"],
    ["27 %", "50", "27.21"],
    ["20 %", "77.21", "19.68"],
    ["3 %", "96.89", "3.11"],
  ],
  sharesSaid: "Crème citron 50 %, Pâte sucrée 27 %, Meringue italienne 20 %, Beurre doux 3 %",
};
const CURD_AT_1: PricedTartCost = {
  curd: "1,00 €",
  total: "4,05 €",
  shares: [
    ["25 %", "0", "24.69"],
    ["41 %", "24.69", "40.99"],
    ["30 %", "65.68", "29.63"],
    ["5 %", "95.31", "4.69"],
  ],
  sharesSaid: "Crème citron 25 %, Pâte sucrée 41 %, Meringue italienne 30 %, Beurre doux 5 %",
};

function costOfThePricedTart(
  { curd, total, shares, sharesSaid }: PricedTartCost = {
    curd: "6,15 €",
    total: "9,20 €",
    shares: SHARES_OF_THE_PRICED_TART,
    sharesSaid: SHARES_SAID_OF_THE_PRICED_TART,
  },
) {
  const [curdLine, pastryLine, meringueLine, butterLine] = PRICED_TART.components;
  if (
    curdLine === undefined ||
    pastryLine === undefined ||
    meringueLine === undefined ||
    butterLine === undefined
  ) {
    throw new Error("The priced tart has four components.");
  }
  const [curdShare, pastryShare, meringueShare, butterShare] = shares;
  return aRecipeCost()
    .of(PRICED_TART)
    .perUnit("0,77 €", "par pièce")
    .totalling(total)
    .withLine(curdLine, curd, curdShare)
    .withLine(pastryLine, "1,66 €", pastryShare)
    .withLine(meringueLine, "1,20 €", meringueShare)
    .withLine(butterLine, "0,19 €", butterShare)
    .sayingTheShares(sharesSaid)
    .build();
}

const THE_PRICED_TART: RecipePageHeld = {
  ...THE_FULL_TART,
  recipe: PRICED_TART,
  cost: costOfThePricedTart(),
};

/** The inspector's cost, named as its title, complete or not. */
const costCard = (page: Page) =>
  page.getByRole("region", { name: /^Coût de revient( complet)?$/u });
const costFigure = (page: Page) => costCard(page).locator(".ui-figure");
const costLines = (page: Page) => costCard(page).locator(".ui-line");
const countedLines = (page: Page) =>
  page.getByRole("region", { name: "Ce qui est déjà compté" }).locator(".ui-line");
const causesOf = (page: Page) =>
  costCard(page).getByRole("region", { name: "Ce qui manque au coût" }).locator(".ui-line");
const timesOf = (page: Page) => page.getByRole("region", { name: "Les temps" }).locator(".ui-line");
/** The button that opens the parts the cost leaves out, under its total. */
const leftOutToggle = (page: Page) =>
  costCard(page).getByRole("button", { name: /hors du coût$/u });

/** The four parts of the tart and its total, each line its label, its detail and its value. */
const PARTS_OF_THE_TART = [
  written("Matière9,60 € la fournée, au prix des offres retenues0,80 €"),
  written("Main d'oeuvre1 h 12 de travail à 20,00 € de l'heure2,00 €"),
  written("ÉnergieFour ventilé, Plaque à induction et Batteur mélangeur0,04 €"),
  written("Part de l'atelier1 h 12 à 9,00 € de l'heure, le coût de l'atelier0,90 €"),
];

test("CPT-14.3 AC1: the tart shows its full cost per piece, its batch before the costs of each channel, the stack and its four parts with their detail, and Les temps, as in the mockup", async ({
  page,
}) => {
  await openTheFullTart(page, "full-cost", THE_TART_PRICED);

  await expect(costCard(page).getByRole("heading", { level: 2 })).toHaveText(
    "Coût de revient complet",
  );
  await expect(costFigure(page)).toHaveText(written("3,74 € par pièce"));
  await expect(costCard(page)).toContainText(
    written("44,93 € la fournée de 12 pièces, avant les coûts de chaque canal."),
  );
  const stack = costCard(page).getByRole("img");
  await expect(stack).toHaveAccessibleName(
    written("Matière 21 %, Main d'oeuvre 53 %, Énergie 1 %, Part de l'atelier 24 %"),
  );
  // Each part drawn where the core draws it, on a stack of 100.
  const drawn = stack.locator("g > rect");
  await expect(drawn).toHaveCount(4);
  for (const [place, [start, width]] of [
    ["0", "21.36"],
    ["21.36", "53.42"],
    ["74.78", "1.18"],
    ["75.96", "24.04"],
  ].entries()) {
    await expect(drawn.nth(place)).toHaveAttribute("x", `${start}%`);
    await expect(drawn.nth(place)).toHaveAttribute("width", `${width}%`);
  }
  await expect(costLines(page)).toHaveText([...PARTS_OF_THE_TART, written("Par pièce3,74 €")]);
  await expect(costLines(page).locator(".ui-line-swatch")).toHaveCount(4);
  await expect(timesOf(page)).toHaveText([
    written("Travail13,33 € la fournée40 min"),
    written("Four ventilé0,38 € d'énergie25 min"),
    "Reposnon compté2 h",
  ]);
  await keepScreen(page);
});

test("CPT-14.3 AC2, rc.2 counted parts: with labour left out the heading says nothing beside its title, the line of labour is struck through in the parts left out, closed under the total, and the totals are those without it", async ({
  page,
}) => {
  answerCommand(page, {
    command: "readStationPreferences",
    arguments: [],
    answer: { countedParts: { labour: false, energy: true, workshop: true }, channelId: null },
  });
  await openTheFullTart(page, "without-labour", THE_TART_PRICED);

  await expect(costCard(page).locator(".ui-section-header")).toHaveText("Coût de revient complet");
  await expect(costFigure(page)).toHaveText(written("1,74 € par pièce"));
  await expect(costCard(page)).toContainText(written("20,93 € la fournée de 12 pièces"));
  await expect(costLines(page).filter({ hasText: "Main d'oeuvre" })).toHaveCount(0);
  await expect(leftOutToggle(page)).toHaveText("1 partie hors du coût");
  await expect(leftOutToggle(page)).toHaveAttribute("aria-expanded", "false");
  await leftOutToggle(page).click();
  await expect(leftOutToggle(page)).toHaveAttribute("aria-expanded", "true");
  const labour = costLines(page).filter({ hasText: "Main d'oeuvre" });
  await expect(labour).toHaveAttribute("data-struck", "");
  await expect(labour.locator(".ui-line-label")).toHaveCSS("text-decoration-line", "line-through");
  await expect(labour).toContainText("1 h 12 de travail, hors du coût");
  await expect(costCard(page).getByRole("img").locator("g > rect")).toHaveCount(3);
  await expect(costLines(page).filter({ hasText: "Par pièce" })).toHaveText(
    written("Par pièce1,74 €"),
  );
  await expect(timesOf(page).first()).toHaveText("Travailhors du coût40 min");
  await keepScreen(page);
});

/** The tart with its energy and its share of the workshop left out, opened on the state. */
async function openTheTartWithoutEnergyNorWorkshop(page: Page, state: string): Promise<void> {
  const counted = ENERGY_AND_WORKSHOP_LEFT_OUT.countedParts;
  answerCommand(page, {
    command: "readStationPreferences",
    arguments: [],
    answer: { countedParts: counted, channelId: null },
  });
  answerCommand(page, {
    command: "readFullCost",
    arguments: [TART_ID, counted],
    answer: fullCostOfTheTartWithoutEnergyNorWorkshop(TART_ID),
  });
  answerCommand(page, {
    command: "readStepCosts",
    arguments: [TART_ID, counted],
    answer: stepCostsOfTheTart(counted),
  });
  await openTheFullTart(page, state, THE_TART_PRICED);
}

test("rc.2 counted parts: with the energy and the share of the workshop left out the heading says nothing beside its title, their lines leave the counted ones for the parts left out, closed, and the steps say no energy", async ({
  page,
}) => {
  await openTheTartWithoutEnergyNorWorkshop(page, "energy-and-workshop-left-out");

  await expect(costCard(page).locator(".ui-section-header")).toHaveText("Coût de revient complet");
  await expect(costFigure(page)).toHaveText(written("2,80 € par pièce"));
  await expect(costCard(page)).toContainText(written("33,60 € la fournée de 12 pièces"));
  await expect(costLines(page)).toHaveText([
    written("Matière9,60 € la fournée, au prix des offres retenues0,80 €"),
    written("Main d'oeuvre1 h 12 de travail à 20,00 € de l'heure2,00 €"),
    written("Par pièce2,80 €"),
  ]);
  await expect(costLines(page).locator("[data-struck]")).toHaveCount(0);
  await expect(costCard(page).getByRole("img").locator("g > rect")).toHaveCount(2);
  const toggle = leftOutToggle(page);
  await expect(toggle).toHaveText("2 parties hors du coût");
  await expect(toggle).toHaveAttribute("aria-expanded", "false");
  await expect(page.locator(`[id="${await toggle.getAttribute("aria-controls")}"]`)).toBeHidden();
  await expect(timesOf(page).nth(1)).toHaveText("Four ventiléhors du coût25 min");
  await keepScreen(page);
});

test("rc.2 counted parts: the parts left out open on a click, the energy and the share of the workshop struck through and said hors du coût, and close and open again from the keyboard", async ({
  page,
}) => {
  await openTheTartWithoutEnergyNorWorkshop(page, "parts-left-out-open");

  const toggle = leftOutToggle(page);
  const controlled = page.locator(`[id="${await toggle.getAttribute("aria-controls")}"]`);
  await toggle.click();
  await expect(toggle).toHaveAttribute("aria-expanded", "true");
  await expect(controlled).toBeVisible();
  await expect(controlled.locator(".ui-line")).toHaveCount(2);
  for (const [label, detail] of [
    ["Énergie", "Four ventilé, Plaque à induction et Batteur mélangeur, hors du coût"],
    ["Part de l'atelier", written("1 h 12 à 9,00 € de l'heure, hors du coût")],
  ] as const) {
    const line = controlled.locator(".ui-line").filter({ hasText: label });
    await expect(line).toHaveAttribute("data-struck", "");
    await expect(line).toContainText(detail);
  }
  await expect(costLines(page).filter({ hasText: "Par pièce" })).toHaveText(
    written("Par pièce2,80 €"),
  );
  await keepScreen(page);

  await toggle.focus();
  await page.keyboard.press("Enter");
  await expect(toggle).toHaveAttribute("aria-expanded", "false");
  await expect(controlled).toBeHidden();
  await page.keyboard.press("Space");
  await expect(toggle).toHaveAttribute("aria-expanded", "true");
  await expect(controlled.locator(".ui-line")).toHaveCount(2);
});

test("CPT-14.3 AC3: the entremets says what it costs at least and each cause, Donner un prix opening the article in Articles and Relier opening Appareils on the name of the step", async ({
  page,
}) => {
  await openTheFullTart(page, "unknown-appliance", {
    ...THE_FULL_TART,
    fullCost: fullCostOfTheEntremets(TART_ID),
    stepCosts: STEP_COSTS_OF_THE_ENTREMETS,
  });

  await expect(costCard(page).locator(".ui-section-header")).toContainText(
    "Coût de revientincomplet",
  );
  await expect(costFigure(page)).toHaveCount(0);
  const callout = costCard(page).locator(".ui-callout");
  await expect(callout).toContainText(written("Au moins 16,65 € par pièce"));
  await expect(callout).toContainText("Deux choses manquent pour un coût complet.");
  await expect(causesOf(page)).toHaveText([
    "Purée de framboiseaucune offre, donc aucun prixDonner un prix",
    "« Four à sole », étape 3appareil inconnuRelier",
  ]);
  await expect(countedLines(page)).toHaveText([
    written("Matière connuesans purée de framboise9,40 €"),
    written("Main d'oeuvre30 min de travail à 20,00 € de l'heure5,00 €"),
    written("Énergiesans l'étape 3, dont l'appareil est inconnu0,00 €"),
    written("Part de l'atelier30 min à 9,00 € de l'heure2,25 €"),
    written("Au moins, par pièce16,65 €"),
  ]);
  await keepScreen(page);

  answerTheArticle(page, {
    article: anArticle().withId(RASPBERRY_PUREE.id).named(RASPBERRY_PUREE.name).build(),
  });
  await costCard(page).getByRole("button", { name: "Donner un prix à Purée de framboise" }).click();
  await expect(page).toHaveURL(new RegExp(`/achats/articles/${RASPBERRY_PUREE.id}$`, "u"));
  await expect(page.getByRole("textbox", { name: "Nom de l'article" })).toHaveValue(
    RASPBERRY_PUREE.name,
  );
});

test("CPT-14.3 AC3: Relier opens Appareils on the name the step holds, its line in view and focused", async ({
  page,
}) => {
  await openTheFullTart(page, "relier", {
    ...THE_FULL_TART,
    fullCost: fullCostOfTheEntremets(TART_ID),
    stepCosts: STEP_COSTS_OF_THE_ENTREMETS,
  });
  answerTheAppliancesScreen(page);

  await costCard(page).getByRole("button", { name: "Relier Four à sole à un appareil" }).click();

  await expect(page).toHaveURL(/\/rentabilite\/appareils$/u);
  await expect(page.getByRole("group", { name: "« Four à sole »" })).toBeFocused();
});

test("CPT-14.3 AC4: at a venue without a price of the kWh the panel says what the cost is at least, Prix du kWh with Le saisir, which opens Appareils, and the four parts already counted", async ({
  page,
}) => {
  await openTheFullTart(page, "setting-missing", {
    ...THE_TART_PRICED,
    fullCost: fullCostOfTheTartWithoutAKwhPrice(TART_ID),
  });

  await expect(costCard(page).locator(".ui-callout")).toContainText(
    written("Au moins 3,70 € par pièce"),
  );
  await expect(costCard(page).locator(".ui-callout")).toContainText(
    "Le prix du kWh manque : l'énergie de chaque recette n'est pas comptée.",
  );
  await expect(causesOf(page)).toHaveText([
    "Prix du kWhréglage de l'établissement, non saisiLe saisir",
  ]);
  await expect(countedLines(page)).toHaveText([
    written("Matière9,60 € la fournée, au prix des offres retenues0,80 €"),
    written("Main d'oeuvre1 h 12 de travail à 20,00 € de l'heure2,00 €"),
    written("Énergiele prix du kWh manque0,00 €"),
    written("Part de l'atelier1 h 12 à 9,00 € de l'heure0,90 €"),
    written("Au moins, par pièce3,70 €"),
  ]);
  // The energy, which the setting misses, in the colour of a warning.
  await expect(countedLines(page).nth(2).locator(".ui-line-swatch")).toHaveAttribute(
    "data-swatch",
    "warn",
  );
  await keepScreen(page);

  answerTheAppliancesScreen(page);
  await costCard(page).getByRole("button", { name: "Le saisir : Prix du kWh" }).click();
  await expect(page).toHaveURL(/\/rentabilite\/appareils$/u);
});

test("CPT-14.3, G-rc5-2: an offer chosen on the recipe without a price is said in the panel, the line of its component saying manque", async ({
  page,
}) => {
  await openTheFullTart(page, "offer-without-price", {
    ...THE_FULL_TART,
    fullCost: fullCostOfTheTartWithAnOfferWithoutAPrice(TART_ID),
  });

  await expect(lineOf(page, "Citron vert").locator(".ui-row-value")).toHaveText("manque");
  await expect(costCard(page).locator(".ui-callout")).toContainText(
    "L'offre choisie n'a pas de prix : le coût ne prend jamais une autre offre à sa place.",
  );
  await expect(causesOf(page)).toHaveText(["Citron vertoffre sans prixDonner un prix"]);
  await expect(countedLines(page).first()).toHaveText(
    written("Matière connuesans citron vert, 2 offres choisies sur la recette0,77 €"),
  );
  await keepScreen(page);
});

test("CPT-07.6 AC4, CPT-25.17 AC2, CPT-14.3: an incomplete recipe has its line without a price in a warning, which says what it misses", async ({
  page,
}) => {
  await openTheFullTart(page, "incomplete");

  const lime = lineOf(page, "Citron vert");
  await expect(lime.locator(".ui-row-value")).toHaveText("manque");
  await expect(lime.locator(".ui-row-value")).toHaveAttribute("data-tone", "warn");
  await expect(lime.locator(".ui-row-text > small")).toHaveAttribute("data-tone", "warn");
  await expect(lineOf(page, "Beurre doux").locator(".ui-row-value")).not.toHaveAttribute(
    "data-tone",
  );
});
/** The lime, an article counted in pieces that weighs nothing yet, answered from now on. */
const LIME_ARTICLE = anArticle()
  .withId(LIME.id)
  .named(LIME.name)
  .dosedIn("piece")
  .typedIn("piece")
  .holding(["pieceWeight"])
  .build();
const answerTheLimeArticle = (page: Page) =>
  answerCommand(page, { command: "readArticle", arguments: [LIME.id], answer: LIME_ARTICLE });

/** The full tart, its lime without a conversion, its butter priced. */
function costWithoutTheLimeConversion() {
  const [curd, pastry, meringue, butter] = SHARES_OF_THE_PRICED_TART;
  return aRecipeCost()
    .of(FULL_TART)
    .withLine(CURD_LINE, "6,15 €", curd)
    .withLine(PASTRY_LINE, "1,66 €", pastry)
    .withLine(MERINGUE_LINE, "1,20 €", meringue)
    .withLine(BUTTER_LINE, "0,19 €", butter)
    .withMissingLine(LIME_LINE, "conversion")
    .sayingTheShares(SHARES_SAID_OF_THE_PRICED_TART)
    .incomplete()
    .build();
}

const missingWeightOf = (page: Page, name: string) =>
  page.getByRole("button", { name: `Sans conversion, donner le poids de ${name}` });

test("Recette rc.5 G: Sans conversion opens the conversions of the article on the line, none set, and the cost is read again once its weight is saved", async ({
  page,
}) => {
  answerTheLimeArticle(page);
  await openTheFullTart(page, "missing-weight", {
    ...THE_FULL_TART,
    cost: costWithoutTheLimeConversion(),
  });

  await missingWeightOf(page, "Citron vert").click();
  const weight = page.getByRole("textbox", { name: "Poids d'une pièce", exact: true });
  await expect(weight).toBeFocused();
  await expect(weight).toHaveValue("");
  await expect(page.getByRole("dialog")).toContainText("Conversions de Citron vert");
  await keepScreen(page);

  const sent = answerCommand(page, {
    command: "changeArticle",
    arguments: [LIME.id, { pieceWeight: { value: "120", unit: "gram" } }],
    answer: { ...LIME_ARTICLE, pieceWeight: { value: "120", unit: "gram" } },
  });
  const [curd, pastry, meringue, butter] = SHARES_OF_THE_PRICED_TART;
  answerTheCost(
    page,
    aRecipeCost()
      .of(FULL_TART)
      .perUnit("0,80 €", "par pièce")
      .totalling("9,60 €")
      .withLine(CURD_LINE, "6,15 €", curd)
      .withLine(PASTRY_LINE, "1,66 €", pastry)
      .withLine(MERINGUE_LINE, "1,20 €", meringue)
      .withLine(BUTTER_LINE, "0,19 €", butter)
      .withLine(LIME_LINE, "0,40 €", ["4 %", "97.93", "4.00"])
      .build(),
  );
  await weight.fill("120");
  await page.getByRole("button", { name: "Enregistrer" }).click();

  await expect.poll(() => sent.length).toBe(1);
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(lineOf(page, "Citron vert")).toContainText("0,40 €");
});

test("Recette rc.5 G: the weight of a litre is suggested in its field, that of water, to be checked", async ({
  page,
}) => {
  answerCommand(page, {
    command: "readArticle",
    arguments: [LIME.id],
    answer: { ...LIME_ARTICLE, conversions: ["pieceWeight", "litreWeight"] },
  });
  await openTheFullTart(page, "missing-weight-litre", {
    ...THE_FULL_TART,
    cost: costWithoutTheLimeConversion(),
  });

  await missingWeightOf(page, "Citron vert").click();

  await expect(
    page.getByRole("textbox", { name: "Poids d'un litre", exact: true }),
  ).toHaveAttribute("placeholder", "1000 pour l'eau, à vérifier");
  await expect(page.getByRole("textbox", { name: "Poids d'un litre", exact: true })).toHaveValue(
    "",
  );
});

test("CPT-23.8: a line says what it misses as the core answers it, a price or a conversion", async ({
  page,
}) => {
  const [curd, pastry, meringue] = SHARES_OF_THE_PRICED_TART;
  const cost = aRecipeCost()
    .of(FULL_TART)
    .withLine(CURD_LINE, "6,15 €", curd)
    .withLine(PASTRY_LINE, "1,66 €", pastry)
    .withLine(MERINGUE_LINE, "1,20 €", meringue)
    .withMissingLine(BUTTER_LINE, "price")
    .withMissingLine(LIME_LINE, "conversion")
    .sayingTheShares("Crème citron 67 %, Pâte sucrée 18 %, Meringue italienne 13 %")
    .incomplete()
    .build();
  answerTheLimeArticle(page);
  await openTheFullTart(page, "line-misses", { ...THE_FULL_TART, cost });

  await expect(lineOf(page, "Beurre doux")).toContainText("manque");
  await expect(lineOf(page, "Citron vert")).toContainText("Sans conversion");
  await expect(lineOf(page, "Citron vert")).not.toContainText("manque");
});

/** The full cost of the tart once the core counts a change, its material and its total as given. */
function fullCostFollowing(material: string, materialBatch: string, total: string) {
  const cost = fullCostOfTheTart(TART_ID);
  return {
    ...cost,
    amountShown: written(total),
    costShown: written(total),
    parts: cost.parts.map((part) =>
      part.part === "material"
        ? {
            ...part,
            detailShown: written(`${materialBatch} la fournée, au prix des offres retenues`),
            valueShown: written(material),
          }
        : part,
    ),
  };
}

test("CPT-07.6 AC1, CPT-14.3: the cost per unit follows the yield once the cost is read again", async ({
  page,
}) => {
  await openTheFullTart(page, "cost-follows-yield", THE_PRICED_TART);
  const yieldOf24 = { value: "24", unit: "piece" } as const;
  const changed = { ...PRICED_TART, yieldValue: "24", batchShown: "24 pièces" };
  answerTheChange(page, { yield: yieldOf24, yieldNoun: "pièces" }, changed);
  answerTheCost(
    page,
    aRecipeCost().of(PRICED_TART).perUnit("0,38 €", "par pièce").totalling("9,20 €").build(),
  );
  answerTheFullCost(page, TART_ID, { fullCost: fullCostFollowing("0,38 €", "9,20 €", "1,87 €") });

  await yieldChip(page).click();
  await field(page, "Rendement").fill("24");
  await page.getByRole("button", { name: "Enregistrer" }).click();

  await expect(costFigure(page)).toHaveText(written("1,87 € par pièce"));
});

test("CPT-07.6 AC2: when a quantity changes, its line follows the cost read again", async ({
  page,
}) => {
  await openTheFullTart(page, "cost-follows-quantity", THE_PRICED_TART);
  answerTheLineChange(page, CURD_LINE, grams("300"));
  answerTheCost(page, costOfThePricedTart(CURD_AT_3_05));

  await quantityField(page, "Crème citron").fill("300");
  await quantityField(page, "Crème citron").press("Enter");

  await expect(lineOf(page, "Crème citron")).toContainText("3,05 €");
});

test("CPT-14.3 AC5: when a quantity changes by the Stepper, the four parts and the total follow what the core answers", async ({
  page,
}) => {
  await openTheFullTart(page, "full-cost-follows-quantity", THE_TART_PRICED);
  await expect(costFigure(page)).toHaveText(written("3,74 € par pièce"));
  const sent = answerTheNudge(page, CURD_LINE, "up", nudgedTo(CURD_LINE, ["610", "gram", "g"]));
  answerTheCost(page, costOfThePricedTart(CURD_AT_3_05));
  answerTheFullCost(page, TART_ID, { fullCost: fullCostFollowing("0,81 €", "9,70 €", "3,75 €") });

  await page.getByRole("button", { name: "Augmenter la quantité de Crème citron" }).click();

  await expect.poll(() => sent.length).toBe(1);
  await expect(costFigure(page)).toHaveText(written("3,75 € par pièce"));
  await expect(costLines(page)).toHaveText([
    written("Matière9,70 € la fournée, au prix des offres retenues0,81 €"),
    ...PARTS_OF_THE_TART.slice(1),
    written("Par pièce3,75 €"),
  ]);
});

test("CPT-07.6 AC2: a cost read for an earlier change that arrives after the cost of a later one is dropped", async ({
  page,
}) => {
  await openTheFullTart(page, "stale-cost", THE_PRICED_TART);
  answerTheLineChange(page, CURD_LINE, grams("100"));
  answerTheLineChange(page, PASTRY_LINE, grams("200"));
  const earlier = answerCommandOnceReleased(page, {
    command: "readRecipeCost",
    arguments: [TART_ID],
    answer: costOfThePricedTart(CURD_AT_1),
  });
  await quantityField(page, "Crème citron").fill("100");
  await quantityField(page, "Crème citron").press("Enter");
  await expect.poll(() => earlier.received.length).toBe(1);

  // The cost read after the later change is answered by the answer given last.
  answerTheCost(page, costOfThePricedTart(CURD_AT_3_05));
  await quantityField(page, "Pâte sucrée").fill("200");
  await quantityField(page, "Pâte sucrée").press("Enter");
  await expect(lineOf(page, "Crème citron")).toContainText("3,05 €");
  earlier.release();
  await earlier.handedBack();

  await expect(lineOf(page, "Crème citron")).toContainText("3,05 €");
});

test("CPT-14.3 AC5: a full cost read for an earlier change that arrives after the full cost of a later one is dropped", async ({
  page,
}) => {
  await openTheFullTart(page, "stale-full-cost", THE_PRICED_TART);
  await expect(costFigure(page)).toHaveText(written("3,74 € par pièce"));
  answerTheLineChange(page, CURD_LINE, grams("100"));
  answerTheCost(page, costOfThePricedTart(CURD_AT_1));
  const earlier = answerCommandOnceReleased(page, {
    command: "readFullCost",
    arguments: [TART_ID, COUNTING_EVERY_PART],
    answer: fullCostFollowing("0,34 €", "4,05 €", "3,28 €"),
  });
  await quantityField(page, "Crème citron").fill("100");
  await quantityField(page, "Crème citron").press("Enter");
  await expect.poll(() => earlier.received.length).toBe(1);

  // The full cost read after the later change is answered by the answer given last.
  answerTheLineChange(page, PASTRY_LINE, grams("200"));
  answerTheCost(page, costOfThePricedTart(CURD_AT_3_05));
  answerTheFullCost(page, TART_ID, { fullCost: fullCostFollowing("0,51 €", "6,10 €", "3,45 €") });
  await quantityField(page, "Pâte sucrée").fill("200");
  await quantityField(page, "Pâte sucrée").press("Enter");
  await expect(costFigure(page)).toHaveText(written("3,45 € par pièce"));
  earlier.release();
  await earlier.handedBack();

  await expect(costFigure(page)).toHaveText(written("3,45 € par pièce"));
});
// Each nudge as the core answers it, the line written once the nudge is taken.
const STEPS: readonly (readonly [string, LineQuantity, "Diminuer" | "Augmenter", LineQuantity])[] =
  [
    ["minus takes 10 grams", ["600", "gram", "g"], "Diminuer", ["590", "gram", "g"]],
    [
      "plus adds a tenth of a kilogram",
      ["1,5", "kilogram", "kg"],
      "Augmenter",
      ["1,6", "kilogram", "kg"],
    ],
    [
      "minus takes a tenth of a kilogram",
      ["1,5", "kilogram", "kg"],
      "Diminuer",
      ["1,4", "kilogram", "kg"],
    ],
    ["plus adds one piece", ["1", "piece", "pièce"], "Augmenter", ["2", "piece", "pièces"]],
  ];

for (const [name, quantity, button, nudged] of STEPS) {
  test(`CPT-07.6 AC2: ${name}`, async ({ page }) => {
    const butter = aRecipe().withId(TART_ID).withIngredient(BUTTER, quantity).counting("1").build();
    await openTheFullTart(page, "step", { ...THE_FULL_TART, recipe: butter });
    const line = butter.components[0] ?? BUTTER_LINE;
    const nudge = button === "Augmenter" ? "up" : "down";
    const sent = answerTheNudge(page, line, nudge, nudgedTo(line, nudged));
    answerTheCost(page, THE_FULL_TART.cost);

    await page.getByRole("button", { name: `${button} la quantité de Beurre doux` }).click();

    await expect.poll(() => sent.length).toBe(1);
    await expect(quantityField(page, "Beurre doux")).toHaveValue(nudged[0]);
    await expect(lineOf(page, "Beurre doux")).toContainText(nudged[2]);
  });
}

test("Recette rc.5, entry 4: the switch before the menu of the recipe stands 8 points from it, the mode switch since the labour moved to Réglages (Recette M2 1)", async ({
  page,
}) => {
  await openTheTart(page, "menu-apart");

  const actions = page.locator(".ui-toolbar-actions > *");
  await expect(actions).toHaveCount(4);

  expect(await roomAcross(actions.nth(2), actions.nth(3))).toBe(8);
});

test("Recette rc.5, entry 7: the loss stands against its « % de perte », the room of the field on its left", async ({
  page,
}) => {
  await openTheFullTart(page, "loss-against");

  await expect(lossField(page, "Citron vert")).toHaveCSS("text-align", "right");
});

test("Recette rc.5, entry 6: an ingredient's badge is its article's own icon in its hue, as in Articles", async ({
  page,
}) => {
  const butter = aRecipe()
    .withId(TART_ID)
    .withIngredient({ ...BUTTER, icon: "beurre" }, ["20", "gram", "g"])
    .counting("1")
    .build();
  await openTheFullTart(page, "article-icon", { ...THE_FULL_TART, recipe: butter });

  const badge = lineOf(page, "Beurre doux").locator(".ui-badge");
  await expect(badge.locator("[data-icon]")).toHaveAttribute("data-icon", "beurre");
  await expect(badge).toHaveAttribute("data-colour", "gold");
});

test("Recette rc.5, entry 17: minus and plus with Option held ask the core for the finest nudge", async ({
  page,
}) => {
  const butter = aRecipe()
    .withId(TART_ID)
    .withIngredient(BUTTER, ["600", "gram", "g"])
    .counting("1")
    .build();
  await openTheFullTart(page, "fine-nudge", { ...THE_FULL_TART, recipe: butter });
  const line = butter.components[0] ?? BUTTER_LINE;
  const up = answerTheNudge(page, line, "fine_up", nudgedTo(line, ["601", "gram", "g"]));
  const down = answerTheNudge(page, line, "fine_down", nudgedTo(line, ["599", "gram", "g"]));
  answerTheCost(page, THE_FULL_TART.cost);

  await page
    .getByRole("button", { name: "Augmenter la quantité de Beurre doux" })
    .click({ modifiers: ["Alt"] });
  await expect.poll(() => up.length).toBe(1);
  await expect(quantityField(page, "Beurre doux")).toHaveValue("601");
  await page
    .getByRole("button", { name: "Diminuer la quantité de Beurre doux" })
    .click({ modifiers: ["Alt"] });
  await expect.poll(() => down.length).toBe(1);
});

test("Recette rc.5, entry 21: the yield is laid out as macOS lays out a form, each label on the left of its field, Annuler beside Enregistrer, which closes it with nothing sent", async ({
  page,
}) => {
  await openTheTart(page, "yield-beside");

  await yieldChip(page).click();
  const form = page.getByRole("dialog");
  for (const name of ["Rendement", "Nom d'une pièce"]) {
    const [label, control] = await Promise.all([
      boxOf(form.locator(".ui-label", { hasText: name })),
      boxOf(field(page, name)),
    ]);
    expect(label.x + label.width).toBeLessThan(control.x);
    expect(Math.abs(label.y - control.y)).toBeLessThan(8);
  }
  const [cancel, save] = await Promise.all([
    boxOf(form.getByRole("button", { name: "Annuler" })),
    boxOf(form.getByRole("button", { name: "Enregistrer" })),
  ]);
  expect(cancel.x).toBeLessThan(save.x);
  expect(Math.round(cancel.y)).toBe(Math.round(save.y));
  await keepScreen(page);

  await form.getByRole("button", { name: "Annuler" }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

test("Recette rc.5, entry 29: a popover is drawn on the material of the menu, without a border, its radius the menu's", async ({
  page,
}) => {
  await openTheTart(page, "popover-material");

  await yieldChip(page).click();
  const popover = page.getByRole("dialog");

  await expect(popover).toHaveCSS("border-top-width", "0px");
  await expect(popover).toHaveCSS("border-radius", "8px");
  await expect(popover).toHaveCSS("padding-top", "14px");
  // Without an arrow, what opened it says so: the text of the yield on the pressed ground.
  await expect(yieldChip(page).locator(".ui-text-trigger-label")).not.toHaveCSS(
    "background-color",
    "rgba(0, 0, 0, 0)",
  );
  await keepScreen(page);
  await page.keyboard.press("Escape");
  await expect(yieldChip(page).locator(".ui-text-trigger-label")).toHaveCSS(
    "background-color",
    "rgba(0, 0, 0, 0)",
  );

  // The badge of the recipe stays pressed while its grid is open.
  answerCommand(page, { command: "searchIcons", arguments: [""], answer: { icons: [] } });
  answerCommand(page, {
    command: "searchIcons",
    arguments: ["Tartelette citron meringuée"],
    answer: { icons: [] },
  });
  const badge = page.locator(".ui-toolbar").getByRole("button", { name: /^Icône :/u });
  await badge.click();
  await expect(badge).toHaveCSS("filter", "brightness(0.9)");
});

// The tart of the mockups of the variants (J of the acceptance of 0.1.0-rc.5): its three bases,
// then the dark chocolate, whose variants are 64 % for the article, 50 % without offer and 70 %,
// in shavings and in a ganache, and the flour of the base, whose variants are T55 and T45.
const DARK_CHOCOLATE_LINE_ARTICLE = {
  id: DARK_CHOCOLATE.id,
  name: DARK_CHOCOLATE.name,
  unit: "gram",
  icon: "chocolat",
} as const;
const FLOUR_OF_THE_BASE = {
  id: PLAIN_FLOUR.id,
  name: PLAIN_FLOUR.name,
  unit: "gram",
  icon: "farine",
} as const;
const OFFERS_OF_THE_DARK_CHOCOLATE = {
  offers: [SUPERMARKET_64, DELICATESSEN_70, WHOLESALER_64],
  variants: [SIXTY_FOUR, FIFTY, SEVENTY],
  canBeCompared: true,
  todayShown: "30 nov. 2026",
};
const OFFERS_OF_THE_FLOUR = {
  offers: [{ ...MILL, variantId: T55.id, isPreferredInVariant: true }],
  variants: [T55, T45],
  canBeCompared: false,
  todayShown: "30 nov. 2026",
};

/** The tart whose shavings of dark chocolate ask for any variant, as Variante-recette-choix. */
const TART_OF_THE_CHOICE = aRecipe()
  .withId(TART_ID)
  .inCategory(TARTS)
  .withRecipe(LEMON_CURD, ["600", "gram", "g"], { category: BASES })
  .withRecipe(PASTRY, ["360", "gram", "g"], { category: BASES })
  .withRecipe(MERINGUE, ["300", "gram", "g"], { category: BASES })
  .withIngredient(DARK_CHOCOLATE_LINE_ARTICLE, ["40", "gram", "g"], { note: "copeaux" })
  .withIngredient(LIME, ["1", "piece", "pièce"], { note: "zestes" })
  .counting("5")
  .build();

/** The tart of Variante-recette-lignes: shavings pinned on the 70 %, a ganache asking the 50 %. */
const TART_OF_THE_LINES = aRecipe()
  .withId(TART_ID)
  .inCategory(TARTS)
  .withRecipe(LEMON_CURD, ["600", "gram", "g"], { category: BASES })
  .withRecipe(PASTRY, ["360", "gram", "g"], { category: BASES })
  .withRecipe(MERINGUE, ["300", "gram", "g"], { category: BASES })
  .withIngredient(DARK_CHOCOLATE_LINE_ARTICLE, ["40", "gram", "g"], {
    note: "copeaux",
    offerId: DELICATESSEN_70.id,
  })
  .withIngredient(DARK_CHOCOLATE_LINE_ARTICLE, ["120", "gram", "g"], {
    note: "ganache",
    variant: { id: FIFTY.id, name: FIFTY.name },
  })
  .withIngredient(FLOUR_OF_THE_BASE, ["200", "gram", "g"], { note: "pour le fond" })
  .counting("6")
  .build();

/** The cost of a tart of the variants, each of its lines priced but those given. */
function costOfATartOfTheVariants(
  recipe: RecipeOnItsPage,
  costs: readonly string[],
  missed: readonly number[] = [],
) {
  const builder = aRecipeCost().of(recipe).perUnit("0,77 €", "par pièce");
  recipe.components.forEach((line, place) => {
    if (missed.includes(place)) {
      builder.withMissingLine(line);
    } else {
      builder.withLine(line, costs[place] ?? "0,00 €");
    }
  });
  return builder;
}

async function openATartOfTheVariants(
  page: Page,
  state: string,
  recipe: RecipeOnItsPage,
  cost = costOfATartOfTheVariants(recipe, [
    "6,15 €",
    "1,66 €",
    "1,20 €",
    "0,56 €",
    "0,40 €",
  ]).build(),
  fullCost?: ShownFullCost,
): Promise<void> {
  answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [DARK_CHOCOLATE.id],
    answer: OFFERS_OF_THE_DARK_CHOCOLATE,
  });
  answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [PLAIN_FLOUR.id],
    answer: OFFERS_OF_THE_FLOUR,
  });
  await openTheFullTart(page, state, {
    recipe,
    cost,
    categories: [TARTS, BASES],
    ...(fullCost === undefined ? {} : { fullCost }),
  });
}

/** The line of an ingredient of the tart at a place, from 0. */
function lineAt(recipe: RecipeOnItsPage, place: number) {
  const line = recipe.components[place];
  if (line?.kind !== "ingredient") {
    throw new Error(`The tart has no ingredient at ${place}.`);
  }
  return line;
}

// The notes of the lines are in their fields, which a text filter does not read: the lines of the
// dark chocolate are found by their place.
const SHAVINGS = 3;
const GANACHE = 4;
const FLOUR_LINE = 5;
const askedOn = (page: Page, place: number) =>
  lines(page)
    .nth(place)
    .getByRole("button", { name: /^Variante de /u });
const popUp = (page: Page, name: string) =>
  page.getByRole("dialog").getByRole("button", { name: new RegExp(`^${name}\\s:`, "u") });

test("Recette rc.5 J: a line of an article with variants says toute variante, and its popover chooses a variant, sent with no offer", async ({
  page,
}) => {
  await openATartOfTheVariants(page, "variant-choice", TART_OF_THE_CHOICE);
  const shavings = lineAt(TART_OF_THE_CHOICE, SHAVINGS);
  const chosen = answerTheLineChange(
    page,
    shavings,
    { offerId: null, variantId: SEVENTY.id },
    {
      ...shavings,
      variant: { id: SEVENTY.id, name: SEVENTY.name },
    },
  );
  answerTheCost(page, costOfATartOfTheVariants(TART_OF_THE_CHOICE, []).build());

  await expect(askedOn(page, SHAVINGS)).toHaveText("toute variante");
  await askedOn(page, SHAVINGS).click();
  const popover = page.getByRole("dialog", { name: "Chocolat noir de cette ligne" });
  await expect(popover).toBeVisible();
  await popUp(page, "Variante").click();
  await expect(page.getByRole("menu").getByRole("menuitemradio")).toHaveText([
    /Toute variante.*l'offre retenue de l'article.*13,95 € \/ kg/u,
    /64 %.*13,95 € \/ kg/u,
    /50 %.*aucune offre/u,
    /70 %.*19,40 € \/ kg/u,
  ]);
  await page.getByRole("menuitemradio", { name: /^70 %/u }).click();
  await expect(popUp(page, "Variante")).toHaveText("70 %");
  await expect(popover).toContainText("19,40 € / kg");
  await popUp(page, "Variante").click();
  await expect(page.getByRole("menuitemradio", { checked: true })).toHaveText(/70 %/u);
  await keepScreen(page);
  await page.keyboard.press("Escape");
  await popover.getByRole("button", { name: "Appliquer" }).click();

  await expect.poll(() => chosen.length).toBe(1);
  await expect(popover).toBeHidden();
  await expect(askedOn(page, SHAVINGS)).toHaveText("70 %");
});

test("Recette rc.5 J: an offer of a variant chosen in the popover pins the line on it, sent with no variant", async ({
  page,
}) => {
  await openATartOfTheVariants(page, "variant-choice-offer", TART_OF_THE_CHOICE);
  const shavings = lineAt(TART_OF_THE_CHOICE, SHAVINGS);
  const chosen = answerTheLineChange(
    page,
    shavings,
    { offerId: WHOLESALER_64.id, variantId: null },
    { ...shavings, offerId: WHOLESALER_64.id },
  );

  await askedOn(page, SHAVINGS).click();
  await popUp(page, "Variante").click();
  await page.getByRole("menuitemradio", { name: /^64 %/u }).click();
  await popUp(page, "Offre").click();
  await expect(page.getByRole("menu").getByRole("menuitemradio")).toHaveText([
    /La retenue de la variante.*13,95 € \/ kg/u,
    /Supermarché exemple, sachet de 1 kg.*13,95 € \/ kg/u,
    /Grossiste exemple, carton de 5 kg.*14,80 € \/ kg/u,
  ]);
  await page.getByRole("menuitemradio", { name: /^Grossiste exemple/u }).click();
  await page.getByRole("button", { name: "Appliquer" }).click();

  await expect.poll(() => chosen.length).toBe(1);
  await expect(askedOn(page, SHAVINGS)).toHaveText("64 %");
});

test("Recette rc.5 J: a line pinned on an offer of a variant says the variant after a lock and the supplier first among its tags; a line asking a variant without offer says so as a warning, its cost missing; another article with variants says toute variante", async ({
  page,
}) => {
  const cost = costOfATartOfTheVariants(
    TART_OF_THE_LINES,
    ["6,15 €", "1,66 €", "1,20 €", "0,78 €", "", "0,18 €"],
    [4],
  )
    .missing(DARK_CHOCOLATE_LINE_ARTICLE, "50 %, aucune offre")
    .incomplete()
    .build();
  await openATartOfTheVariants(page, "variant-lines", TART_OF_THE_LINES, cost);
  const shavings = lines(page).nth(SHAVINGS);
  const ganache = lines(page).nth(GANACHE);

  await expect(askedOn(page, SHAVINGS)).toHaveText("70 %");
  await expect(shavings.locator(".offer-tag")).toHaveText([
    "Épicerie fine exemple",
    "Guanaja 70 %",
    "pistoles",
  ]);
  await expect(askedOn(page, GANACHE)).toHaveText("50 %, aucune offre");
  await expect(ganache.locator(".component-line-offer")).toHaveAttribute("data-tone", "warn");
  await expect(askedOn(page, FLOUR_LINE)).toHaveAccessibleName(
    /^Variante de Farine\s:\stoute variante$/u,
  );
  await keepScreen(page);
});

test("Recette rc.5 J: toute variante chosen on a line that asked a variant is sent as neither offer nor variant", async ({
  page,
}) => {
  const cost = costOfATartOfTheVariants(TART_OF_THE_LINES, [], [4]).incomplete().build();
  await openATartOfTheVariants(page, "variant-any", TART_OF_THE_LINES, cost);
  const ganacheLine = lineAt(TART_OF_THE_LINES, GANACHE);
  const chosen = answerTheLineChange(
    page,
    ganacheLine,
    { offerId: null, variantId: null },
    {
      ...ganacheLine,
      variant: null,
    },
  );

  await askedOn(page, GANACHE).click();
  await expect(popUp(page, "Variante")).toHaveText("50 %");
  await popUp(page, "Variante").click();
  await page.getByRole("menuitemradio", { name: /^Toute variante/u }).click();
  await page.getByRole("button", { name: "Appliquer" }).click();

  await expect.poll(() => chosen.length).toBe(1);
  await expect(askedOn(page, GANACHE)).toHaveText("toute variante");
});

test("Recette rc.6: a long recipe, scrolled to its end, never stretches the document under the window, so the window never scrolls as a whole past the page", async ({
  page,
}) => {
  const components = Array.from({ length: 5 }, (_, round) =>
    FULL_TART.components.map((line) => ({ ...line, id: `${line.id.slice(0, -1)}${round}` })),
  ).flat();
  await openTheFullTart(page, "long-recipe", {
    ...THE_FULL_TART,
    recipe: { ...FULL_TART, components, componentsShown: "25" },
  });
  // The content scrolls on its own beside the inspector (CPT-32).
  const content = page.locator(".ui-content");
  await expect(lines(page)).toHaveCount(25);
  await content.evaluate((column) => {
    column.scrollTop = column.scrollHeight;
  });
  await content.hover();
  await page.mouse.wheel(0, 3000);

  const document_ = await page.evaluate(() => {
    const root = document.scrollingElement ?? document.documentElement;
    return { height: root.scrollHeight, scrolled: root.scrollTop };
  });
  expect(document_).toEqual({ height: page.viewportSize()?.height, scrolled: 0 });
  expect(await content.evaluate((column) => column.scrollTop)).toBeGreaterThan(0);
  expect(await scrollingBeyondTheColumns(page)).toEqual([]);
});

test("CPT-14.3, G-rc5-8: a variant asked on the recipe without an offer is said in the panel, the line of its component saying manque", async ({
  page,
}) => {
  const cost = costOfATartOfTheVariants(
    TART_OF_THE_LINES,
    ["6,15 €", "1,66 €", "1,20 €", "0,78 €", "", "0,18 €"],
    [4],
  )
    .missing(DARK_CHOCOLATE_LINE_ARTICLE, "50 %, aucune offre")
    .incomplete()
    .build();
  await openATartOfTheVariants(
    page,
    "variant-without-offer",
    TART_OF_THE_LINES,
    cost,
    fullCostOfTheTartWithAVariantWithoutAnOffer(TART_ID),
  );

  await expect(lines(page).nth(GANACHE).locator(".ui-row-value")).toHaveText("manque");
  await expect(costCard(page).locator(".ui-callout")).toContainText(
    "La variante demandée n'a aucune offre : le coût ne prend jamais une autre variante à sa place.",
  );
  await expect(causesOf(page)).toHaveText([
    written("Chocolat noir 50 %aucune offreDonner un prix"),
  ]);
  await expect(countedLines(page).first()).toHaveText(
    written("Matière connuesans chocolat noir, 1 variante demandée sur la recette0,77 €"),
  );
  await keepScreen(page);
});

// Less than the half pixel a box is drawn at: a line a whole pixel high or low is seen.
const HALF_A_PIXEL = 0.5;

/** The middle, from top to bottom, of what an input draws its line in: its box less its borders. */
const middleOfItsLine = (input: Locator) =>
  input.evaluate((drawn) => {
    const box = drawn.getBoundingClientRect();
    const style = getComputedStyle(drawn);
    const top = box.top + Number.parseFloat(style.borderTopWidth);
    const bottom = box.bottom - Number.parseFloat(style.borderBottomWidth);
    return (top + bottom) / 2;
  });

test("Recette, the stepper: the quantity of each line is in the middle of its pill, as much room above it as under it", async ({
  page,
}) => {
  await openTheFullTart(page, "quantity-in-the-middle");

  for (const name of ["Crème citron", "Beurre doux", "Citron vert"]) {
    const pill = await boxOf(lineOf(page, name).locator(".ui-stepper"));
    const middle = await middleOfItsLine(quantityField(page, name));
    expect(Math.abs(middle - (pill.y + pill.height / 2))).toBeLessThan(HALF_A_PIXEL);
  }
  await keepScreen(page);
});

/** Whether the input cuts the text it holds: wider than the room it draws it in. */
const cutsItsText = (input: Locator) =>
  input.evaluate((drawn) => drawn.scrollWidth > drawn.clientWidth);

test("Recette, the toolbar: a name that fits in the toolbar is shown whole, its field as wide as its text", async ({
  page,
}) => {
  await openTheTart(page, "name-whole");

  expect(await cutsItsText(nameField(page))).toBe(false);
});

// An example, longer than the toolbar has room for.
const A_LONG_NAME =
  "Tartelette citron meringuée aux zestes de citron vert, sablé breton et crème de yuzu";

test("Recette, the toolbar: a name longer than the toolbar ends with an ellipsis, clear of the chip of its category", async ({
  page,
}) => {
  await openTheTart(page, "name-too-long", {
    ...THE_TART,
    recipe: { ...TART, name: A_LONG_NAME },
  });

  const name = nameField(page);
  await expect(name).toHaveValue(A_LONG_NAME);
  expect(await cutsItsText(name)).toBe(true);
  await expect(name).toHaveCSS("text-overflow", "ellipsis");
  const chip = page.getByRole("button", { name: "Catégorie\u202f: Tartes et flans" });
  expect(await roomAcross(page.getByRole("heading", { level: 1 }), chip)).toBeGreaterThan(0);
  await keepScreen(page);
});

// The categories of the sidebar of the mockup of the cup, the drinks before the bases, and how many
// recipes each counts.
const CATEGORIES_OF_THE_CUP = [...CATEGORIES.slice(0, -1), DRINKS, ...CATEGORIES.slice(-1)];
const COUNTS_OF_THE_CUP = ["4", "4", "3", "2", "4", "4"];

/**
 * Answers what the page of the cup reads, as the core holds it, from now on: the recipe, its
 * costs, with labour and without it, its channels, and the sidebar of the mockup.
 */
function answerTheCup(page: Page, held: CupHeld): void {
  answerTheRecipePage(page, { ...held, categories: CATEGORIES_OF_THE_CUP });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: {
      venueName: "Pâtisserie exemple",
      recipes: {
        toLookAtShown: "2",
        categories: CATEGORIES_OF_THE_CUP.map((category, index) => ({
          category,
          countShown: COUNTS_OF_THE_CUP[index] ?? "0",
        })),
      },
      purchasing: { articlesShown: "0", suppliersShown: "0", invoicesShown: "0" },
      profitability: { channelsShown: "0", appliancesShown: "0" },
      activity: { requestsShown: "0" },
      forecast: null,
    },
  });
  for (const [labour, stepCosts] of [
    [COUNTING_EVERY_PART, held.stepCosts],
    [COUNTING_NO_LABOUR, held.stepCostsWithoutLabour],
  ] as const) {
    answerCommand(page, {
      command: "readStepCosts",
      arguments: [CUP_ID, labour],
      answer: stepCosts,
    });
    answerCommand(page, {
      command: "readChannelsOfRecipe",
      arguments: [CUP_ID, [], labour],
      answer: held.channels,
    });
  }
}

test("CPT-14.14 AC4: the tea's page shows the gobelet of Marché and the channel's flat amount on its card, as for any recipe, as the core writes them", async ({
  page,
}) => {
  answerTheCup(page, CUP_ON_DEMAND);
  await openScreen(page, {
    screen: Screen.CupEditing,
    state: "default",
    path: generatePath(Path.Recipe, { id: CUP_ID }),
  });

  const channels = page.getByRole("list", { name: "Canaux de la recette" }).getByRole("listitem");
  const market = channels.filter({ hasText: "Marché" });
  await expect(market.locator(".ui-line")).toHaveText(
    [
      "TVA10 %",
      "Prix hors taxes3,18 €",
      "Coût de la recette0,66 €",
      // The gobelet, under the label of the packaging of every card (CPT-14.7).
      "Emballage0,12 €",
      "Forfait du canal0,15 €",
      "Coût complet0,93 €",
    ].map(written),
  );
  await expect(market.locator(".ui-channel-rate-value")).toHaveText(written("70,8 %"));
  const teaRoom = channels.filter({ hasText: "Salon de thé" });
  await expect(teaRoom.locator(".ui-line").filter({ hasText: "Forfait du canal" })).toHaveText(
    "Forfait du canalaucun",
  );
  await expect(teaRoom.locator(".ui-channel-rate-value")).toHaveText(written("83,9 %"));
  await keepScreen(page);
});

test("CPT-14.13 AC5: a right click on the milk offers Sur demande, hors coût; chosen, its line says so with its cost, and the inspector's figure leaves it out", async ({
  page,
}) => {
  answerTheCup(page, CUP_COUNTED);
  const menus = answerCommand(page, {
    command: "openComponentMenu",
    arguments: [{ isOnDemand: false }],
    answer: null,
  });
  await openScreen(page, {
    screen: Screen.CupEditing,
    state: "on-demand",
    path: generatePath(Path.Recipe, { id: CUP_ID }),
  });
  const milk = lineOf(page, "Lait entier");
  await expect(costFigure(page)).toHaveText(written("0,68 € par pièce"));

  await milk.click({ button: "right" });
  await expect.poll(() => menus.length).toBe(1);
  const changes = answerCommand(page, {
    command: "changeComponent",
    arguments: [CUP_ID, MILK_LINE, { onDemand: true }],
    answer: MILK_ON_DEMAND,
  });
  answerTheCup(page, CUP_ON_DEMAND);
  await chooseInTheMenu(page, "component:on-demand");

  await expect.poll(() => changes.length).toBe(1);
  await expect(milk).toContainText("Ingrédient, sur demande, hors coût");
  await expect(milk).toContainText("0,02 €");
  await expect(costFigure(page)).toHaveText(written("0,66 € par pièce"));
  // The pointer off the line, which shows its empty fields while it is hovered.
  await page.mouse.move(0, 0);
  await keepScreen(page);
});

test("CPT-14.13 AC5: a right click on a line on demand offers its item checked, and chosen clears it", async ({
  page,
}) => {
  answerTheCup(page, CUP_ON_DEMAND);
  const menus = answerCommand(page, {
    command: "openComponentMenu",
    arguments: [{ isOnDemand: true }],
    answer: null,
  });
  await openScreen(page, {
    screen: Screen.CupEditing,
    state: "cleared",
    path: generatePath(Path.Recipe, { id: CUP_ID }),
  });
  const milk = lineOf(page, "Lait entier");
  await expect(milk).toContainText("sur demande, hors coût");

  await milk.click({ button: "right" });
  await expect.poll(() => menus.length).toBe(1);
  const counted = CUP_COUNTED.recipe.components.find(({ id }) => id === MILK_LINE);
  const changes = answerCommand(page, {
    command: "changeComponent",
    arguments: [CUP_ID, MILK_LINE, { onDemand: false }],
    answer: counted ?? MILK_ON_DEMAND,
  });
  answerTheCup(page, CUP_COUNTED);
  await chooseInTheMenu(page, "component:on-demand");

  await expect.poll(() => changes.length).toBe(1);
  await expect(milk).not.toContainText("sur demande");
});

/** The full tart, its cost holding the total weight of its ingredients as the core writes it. */
const tartWeighing = (ingredientsWeightShown: string | null): RecipePageHeld => ({
  ...THE_FULL_TART,
  cost: { ...THE_FULL_TART.cost, ingredientsWeightShown },
});

const componentsHeading = (page: Page) =>
  page.getByRole("heading", { level: 2, name: /^Composants/u });

test("Recette M2 4: the heading of the components says the total weight of their ingredients on its line, pushed to its end, in the small text of the count", async ({
  page,
}) => {
  await openTheFullTart(page, "ingredients-weight", tartWeighing("1,24 kg"));
  const heading = componentsHeading(page);
  const count = heading.locator("small").first();
  const weight = heading.locator(".recipe-page-heading-aside");

  await expect(heading).toHaveAccessibleName("Composants 5 Poids total 1,24 kg");
  await expect(weight).toHaveText("Poids total 1,24 kg");
  // The small text of the count: its size, its colour, its weight and its font.
  for (const property of ["font-size", "color", "font-weight", "font-family"]) {
    const styleOf = (drawn: Element, name: string) =>
      getComputedStyle(drawn).getPropertyValue(name);
    expect(await weight.evaluate(styleOf, property)).toBe(await count.evaluate(styleOf, property));
  }
  const [drawnHeading, drawnCount, drawnWeight] = await Promise.all([
    boxOf(heading),
    boxOf(count),
    boxOf(weight),
  ]);
  // On the line of the count, after it, its end against the end of the heading.
  expect(Math.round(drawnWeight.y)).toBe(Math.round(drawnCount.y));
  expect(drawnWeight.x).toBeGreaterThan(drawnCount.x + drawnCount.width);
  expect(Math.round(drawnWeight.x + drawnWeight.width)).toBe(
    Math.round(drawnHeading.x + drawnHeading.width),
  );
  await keepScreen(page);
});

test("Recette M2 4: a weight that leaves out components whose weight is not known says how many, as the core writes it", async ({
  page,
}) => {
  await openTheFullTart(
    page,
    "ingredients-weight-without",
    tartWeighing("850 g, sans 2 composants"),
  );

  await expect(componentsHeading(page).locator(".recipe-page-heading-aside")).toHaveText(
    "Poids total 850 g, sans 2 composants",
  );
});

test("Recette M2 4: without a weight known, the heading of the components says none", async ({
  page,
}) => {
  await openTheFullTart(page, "ingredients-weight-none", tartWeighing(null));

  await expect(componentsHeading(page)).toHaveAccessibleName("Composants 5");
  await expect(componentsHeading(page)).not.toContainText("Poids total");
});
