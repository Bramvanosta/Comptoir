import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import { Path } from "../routes/paths.ts";
import type { ComponentAddition, ComponentProposals } from "../api/bindings.ts";
import { aCategory } from "../testing/category-builder.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  callsHandedBackTo,
  commandsCalledBy,
  failCommand,
  failToReachCommand,
} from "../testing/command-answers.ts";
import { anIngredientProposal, aRecipeProposal } from "../testing/component-proposal-builder.ts";
import { aListedRecipe, aRatio } from "../testing/listed-recipe-builder.ts";
import { aRecipe } from "../testing/recipe-builder.ts";
import { fullCostOfTheTart, written } from "../testing/full-costs-of-the-mockup.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import {
  answerTheFullCost,
  answerTheRecipePage,
  type RecipePageHeld,
} from "../testing/recipe-page-answered.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional tart of the mockup (m1.html, view 3, the field under the components
// and its proposals): every command is answered by the test.
const MESSAGE = "An example of a message.";

const TARTS = aCategory().build();
const BASES = aCategory()
  .withId("00000000-0000-4000-8000-0000000005c5")
  .named("Bases")
  .coloured("lavender")
  .withIcon("layers")
  .build();
const TART_ID = "00000000-0000-4000-8000-0000000007a1";
const LEMON_CURD = aListedRecipe()
  .withId("00000000-0000-4000-8000-0000000007b1")
  .named("Crème citron")
  .yielding(aRatio("3", "2"), "kilogram")
  .inCategory(BASES)
  .build();
const LIME = {
  id: "00000000-0000-4000-8000-0000000006a3",
  name: "Citron vert",
  unit: "piece",
} as const;
const LEMON = {
  id: "00000000-0000-4000-8000-0000000006a7",
  name: "Citron jaune",
  unit: "gram",
} as const;
const TONKA = {
  id: "00000000-0000-4000-8000-0000000006a9",
  name: "Fève tonka",
  unit: "gram",
} as const;

const tartWith = () =>
  aRecipe()
    .withId(TART_ID)
    .inCategory(TARTS)
    .withRecipe(LEMON_CURD, ["600", "gram", "g"], { category: BASES })
    .withIngredient(LIME, ["1", "piece", "pièce"], { note: "zestes", canNudgeDown: false })
    .counting("2");
const TART = tartWith().build();
const THE_TART: RecipePageHeld = {
  recipe: TART,
  cost: aRecipeCost().of(TART).perUnit("0,77 €", "par pièce").build(),
  categories: [TARTS, BASES],
};

// What the core proposes for "cit" in the tart, as the mockup draws it.
const LEMON_PROPOSED = anIngredientProposal().withId(LEMON.id).named(LEMON.name).build();
const LIME_PROPOSED = anIngredientProposal()
  .withId(LIME.id)
  .named(LIME.name)
  .dosedIn("piece", ["piece", "gram", "kilogram", "millilitre", "litre"])
  .withoutPrice()
  .inTheRecipe()
  .build();
const CURD_PROPOSED = aRecipeProposal()
  .withId(LEMON_CURD.id)
  .named(LEMON_CURD.name)
  .yielding(aRatio("3", "2"), "kilogram", ["kilogram", "gram"])
  .inCategory(BASES)
  .costing(aRatio("41", "4"), "kilogram", "10,25\u00a0€ / kg")
  .inTheRecipe()
  .build();
// Each answer with its counts, as the core writes them for the chips and the status.
const PROPOSED_FOR_CIT: ComponentProposals = {
  proposals: [LEMON_PROPOSED, LIME_PROPOSED, CURD_PROPOSED],
  everyShown: "3",
  recipesShown: "1",
  ingredientsShown: "2",
  proposalsShown: "3 propositions",
};
const ONE_INGREDIENT = {
  everyShown: "1",
  recipesShown: "0",
  ingredientsShown: "1",
  proposalsShown: "1 proposition",
} as const;
const THE_LEMON_ALONE: ComponentProposals = { proposals: [LEMON_PROPOSED], ...ONE_INGREDIENT };
const THE_LIME_ALONE: ComponentProposals = { proposals: [LIME_PROPOSED], ...ONE_INGREDIENT };
const NONE: ComponentProposals = {
  proposals: [],
  everyShown: "0",
  recipesShown: "0",
  ingredientsShown: "0",
  proposalsShown: "0 proposition",
};

/** The last line of a recipe, which an addition answers. */
function lastLineOf(recipe: typeof TART): (typeof TART)["components"][number] {
  const line = recipe.components.at(-1);
  if (line === undefined) {
    throw new Error("The recipe of the test has a line.");
  }
  return line;
}

/** Answers the proposals of the search in the tart, from now on; returns the arguments of each call. */
const answerTheProposals = (page: Page, search: string, answer: ComponentProposals) =>
  answerCommand(page, {
    command: "listComponentProposals",
    arguments: [TART_ID, search],
    answer,
  });

/** Holds the proposals of the search in the tart until the test releases them. */
const holdTheProposals = (page: Page, search: string, answer: ComponentProposals) =>
  answerCommandOnceReleased(page, {
    command: "listComponentProposals",
    arguments: [TART_ID, search],
    answer,
  });

/**
 * Answers the addition to the tart of the last line of the tart given, and the tart read again as
 * that tart, from now on; returns the arguments of each addition.
 */
const answerTheAddition = (page: Page, addition: ComponentAddition, after: typeof TART) => {
  answerCommand(page, { command: "readRecipe", arguments: [TART_ID], answer: after });
  return answerCommand(page, {
    command: "addComponent",
    arguments: [TART_ID, addition],
    answer: lastLineOf(after),
  });
};

/** What the adder sends for a quantity of an article, as it was typed, in a unit. */
const ofTheArticle = (
  articleId: string,
  value: string,
  unit: ComponentAddition["quantity"]["unit"],
): ComponentAddition => ({ articleId, quantity: { value, unit } });

/** Answers that a component takes the quantity typed for a name to create, from now on. */
const answerTheQuantityChecked = (page: Page, value: string, unit: "gram" | "piece") =>
  answerCommand(page, {
    command: "checkComponentQuantity",
    arguments: [{ value, unit }],
    answer: null,
  });

/** Answers the creation of the tonka bean, dosed in this unit, from now on. */
const answerTheTonkaCreated = (page: Page, unit: "gram" | "piece") =>
  answerCommand(page, {
    command: "createArticle",
    arguments: [{ name: TONKA.name, type: "ingredient", unit }],
    answer: {
      ...TONKA,
      unit,
      type: "ingredient",
      icon: "bean",
      pieceWeight: null,
      litreWeight: null,
    },
  });

/** Answers the cost of the tart read again, from now on: the page reads it from the core. */
const answerTheCost = (page: Page, cost: RecipePageHeld["cost"]) =>
  answerCommand(page, { command: "readRecipeCost", arguments: [TART_ID], answer: cost });

/** Opens the tart, then its adder, from the row at rest. */
async function openTheTart(page: Page, state: string): Promise<void> {
  answerTheRecipePage(page, THE_TART);
  await openScreen(page, {
    screen: Screen.RecipeEditing,
    state,
    path: generatePath(Path.Recipe, { id: TART_ID }),
  });
  await addRow(page).click();
  await expect(field(page)).toBeFocused();
}

const field = (page: Page) =>
  page.getByRole("combobox", { name: "Ajouter un article ou une recette" });
const options = (page: Page) =>
  page.getByRole("listbox", { name: "Propositions" }).getByRole("option");
/** The lines of the components, without the row that adds one, last. */
const lines = (page: Page) =>
  page
    .getByRole("region", { name: /^Composants/u })
    .locator("li.ui-row:not([data-add], [data-sunken])");
const addRow = (page: Page) =>
  page.getByRole("button", { name: /^Ajouter un article ou une recette/u });
const costCard = (page: Page) => page.getByRole("region", { name: "Coût de revient complet" });
const quantityOf = (page: Page, name: string) =>
  page.getByRole("textbox", { name: `Quantité de ${name} à ajouter` });

/** Types a name that matches nothing, chooses to create it and types its quantity, then Enter. */
async function createAndAdd(page: Page, name: string, quantity: string): Promise<void> {
  await field(page).pressSequentially(name);
  await expect(options(page)).toHaveCount(1);
  await field(page).press("Enter");
  await quantityOf(page, name).fill(quantity);
  await quantityOf(page, name).press("Enter");
}

test("CPT-07.11 AC3: a name typed, Enter, a quantity and Enter add the line last, empty the field and keep the focus on it, and the cost read again changes", async ({
  page,
}) => {
  await openTheTart(page, "proposals");
  const asked = answerTheProposals(page, "cit", PROPOSED_FOR_CIT);

  await field(page).pressSequentially("cit");

  await expect(options(page)).toHaveText([
    "Citron jaune Ingrédient 3,20 € / kg",
    "Citron vert Ingrédient, déjà dans la recette sans prix",
    "Crème citron Recette, déjà dans la recette 10,25 € / kg",
    "Créer l'article « cit » Un nouvel ingrédient, en grammes",
  ]);
  // The typing rests before the proposals are asked: one call for the three letters, and none
  // for "ci", which no answer was given to.
  expect(asked).toEqual([[TART_ID, "cit"]]);
  await expect(field(page)).toHaveAttribute("aria-expanded", "true");
  await expect(options(page).first()).toHaveAttribute("data-highlighted");
  await keepScreen(page);

  const withTheLemon = tartWith().withIngredient(LEMON, ["50", "gram", "g"]).counting("3").build();
  const sent = answerTheAddition(page, ofTheArticle(LEMON.id, "50", "gram"), withTheLemon);
  const costs = answerTheCost(
    page,
    aRecipeCost().of(withTheLemon).perUnit("0,79 €", "par pièce").build(),
  );
  const fullCost = fullCostOfTheTart(TART_ID);
  answerTheFullCost(page, TART_ID, {
    fullCost: { ...fullCost, amountShown: written("3,79 €"), costShown: written("3,79 €") },
  });
  await field(page).press("Enter");
  const quantity = page.getByRole("textbox", { name: "Quantité de Citron jaune à ajouter" });
  await expect(quantity).toBeFocused();
  await expect(page.getByRole("combobox", { name: "Unité de Citron jaune" })).toHaveText("Gramme");
  await quantity.fill("50");
  await quantity.press("Enter");

  await expect(lines(page)).toHaveCount(3);
  await expect(lines(page).last()).toContainText("Citron jaune");
  await expect(field(page)).toHaveValue("");
  await expect(field(page)).toBeFocused();
  await expect(costCard(page).locator(".ui-figure")).toHaveText(written("3,79 € par pièce"));
  // The count is the core's, read again with the recipe after the addition.
  await expect(page.getByRole("heading", { name: "Composants 3" })).toBeVisible();
  expect(sent).toHaveLength(1);
  expect(costs).toHaveLength(1);
});

test("CPT-23.8: when the recipe cannot be read again after an addition, the line added stays and the section says the recipe could not be read again", async ({
  page,
}) => {
  await openTheTart(page, "added-not-read-again");
  answerTheProposals(page, "cit", PROPOSED_FOR_CIT);
  const withTheLemon = tartWith().withIngredient(LEMON, ["50", "gram", "g"]).counting("3").build();
  const sent = answerTheAddition(page, ofTheArticle(LEMON.id, "50", "gram"), withTheLemon);
  failToReachCommand(page, { command: "readRecipe", arguments: [TART_ID] });
  answerTheCost(page, THE_TART.cost);

  await field(page).pressSequentially("cit");
  await expect(options(page)).toHaveCount(4);
  await field(page).press("Enter");
  await quantityOf(page, LEMON.name).fill("50");
  await quantityOf(page, LEMON.name).press("Enter");

  await expect(lines(page)).toHaveCount(3);
  await expect(lines(page).last()).toContainText("Citron jaune");
  // The count stays the one the core last wrote: the screen counts nothing.
  await expect(page.getByRole("heading", { name: "Composants 2" })).toBeVisible();
  await expect(page.getByRole("region", { name: /^Composants/u }).getByRole("status")).toHaveText(
    "La recette n'a pas pu être relue. Recharge la page pour la voir à jour.",
  );
  expect(sent).toHaveLength(1);
});

test("CPT-07.11 AC3: the arrows choose another proposal, a recipe dosed in the unit of its yield, which may be changed to another of its dimension", async ({
  page,
}) => {
  await openTheTart(page, "recipe-chosen");
  answerTheProposals(page, "cit", PROPOSED_FOR_CIT);

  await field(page).pressSequentially("cit");
  await expect(options(page)).toHaveCount(4);
  await field(page).press("ArrowDown");
  await field(page).press("ArrowDown");
  await expect(options(page).nth(2)).toHaveAttribute("data-highlighted");
  await expect(field(page)).toHaveAttribute(
    "aria-activedescendant",
    (await options(page).nth(2).getAttribute("id")) ?? "",
  );
  await field(page).press("Enter");

  const unit = page.getByRole("combobox", { name: "Unité de Crème citron" });
  await expect(unit).toHaveText("Kilogramme");
  await unit.click();
  await expect(page.getByRole("option")).toHaveText(["Kilogramme", "Gramme"]);
  await page.getByRole("option", { name: "Gramme", exact: true }).click();
  const withTheCurd = tartWith()
    .withRecipe(LEMON_CURD, ["300", "gram", "g"], { category: BASES })
    .counting("3")
    .build();
  const sent = answerTheAddition(
    page,
    {
      recipeId: LEMON_CURD.id,
      quantity: { value: "300", unit: "gram" },
    },
    withTheCurd,
  );
  answerTheCost(page, THE_TART.cost);
  const quantity = page.getByRole("textbox", { name: "Quantité de Crème citron à ajouter" });
  await quantity.fill("300");
  await quantity.press("Enter");

  await expect(lines(page)).toHaveCount(3);
  expect(sent).toHaveLength(1);
});

test("CPT-07.11 AC3, CPT-23.9 AC4: a quantity left empty, which the core refuses as empty, is said beside its field and nothing is added; Escape goes back to the name typed", async ({
  page,
}) => {
  await openTheTart(page, "quantity-missing");
  answerTheProposals(page, "cit", PROPOSED_FOR_CIT);
  const refused = failCommand(page, {
    command: "addComponent",
    arguments: [TART_ID, ofTheArticle(LEMON.id, "", "gram")],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "quantity.value", reason: "empty" },
    },
  });

  await field(page).pressSequentially("cit");
  await expect(options(page)).toHaveCount(4);
  await field(page).press("Enter");
  const quantity = page.getByRole("textbox", { name: "Quantité de Citron jaune à ajouter" });
  await quantity.press("Enter");

  await expect(quantity).toHaveAccessibleDescription("Écris la quantité, comme 20 ou 1,5.");
  await expect(lines(page)).toHaveCount(2);
  expect(refused).toHaveLength(1);
  await keepScreen(page);

  await quantity.press("Escape");
  await expect(field(page)).toBeFocused();
  await expect(field(page)).toHaveValue("cit");
});

test("CPT-07.11 AC3: an answer asked for an earlier text that arrives after a later one is dropped", async ({
  page,
}) => {
  await openTheTart(page, "stale-proposals");
  const earlier = holdTheProposals(page, "ci", THE_LIME_ALONE);

  await field(page).pressSequentially("ci");
  await expect.poll(() => earlier.received.length).toBe(1);
  const later = answerTheProposals(page, "cit", THE_LEMON_ALONE);
  await field(page).pressSequentially("t");
  await expect(options(page).first()).toContainText("Citron jaune");
  earlier.release();

  await earlier.handedBack();
  // What follows in the page once it reads the earlier answer has run by the next frame.
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));
  expect(later).toHaveLength(1);
  await expect(options(page)).toHaveText([
    "Citron jaune Ingrédient 3,20 € / kg",
    "Créer l'article « cit » Un nouvel ingrédient, en grammes",
  ]);
});

test("CPT-07.11 AC4: a name that matches nothing is created as an ingredient dosed in grams, then added with its quantity", async ({
  page,
}) => {
  await openTheTart(page, "ingredient-created");
  answerTheProposals(page, "Fève tonka", NONE);
  answerTheQuantityChecked(page, "2", "gram");
  const created = answerTheTonkaCreated(page, "gram");
  const withTheTonka = tartWith().withIngredient(TONKA, ["2", "gram", "g"]).counting("3").build();
  const sent = answerTheAddition(page, ofTheArticle(TONKA.id, "2", "gram"), withTheTonka);
  answerTheCost(page, THE_TART.cost);

  await field(page).pressSequentially("Fève tonka");
  await expect(options(page)).toHaveText([
    "Créer l'article « Fève tonka » Un nouvel ingrédient, en grammes⏎",
  ]);
  await field(page).press("Enter");
  await expect(page.getByRole("combobox", { name: "Unité de Fève tonka" })).toHaveText("Gramme");
  const quantity = page.getByRole("textbox", { name: "Quantité de Fève tonka à ajouter" });
  await quantity.fill("2");
  await quantity.press("Enter");

  await expect(lines(page).last()).toContainText("Fève tonka");
  expect(created).toHaveLength(1);
  expect(sent).toHaveLength(1);
  // The calls one after the other: the quantity judged, the article, then its line.
  const writes = commandsCalledBy(page).filter((called) =>
    ["check_component_quantity", "create_article", "add_component"].includes(called),
  );
  expect(writes).toEqual(["check_component_quantity", "create_article", "add_component"]);
});

test("CPT-07.11 AC4: the ingredient created is dosed in the unit chosen there instead of grams", async ({
  page,
}) => {
  await openTheTart(page, "ingredient-created-in-pieces");
  answerTheProposals(page, "Fève tonka", NONE);
  answerTheQuantityChecked(page, "3", "piece");
  const created = answerTheTonkaCreated(page, "piece");
  answerTheAddition(
    page,
    ofTheArticle(TONKA.id, "3", "piece"),
    tartWith()
      .withIngredient({ ...TONKA, unit: "piece" }, ["3", "piece", "pièces"])
      .counting("3")
      .build(),
  );
  answerTheCost(page, THE_TART.cost);

  await field(page).pressSequentially("Fève tonka");
  await expect(options(page)).toHaveCount(1);
  await field(page).press("Enter");
  await page.getByRole("combobox", { name: "Unité de Fève tonka" }).click();
  await page.getByRole("option", { name: "Pièce", exact: true }).click();
  const quantity = page.getByRole("textbox", { name: "Quantité de Fève tonka à ajouter" });
  await quantity.fill("3");
  await quantity.press("Enter");

  await expect(lines(page)).toHaveCount(3);
  expect(created).toHaveLength(1);
});

test("CPT-07.11 AC5: a kind chosen in the chips shows its proposals alone, each chip with its count", async ({
  page,
}) => {
  await openTheTart(page, "proposals-of-recipes");
  answerTheProposals(page, "cit", PROPOSED_FOR_CIT);

  await field(page).pressSequentially("cit");
  const chips = page.getByRole("radiogroup", { name: "Type de composant" }).getByRole("radio");
  await expect(chips).toHaveText(["Tout3", "Ingrédients2", "Mes recettes1"]);
  await chips.filter({ hasText: "Mes recettes" }).click();

  await expect(options(page)).toHaveText([
    "Crème citron Recette, déjà dans la recette 10,25 € / kg",
    "Créer l'article « cit » Un nouvel ingrédient, en grammes",
  ]);
  // CPT-23.14 AC4: the chip has the focus, so no proposal is active, as Base UI drew it.
  await expect(page.locator("[role=option][data-highlighted]")).toHaveCount(0);
  await expect(field(page)).not.toHaveAttribute("aria-activedescendant");
  await keepScreen(page);
  await chips.filter({ hasText: "Ingrédients" }).click();
  await expect(options(page)).toHaveText([
    "Citron jaune Ingrédient 3,20 € / kg",
    "Citron vert Ingrédient, déjà dans la recette sans prix",
    "Créer l'article « cit » Un nouvel ingrédient, en grammes",
  ]);
});

test("CPT-07.11 AC3: while the proposals of the text now typed are awaited, Enter never chooses a proposal of an earlier text", async ({
  page,
}) => {
  await openTheTart(page, "enter-while-asked");
  answerTheProposals(page, "citron", THE_LEMON_ALONE);
  await field(page).pressSequentially("citron");
  await expect(options(page).first()).toContainText("Citron jaune");
  const later = holdTheProposals(page, "citron zz", NONE);

  await field(page).pressSequentially(" zz");
  await expect.poll(() => later.received.length).toBe(1);
  await field(page).press("Enter");

  await expect(page.getByRole("form", { name: "Ajouter citron zz" })).toBeVisible();
  await expect(
    page.getByRole("textbox", { name: "Quantité de Citron jaune à ajouter" }),
  ).toHaveCount(0);
  later.release();
});

test("CPT-07.11 AC3: one letter, which the core does not search, proposes nothing and says no failure", async ({
  page,
}) => {
  await openTheTart(page, "one-letter");
  const refused = failCommand(page, {
    command: "listComponentProposals",
    arguments: [TART_ID, "c"],
    refusal: { kind: "invalid_input", message: MESSAGE, data: { field: "search" } },
  });
  const asked = answerTheProposals(page, "ci", NONE);

  await field(page).pressSequentially("c");
  await expect.poll(() => callsHandedBackTo(page, "list_component_proposals")).toBe(1);
  // What follows in the page once it reads the refusal has run by the next frame.
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));

  expect(refused).toHaveLength(1);
  await expect(options(page)).toHaveCount(0);
  await expect(page.getByText("Les propositions n'ont pas pu être chargées.")).toHaveCount(0);
  await field(page).pressSequentially("i");
  await expect.poll(() => asked.length).toBe(1);
  await expect(options(page)).toHaveText([
    "Créer l'article « ci » Un nouvel ingrédient, en grammes⏎",
  ]);
});

test("CPT-07.26: the field takes no more than the longest search the core reads", async ({
  page,
}) => {
  await openTheTart(page, "longest-search");
  const longest = "a".repeat(200);
  const asked = answerTheProposals(page, longest, NONE);

  await field(page).fill(longest);
  await expect(options(page)).toHaveCount(1);
  await field(page).press("a");

  await expect(field(page)).toHaveValue(longest);
  expect(asked).toEqual([[TART_ID, longest]]);
});

test("CPT-07.26: the search is asked trimmed, the spaces around it not counted", async ({
  page,
}) => {
  await openTheTart(page, "search-trimmed");
  const asked = answerTheProposals(page, "cit", THE_LEMON_ALONE);

  await field(page).pressSequentially("  cit ");

  await expect(options(page)).toHaveText([
    "Citron jaune Ingrédient 3,20 € / kg",
    "Créer l'article « cit » Un nouvel ingrédient, en grammes",
  ]);
  expect(asked).toEqual([[TART_ID, "cit"]]);
});

test("CPT-07.11 AC4: when the article is created but its line is not added, trying again adds it without creating it twice", async ({
  page,
}) => {
  await openTheTart(page, "ingredient-created-then-retried");
  answerTheProposals(page, "Fève tonka", NONE);
  answerTheQuantityChecked(page, "2", "gram");
  const created = answerTheTonkaCreated(page, "gram");
  const failed = failCommand(page, {
    command: "addComponent",
    arguments: [TART_ID, ofTheArticle(TONKA.id, "2", "gram")],
    refusal: { kind: "database", message: MESSAGE },
  });

  await field(page).pressSequentially("Fève tonka");
  await expect(options(page)).toHaveCount(1);
  await field(page).press("Enter");
  const quantity = page.getByRole("textbox", { name: "Quantité de Fève tonka à ajouter" });
  await quantity.fill("2");
  await quantity.press("Enter");
  await expect(page.getByRole("alert")).toHaveText(
    "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
  );
  const added = answerTheAddition(
    page,
    ofTheArticle(TONKA.id, "2", "gram"),
    tartWith().withIngredient(TONKA, ["2", "gram", "g"]).counting("3").build(),
  );
  answerTheCost(page, THE_TART.cost);
  await quantity.press("Enter");

  await expect(lines(page).last()).toContainText("Fève tonka");
  expect(created).toHaveLength(1);
  expect(failed).toHaveLength(1);
  expect(added).toHaveLength(1);
});

test("CPT-07.26, CPT-23.9 AC4: a quantity the core refuses is said beside its field, and the adder stays on it", async ({
  page,
}) => {
  await openTheTart(page, "quantity-refused");
  answerTheProposals(page, "cit", PROPOSED_FOR_CIT);
  const refused = failCommand(page, {
    command: "addComponent",
    arguments: [TART_ID, ofTheArticle(LEMON.id, "abc", "gram")],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "quantity.value", reason: "not_a_number" },
    },
  });

  await field(page).pressSequentially("cit");
  await expect(options(page)).toHaveCount(4);
  await field(page).press("Enter");
  await quantityOf(page, LEMON.name).fill("abc");
  await quantityOf(page, LEMON.name).press("Enter");

  await expect(quantityOf(page, LEMON.name)).toHaveAccessibleDescription(
    "Écris un nombre plus grand que zéro, comme 20 ou 1,5.",
  );
  await expect(quantityOf(page, LEMON.name)).toBeFocused();
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect(lines(page)).toHaveCount(2);
  expect(refused).toHaveLength(1);
});

test("CPT-07.26: an argument the adder has no field for, refused by the core, is said under the form", async ({
  page,
}) => {
  await openTheTart(page, "argument-refused");
  answerTheProposals(page, "cit", PROPOSED_FOR_CIT);
  failCommand(page, {
    command: "addComponent",
    arguments: [TART_ID, ofTheArticle(LEMON.id, "50", "gram")],
    refusal: { kind: "invalid_input", message: MESSAGE, data: { field: "articleId" } },
  });

  await field(page).pressSequentially("cit");
  await expect(options(page)).toHaveCount(4);
  await field(page).press("Enter");
  await quantityOf(page, LEMON.name).fill("50");
  await quantityOf(page, LEMON.name).press("Enter");

  await expect(page.getByRole("alert")).toHaveText(
    "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
  );
  await expect(quantityOf(page, LEMON.name)).toHaveAccessibleDescription("");
});

test("CPT-07.26: a name another article has is said under the form, and no line is added", async ({
  page,
}) => {
  await openTheTart(page, "ingredient-name-used");
  answerTheProposals(page, "Fève tonka", NONE);
  answerTheQuantityChecked(page, "2", "gram");
  failCommand(page, {
    command: "createArticle",
    arguments: [{ name: TONKA.name, type: "ingredient", unit: "gram" }],
    refusal: {
      kind: "article_name_already_used",
      message: MESSAGE,
      data: { article: { id: TONKA.id, name: TONKA.name } },
    },
  });

  await createAndAdd(page, TONKA.name, "2");

  await expect(page.getByRole("alert")).toHaveText(
    "Un article porte déjà ce nom\u202f: choisis-le parmi les propositions.",
  );
  await expect(lines(page)).toHaveCount(2);
  expect(commandsCalledBy(page)).not.toContain("add_component");
});

test("CPT-07.26: an addition that does not reach the core says so under the form, which keeps the quantity", async ({
  page,
}) => {
  await openTheTart(page, "addition-unreachable");
  answerTheProposals(page, "cit", PROPOSED_FOR_CIT);
  failToReachCommand(page, {
    command: "addComponent",
    arguments: [TART_ID, ofTheArticle(LEMON.id, "50", "gram")],
  });

  await field(page).pressSequentially("cit");
  await expect(options(page)).toHaveCount(4);
  await field(page).press("Enter");
  await quantityOf(page, LEMON.name).fill("50");
  await quantityOf(page, LEMON.name).press("Enter");

  await expect(page.getByRole("alert")).toHaveText(
    "Comptoir ne répond pas. Vérifie ta connexion à Internet, puis réessaie.",
  );
  await expect(quantityOf(page, LEMON.name)).toHaveValue("50");
  await expect(lines(page)).toHaveCount(2);
});

test("CPT-07.26: a creation that does not reach the core says so under the form, and no line is added", async ({
  page,
}) => {
  await openTheTart(page, "creation-unreachable");
  answerTheProposals(page, "Fève tonka", NONE);
  answerTheQuantityChecked(page, "2", "gram");
  failToReachCommand(page, {
    command: "createArticle",
    arguments: [{ name: TONKA.name, type: "ingredient", unit: "gram" }],
  });

  await createAndAdd(page, TONKA.name, "2");

  await expect(page.getByRole("alert")).toHaveText(
    "Comptoir ne répond pas. Vérifie ta connexion à Internet, puis réessaie.",
  );
  await expect(quantityOf(page, TONKA.name)).toHaveValue("2");
  await expect(lines(page)).toHaveCount(2);
  expect(commandsCalledBy(page)).not.toContain("add_component");
});

test("CPT-23.9 AC3: a dose typed for a new name is judged by the core first, then the article is created and the line added at the dose the core reads", async ({
  page,
}) => {
  await openTheTart(page, "dose-checked");
  answerTheProposals(page, "Fève tonka", NONE);
  const checked = answerTheQuantityChecked(page, " 2,5 ", "gram");
  const created = answerTheTonkaCreated(page, "gram");
  const withTheTonka = tartWith().withIngredient(TONKA, ["2,5", "gram", "g"]).counting("3").build();
  const sent = answerTheAddition(page, ofTheArticle(TONKA.id, " 2,5 ", "gram"), withTheTonka);
  answerTheCost(page, THE_TART.cost);

  await createAndAdd(page, TONKA.name, " 2,5 ");

  await expect(lines(page).last()).toContainText("Fève tonka");
  await expect(
    lines(page).last().getByRole("textbox", { name: "Quantité de Fève tonka" }),
  ).toHaveValue("2,5");
  expect(checked).toEqual([[{ value: " 2,5 ", unit: "gram" }]]);
  expect(created).toHaveLength(1);
  expect(sent).toHaveLength(1);
});

test("CPT-23.9 AC3: a dose that does not read is refused on its field and nothing is created", async ({
  page,
}) => {
  await openTheTart(page, "dose-refused");
  answerTheProposals(page, "Fève tonka", NONE);
  const refused = failCommand(page, {
    command: "checkComponentQuantity",
    arguments: [{ value: "0", unit: "gram" }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "quantity", reason: "not_above_zero" },
    },
  });

  await createAndAdd(page, TONKA.name, "0");

  await expect(quantityOf(page, TONKA.name)).toHaveAccessibleDescription(
    "Écris un nombre plus grand que zéro, comme 20 ou 1,5.",
  );
  await expect(quantityOf(page, TONKA.name)).toBeFocused();
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect(lines(page)).toHaveCount(2);
  expect(refused).toHaveLength(1);
  expect(commandsCalledBy(page)).not.toContain("create_article");
  expect(commandsCalledBy(page)).not.toContain("add_component");
});

test("CPT-23.9 AC5, AC6: the proposals say the prices and costs the core wrote, an at least for a cost that misses a price, and the counts it wrote", async ({
  page,
}) => {
  await openTheTart(page, "proposals-written");
  answerTheProposals(page, "cit", {
    proposals: [
      LEMON_PROPOSED,
      CURD_PROPOSED,
      aRecipeProposal()
        .withId("00000000-0000-4000-8000-0000000007b3")
        .named("Crème citron vert")
        .incomplete("au moins 4,10\u00a0€ / kg")
        .build(),
    ],
    everyShown: "3",
    recipesShown: "2",
    ingredientsShown: "1",
    proposalsShown: "3 propositions",
  });

  await field(page).pressSequentially("cit");

  await expect(options(page)).toHaveText([
    "Citron jaune Ingrédient 3,20 € / kg",
    "Crème citron Recette, déjà dans la recette 10,25 € / kg",
    "Crème citron vert Recette au moins 4,10 € / kg",
    "Créer l'article « cit » Un nouvel ingrédient, en grammes",
  ]);
  const chips = page.getByRole("radiogroup", { name: "Type de composant" }).getByRole("radio");
  await expect(chips).toHaveText(["Tout3", "Ingrédients1", "Mes recettes2"]);
  await expect(page.getByText("3 propositions. Tab mène aux types, pour filtrer.")).toBeAttached();
});

test("CPT-23.14 AC1: the focus leaving the field for a control before it closes the list, the text kept", async ({
  page,
}) => {
  await openTheTart(page, "focus-left");
  answerTheProposals(page, "cit", PROPOSED_FOR_CIT);
  await field(page).pressSequentially("cit");
  await expect(options(page)).toHaveCount(4);

  await field(page).press("Shift+Tab");

  await expect(page.getByRole("listbox", { name: "Propositions" })).toBeHidden();
  await expect(field(page)).not.toBeFocused();
  await expect(field(page)).toHaveAttribute("aria-expanded", "false");
  await expect(field(page)).toHaveValue("cit");
});

test("CPT-23.14 AC1: the proposal the arrows reach is scrolled into view inside the list", async ({
  page,
}) => {
  await openTheTart(page, "proposals-scrolled");
  const many = Array.from({ length: 8 }, (_, index) =>
    anIngredientProposal()
      .withId(`00000000-0000-4000-8000-0000000006d${index}`)
      .named(`Citron exemple ${index + 1}`)
      .build(),
  );
  answerTheProposals(page, "cit", {
    proposals: many,
    everyShown: "8",
    recipesShown: "0",
    ingredientsShown: "8",
    proposalsShown: "8 propositions",
  });
  await field(page).pressSequentially("cit");
  await expect(options(page)).toHaveCount(9);

  await field(page).press("ArrowUp");

  const last = options(page).last();
  await expect(last).toHaveAttribute("data-highlighted");
  const list = page.getByRole("listbox", { name: "Propositions" });
  await expect
    .poll(async () => {
      const shown = await list.boundingBox();
      const box = await last.boundingBox();
      // Within a pixel: the browser places boxes at fractions of a pixel.
      return (
        shown !== null &&
        box !== null &&
        box.y >= shown.y - 1 &&
        box.y + box.height <= shown.y + shown.height + 1
      );
    })
    .toBe(true);
});

test("CPT-23.14 AC1: proposals that arrive after the focus left the field do not open the list", async ({
  page,
}) => {
  await openTheTart(page, "late-proposals");
  const late = holdTheProposals(page, "cit", PROPOSED_FOR_CIT);
  await field(page).pressSequentially("cit");
  await expect.poll(() => late.received.length).toBe(1);

  await field(page).press("Shift+Tab");
  late.release();
  await late.handedBack();
  // What follows in the page once it reads the answer has run by the next frame.
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));

  await expect(page.getByRole("listbox", { name: "Propositions" })).toHaveCount(0);
  await expect(field(page)).toHaveAttribute("aria-expanded", "false");
});

/** The badge of a proposal: its hue and the key of its icon. */
async function badgeOf(page: Page, index: number): Promise<[string | null, string | null]> {
  const badge = options(page).nth(index).locator(".ui-badge");
  return [
    await badge.getAttribute("data-colour"),
    await badge.locator("svg").getAttribute("data-icon"),
  ];
}

test("CPT-25.18 AC1: the row at rest opens the field, whose proposals show their icons, their kinds and their prices under the chips and above the keys, and Return adds the one chosen", async ({
  page,
}) => {
  answerTheRecipePage(page, THE_TART);
  await openScreen(page, {
    screen: Screen.RecipeEditing,
    state: "adder",
    path: generatePath(Path.Recipe, { id: TART_ID }),
  });
  answerTheProposals(page, "cit", PROPOSED_FOR_CIT);

  // At rest, the last row of the list, its keys shown.
  await expect(addRow(page)).toHaveText("Ajouter un article ou une recette⇧⌘A");
  await expect(field(page)).toHaveCount(0);
  await addRow(page).click();
  await expect(field(page)).toBeFocused();
  await field(page).pressSequentially("cit");

  await expect(options(page)).toHaveText([
    "Citron jaune Ingrédient 3,20 € / kg",
    "Citron vert Ingrédient, déjà dans la recette sans prix",
    "Crème citron Recette, déjà dans la recette 10,25 € / kg",
    "Créer l'article « cit » Un nouvel ingrédient, en grammes",
  ]);
  // Each its own icon: an article's in the hue the catalogue gives it, a recipe's in the hue of
  // its category.
  expect(await badgeOf(page, 0)).toEqual(["gold", "citron"]);
  expect(await badgeOf(page, 2)).toEqual(["lavender", "creme"]);
  await expect(options(page).last().locator(".ui-badge")).toHaveCount(0);
  await expect(
    page.getByRole("radiogroup", { name: "Type de composant" }).getByRole("radio"),
  ).toHaveText(["Tout3", "Ingrédients2", "Mes recettes1"]);
  await expect(page.locator(".ui-proposal-hints")).toHaveText(
    "↑ ↓ pour choisir ⏎ pour doser ⇥ pour les types",
  );
  await expect(options(page).first()).toHaveAttribute("data-highlighted");
  await keepScreen(page);

  const withTheLemon = tartWith().withIngredient(LEMON, ["50", "gram", "g"]).counting("3").build();
  const sent = answerTheAddition(page, ofTheArticle(LEMON.id, "50", "gram"), withTheLemon);
  answerTheCost(page, THE_TART.cost);
  await field(page).press("Enter");
  await quantityOf(page, LEMON.name).fill("50");
  await quantityOf(page, LEMON.name).press("Enter");

  await expect(lines(page)).toHaveCount(3);
  await expect(lines(page).last()).toContainText("Citron jaune");
  expect(sent).toHaveLength(1);
  // Escape on the field left empty puts the row back at rest, the focus on it.
  await expect(field(page)).toBeFocused();
  await field(page).press("Escape");
  await expect(addRow(page)).toBeFocused();
});

test("CPT-25.18 AC1: the focus leaving the field left empty puts the row back at rest", async ({
  page,
}) => {
  await openTheTart(page, "adder-left");

  await field(page).press("Shift+Tab");

  await expect(field(page)).toHaveCount(0);
  await expect(addRow(page)).toBeVisible();
});

// A name the core proposes nothing for, as the mockup types it.
const CANDIED = {
  id: "00000000-0000-4000-8000-0000000006b1",
  name: "Citron confit",
  unit: "gram",
} as const;

test("CPT-25.18 AC2: the row that doses a new article shows its badge, its name, its quantity and its unit, then Annuler and Ajouter, as drawn", async ({
  page,
}) => {
  await openTheTart(page, "adder-dose");
  answerTheProposals(page, "Citron confit", NONE);

  await field(page).pressSequentially("Citron confit");
  await expect(options(page)).toHaveCount(1);
  await field(page).press("Enter");
  await quantityOf(page, CANDIED.name).fill("40");

  const dosing = page.getByRole("form", { name: "Ajouter Citron confit" });
  await expect(dosing.getByRole("button")).toHaveText(["Annuler", "Ajouter"]);
  await expect(dosing.locator(".ui-badge")).toHaveAttribute("data-colour", "green");
  await keepScreen(page);
});

test("CPT-25.18 AC2: a name that matches nothing offers its creation alone, then the row asks its quantity and its unit, and Ajouter adds the new article", async ({
  page,
}) => {
  await openTheTart(page, "adder-create");
  answerTheProposals(page, "Citron confit", NONE);
  answerTheQuantityChecked(page, "40", "gram");
  const created = answerCommand(page, {
    command: "createArticle",
    arguments: [{ name: CANDIED.name, type: "ingredient", unit: "gram" }],
    answer: {
      ...CANDIED,
      type: "ingredient",
      icon: "citron",
      pieceWeight: null,
      litreWeight: null,
    },
  });
  const withIt = tartWith().withIngredient(CANDIED, ["40", "gram", "g"]).counting("3").build();
  const sent = answerTheAddition(page, ofTheArticle(CANDIED.id, "40", "gram"), withIt);
  answerTheCost(page, THE_TART.cost);

  await field(page).pressSequentially("Citron confit");

  await expect(page.locator(".ui-proposal-heading")).toHaveText("Aucune proposition");
  await expect(options(page)).toHaveText([
    "Créer l'article « Citron confit » Un nouvel ingrédient, en grammes⏎",
  ]);
  await expect(page.getByRole("radiogroup", { name: "Type de composant" })).toHaveCount(0);
  await keepScreen(page);
  await field(page).press("Enter");

  const dosing = page.getByRole("form", { name: "Ajouter Citron confit" });
  await expect(dosing).toContainText("Citron confitUn nouvel ingrédient");
  await expect(quantityOf(page, CANDIED.name)).toBeFocused();
  await expect(page.getByRole("combobox", { name: "Unité de Citron confit" })).toHaveText("Gramme");
  await quantityOf(page, CANDIED.name).fill("40");
  await dosing.getByRole("button", { name: "Ajouter", exact: true }).click();

  await expect(lines(page).last()).toContainText("Citron confit");
  expect(created).toHaveLength(1);
  expect(sent).toHaveLength(1);
});
