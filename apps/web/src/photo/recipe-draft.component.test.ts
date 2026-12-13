import { readFileSync } from "node:fs";
import type { Page } from "@playwright/test";
import type {
  Category,
  ComponentProposals,
  DraftCreation,
  DraftLine,
  PhotoReading,
  RecipeDraft,
} from "../api/bindings.ts";
import {
  applianceOf,
  CHILLER,
  HOB,
  MIXER,
  OVEN as THE_OVEN,
} from "../testing/appliances-of-the-example.ts";
import { aCategory } from "../testing/category-builder.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import { anIngredientProposal } from "../testing/component-proposal-builder.ts";
import { aRecipe } from "../testing/recipe-builder.ts";
import { aRecipeCost } from "../testing/recipe-cost-builder.ts";
import { answerTheRecipePage } from "../testing/recipe-page-answered.ts";
import { answerTheRecipes } from "../testing/recipes-answered.ts";
import { BISCUITS, CATEGORIES, OF_THE_MOCKUP } from "../testing/recipes-of-the-mockup.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples: the draft the core reads from the fictional sheet of a lemon and poppy seed cake
// (ia1.html, views 4 and 5), its articles and the recipe it creates. No photo leaves the test.
const PHOTO = readFileSync(new URL("../testing/photos/fiche-cake.jpg", import.meta.url)).toString(
  "base64",
);
const FLOUR = "00000000-0000-4000-8000-000000000a01";
const SUGAR = "00000000-0000-4000-8000-000000000a02";
const BUTTER = "00000000-0000-4000-8000-000000000a03";
const EGGS = "00000000-0000-4000-8000-000000000a04";
const POPPY = "00000000-0000-4000-8000-000000000a05";
const CAKE = "00000000-0000-4000-8000-000000000a10";
const OVEN = "00000000-0000-4000-8000-000000000d01";

const NNBSP = " ";

function aLine(line: Partial<DraftLine> & Pick<DraftLine, "written" | "content">): DraftLine {
  return {
    readShown: `Lu «${NNBSP}${line.written}${NNBSP}»`,
    isInterpreted: false,
    quantity: null,
    unitWritten: null,
    note: null,
    toReview: null,
    toReviewShown: null,
    ...line,
  };
}

const grams = (value: string) => ({ value, unit: "gram" as const, unitShown: "g" });
const pieces = (value: string) => ({ value, unit: "piece" as const, unitShown: "pièces" });

const DRAFT: RecipeDraft = {
  name: "Cake citron pavot",
  nameReadShown: null,
  category: null,
  yield: { written: "pour 2 cakes", quantity: pieces("2"), noun: "cakes" },
  lines: [
    aLine({
      written: "250 g farine",
      content: { kind: "article", id: FLOUR, name: "Farine T55", icon: "farine" },
      quantity: grams("250"),
    }),
    aLine({
      written: "200 g sucre",
      content: { kind: "article", id: SUGAR, name: "Sucre semoule", icon: "sucre" },
      quantity: grams("200"),
    }),
    aLine({
      written: "150 g beurre fondu",
      content: { kind: "article", id: BUTTER, name: "Beurre doux", icon: "beurre" },
      quantity: grams("150"),
      note: "fondu",
    }),
    aLine({
      written: "4 oeufs",
      content: { kind: "article", id: EGGS, name: "Oeufs entiers", icon: "egg" },
      quantity: pieces("4"),
    }),
    aLine({
      written: "zestes 2 citrons",
      content: { kind: "new_ingredient", name: "Citron jaune", unit: "piece", icon: "citron" },
      quantity: pieces("2"),
      note: "zestes",
    }),
    aLine({
      written: "20 g pavot",
      content: { kind: "new_ingredient", name: "Graines de pavot", unit: "gram", icon: "nut" },
      quantity: grams("20"),
    }),
    aLine({
      written: "1 sachet levure",
      content: { kind: "new_ingredient", name: "Levure chimique", unit: "gram", icon: "wheat" },
      unitWritten: "sachet",
      toReview: "unknown_unit",
      toReviewShown: `Unité «${NNBSP}sachet${NNBSP}» inconnue${NNBSP}: tape la quantité, ou laisse la ligne.`,
    }),
    aLine({
      written: "1 pinc… s…",
      content: { kind: "unknown" },
      toReview: "illegible",
      toReviewShown: "Tape l'article, ou laisse la ligne.",
    }),
  ],
  steps: [
    {
      text: "Blanchir les oeufs et le sucre, ajouter les zestes.",
      textReadShown: null,
      readShown: null,
      workingMinutes: 10,
      workingShown: "10 min",
      restingMinutes: null,
      restingShown: null,
      appliance: null,
    },
    {
      text: "Cuire à 165 °C.",
      textReadShown: null,
      readShown: null,
      workingMinutes: null,
      workingShown: null,
      restingMinutes: null,
      restingShown: null,
      appliance: { name: "Four ventilé", applianceId: OVEN, minutes: 45, timeShown: "45 min" },
    },
    {
      text: "Imbiber de sirop de citron à la sortie du four.",
      textReadShown: null,
      readShown: null,
      workingMinutes: null,
      workingShown: null,
      restingMinutes: null,
      restingShown: null,
      appliance: null,
    },
  ],
  linesToReview: 2,
  linesToReviewShown: "2 lignes à revoir",
  toReviewLeftShown: [null, "1 ligne à revoir", "2 lignes à revoir"],
};

const DRAFTED: PhotoReading = { state: "drafted", draft: DRAFT };

const STEPS_SENT: DraftCreation["steps"] = [
  { text: "Blanchir les oeufs et le sucre, ajouter les zestes.", workingTime: "10" },
  { text: "Cuire à 165 °C.", applianceId: OVEN, applianceTime: "45" },
  { text: "Imbiber de sirop de citron à la sortie du four." },
];

/** The lines the draft sends as the core read it: the six lines that are not to review. */
const LINES_SENT: DraftCreation["lines"] = [
  { content: { kind: "article", id: FLOUR }, quantity: { value: "250", unit: "gram" } },
  { content: { kind: "article", id: SUGAR }, quantity: { value: "200", unit: "gram" } },
  {
    content: { kind: "article", id: BUTTER },
    quantity: { value: "150", unit: "gram" },
    note: "fondu",
  },
  { content: { kind: "article", id: EGGS }, quantity: { value: "4", unit: "piece" } },
  {
    content: { kind: "new_ingredient", name: "Citron jaune", unit: "piece" },
    quantity: { value: "2", unit: "piece" },
    note: "zestes",
  },
  {
    content: { kind: "new_ingredient", name: "Graines de pavot", unit: "gram" },
    quantity: { value: "20", unit: "gram" },
  },
];

const AS_READ: DraftCreation = {
  name: "Cake citron pavot",
  yield: { value: "2", unit: "piece" },
  yieldNoun: "cakes",
  lines: LINES_SENT,
  steps: STEPS_SENT,
};

/**
 * Opens the sheet of the photo over the list of the recipes of the mockup, on the draft the core
 * holds, `drafted` unless the test gives another, and the categories `categories`.
 */
async function openTheDraft(
  page: Page,
  state: string,
  {
    drafted = DRAFTED,
    fileName = "fiche-cake.heic",
    categories = [],
  }: {
    readonly drafted?: PhotoReading;
    readonly fileName?: string;
    readonly categories?: readonly Category[];
  } = {},
): Promise<void> {
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerCommand(page, { command: "readPhotoReading", arguments: [], answer: drafted });
  answerCommand(page, {
    command: "readReadingPhoto",
    arguments: [],
    answer: { name: fileName, jpeg: PHOTO },
  });
  answerCommand(page, {
    command: "listCategories",
    arguments: [],
    answer: { categories: [...categories] },
  });
  await openScreen(page, { screen: Screen.RecipePhoto, state });
  await expect(page.getByRole("textbox", { name: "Nom", exact: true })).toHaveValue(
    "Cake citron pavot",
  );
}

const lineOf = (page: Page, name: string) =>
  page.getByRole("listitem").filter({ has: page.getByRole("button", { name }) });
const toReview = (page: Page) => page.getByRole("status").filter({ hasText: "à revoir" });
const create = (page: Page) => page.getByRole("button", { name: "Créer la recette" }).last();

test("CPT-24.9 AC1: a draft with two lines to review shows them in orange with their reason, counted", async ({
  page,
}) => {
  await openTheDraft(page, "to-review");

  await expect(toReview(page)).toContainText("2 lignes à revoir.");
  const yeast = lineOf(page, "Changer l'article de la ligne Levure chimique");
  const illegible = lineOf(page, "Changer l'article de la ligne Ligne illisible");
  // In orange, the warning in place of its icon.
  const warned = (line: ReturnType<typeof lineOf>) => line.locator("small[data-tone='warn']");
  await expect(warned(yeast)).toContainText(`Unité «${NNBSP}sachet${NNBSP}» inconnue`);
  await expect(yeast.locator("[data-colour]").first()).toHaveAttribute("data-colour", "signal");
  await expect(warned(illegible)).toContainText("Tape l'article, ou laisse la ligne.");
  await expect(warned(lineOf(page, "Changer l'article de la ligne Farine T55"))).toHaveCount(0);
  await expect(page.locator(".draft-foot-count")).toHaveText("2 lignes à revoir");
  await expect(lineOf(page, "Changer l'article de la ligne Graines de pavot")).toContainText(
    "à créer",
  );
  await expect(page.getByText("Four ventilé 45 min")).toBeVisible();
  await keepScreen(page);
});

test("CPT-24.9 AC2: a quantity typed or a line left settles it and the count follows; a line left is not sent", async ({
  page,
}) => {
  await openTheDraft(page, "settled");
  const created = answerCommand(page, {
    command: "createRecipeFromDraft",
    arguments: [
      {
        ...AS_READ,
        lines: [
          ...LINES_SENT.filter(
            (line) => line.content.kind !== "article" || line.content.id !== SUGAR,
          ),
          {
            content: { kind: "new_ingredient", name: "Levure chimique", unit: "gram" },
            quantity: { value: "11", unit: "gram" },
          },
        ],
      },
    ],
    answer: { id: CAKE, articlesCreated: [], createdShown: "Recette créée depuis la photo." },
  });
  answerTheRecipePage(page, {
    recipe: aRecipe().withId(CAKE).build(),
    cost: aRecipeCost().build(),
  });

  await page.getByRole("textbox", { name: "Quantité de Levure chimique" }).fill("11");
  await page.keyboard.press("Enter");
  await expect(toReview(page)).toContainText("1 ligne à revoir.");
  await page.getByRole("button", { name: "Laisser la ligne Ligne illisible" }).click();
  await expect(toReview(page)).toHaveCount(0);
  await expect(lineOf(page, "Changer l'article de la ligne Ligne illisible")).toContainText(
    "Laissée",
  );
  await page.getByRole("button", { name: "Laisser la ligne Sucre semoule" }).click();
  await page.getByRole("button", { name: "Laisser la ligne Farine T55" }).click();
  await page.getByRole("button", { name: "Reprendre la ligne Farine T55" }).click();
  await keepScreen(page);
  await create(page).click();

  await expect.poll(() => created.length).toBe(1);
});

test("CPT-24.9 AC3: a refusal of the core is said on the field it names, among the lines sent", async ({
  page,
}) => {
  await openTheDraft(page, "refused");
  failCommand(page, {
    command: "createRecipeFromDraft",
    arguments: [AS_READ],
    refusal: {
      kind: "invalid_input",
      message: "An example of a message.",
      data: { field: "lines.2.quantity.value", reason: "not_above_zero" },
    },
  });

  await create(page).click();

  await expect(
    page.getByRole("textbox", { name: "Quantité de Beurre doux" }),
  ).toHaveAccessibleDescription("Tape une quantité au-dessus de zéro, comme 250 ou 1,5.");
  await expect(page.getByRole("textbox", { name: "Quantité de Farine T55" })).toHaveValue("250");
  await expect(
    page.getByRole("dialog", { name: "Nouvelle recette depuis une photo" }),
  ).toBeVisible();
});

test("CPT-24.9 AC3: a name another recipe has is said on the name", async ({ page }) => {
  await openTheDraft(page, "name-used");
  failCommand(page, {
    command: "createRecipeFromDraft",
    arguments: [AS_READ],
    refusal: {
      kind: "recipe_name_already_used",
      message: "An example of a message.",
      data: { recipe: { id: CAKE, name: "Cake citron pavot" } },
    },
  });

  await create(page).click();

  await expect(page.getByRole("textbox", { name: "Nom", exact: true })).toHaveAccessibleDescription(
    `Ce nom est déjà celui de la recette «${NNBSP}Cake citron pavot${NNBSP}».`,
  );
});

test("CPT-24.9 AC3: once created, the page of the recipe opens with the banner of the new articles", async ({
  page,
}) => {
  await openTheDraft(page, "created");
  const said = `Recette créée depuis la photo, avec 2 nouveaux articles sans prix${NNBSP}: Citron jaune, Graines de pavot.`;
  answerCommand(page, {
    command: "createRecipeFromDraft",
    arguments: [AS_READ],
    answer: {
      id: CAKE,
      articlesCreated: [
        { id: "00000000-0000-4000-8000-000000000a06", name: "Citron jaune" },
        { id: POPPY, name: "Graines de pavot" },
      ],
      createdShown: said,
    },
  });
  answerTheRecipePage(page, {
    recipe: aRecipe().withId(CAKE).named("Cake citron pavot").build(),
    cost: aRecipeCost().build(),
  });

  await create(page).click();

  await expect(page).toHaveURL(new RegExp(`/recettes/${CAKE}$`, "u"));
  await expect(page.getByText(said)).toBeVisible();
  await expect(page.getByRole("button", { name: "Voir les articles" })).toBeVisible();
  await keepScreen(page);
});

const POPPY_PROPOSED = anIngredientProposal().withId(POPPY).named("Pavot bleu").build();
const THE_POPPY: ComponentProposals = {
  proposals: [POPPY_PROPOSED],
  everyShown: "1",
  recipesShown: "0",
  ingredientsShown: "1",
  proposalsShown: "1 proposition",
};

test("CPT-24.9 AC4: another article chosen from the proposals of a line takes it, without Nouvel article", async ({
  page,
}) => {
  await openTheDraft(page, "changed");
  answerCommand(page, { command: "listDraftProposals", arguments: ["pavot"], answer: THE_POPPY });
  const created = answerCommand(page, {
    command: "createRecipeFromDraft",
    arguments: [
      {
        ...AS_READ,
        lines: LINES_SENT.map((line): DraftCreation["lines"][number] =>
          line.content.kind === "new_ingredient" && line.content.name === "Graines de pavot"
            ? { content: { kind: "article", id: POPPY }, quantity: { value: "20", unit: "gram" } }
            : line,
        ),
      },
    ],
    answer: { id: CAKE, articlesCreated: [], createdShown: "Recette créée depuis la photo." },
  });
  answerTheRecipePage(page, {
    recipe: aRecipe().withId(CAKE).build(),
    cost: aRecipeCost().build(),
  });

  await page
    .getByRole("button", { name: "Changer l'article de la ligne Graines de pavot" })
    .click();
  await page.getByRole("combobox", { name: "Article ou recette de la ligne" }).fill("pavot");
  await page.getByRole("option", { name: /Pavot bleu/u }).click();

  const line = lineOf(page, "Changer l'article de la ligne Pavot bleu");
  await expect(line).toBeVisible();
  await expect(line).not.toContainText("à créer");
  await create(page).click();
  await expect.poll(() => created.length).toBe(1);
});

// The draft of Prune A's mockup (`IA-recette-photo`): six lines, the last a new ingredient, and
// three steps, nothing to review.
const MILK_EGGS = "00000000-0000-4000-8000-000000000a07";
const LEMON = "00000000-0000-4000-8000-000000000a08";
const OF_THE_MOCKUP_DRAFT: RecipeDraft = {
  name: "Cake citron pavot",
  nameReadShown: null,
  category: null,
  yield: { written: "2 cakes", quantity: pieces("2"), noun: "cakes" },
  lines: [
    aLine({
      written: "250 g farine",
      content: { kind: "article", id: FLOUR, name: "Farine T55", icon: "farine" },
      quantity: grams("250"),
    }),
    aLine({
      written: "200 g sucre",
      content: { kind: "article", id: SUGAR, name: "Sucre semoule", icon: "sucre" },
      quantity: grams("200"),
    }),
    aLine({
      written: "150 g beurre fondu",
      content: { kind: "article", id: BUTTER, name: "Beurre doux 82 %", icon: "beurre" },
      quantity: grams("150"),
    }),
    aLine({
      written: "4 oeufs (200 g)",
      content: { kind: "article", id: MILK_EGGS, name: "Oeufs entiers liquides", icon: "egg" },
      quantity: grams("200"),
    }),
    aLine({
      written: "zestes 2 citrons",
      content: { kind: "article", id: LEMON, name: "Citron jaune", icon: "citron" },
      quantity: pieces("2"),
    }),
    aLine({
      written: "20 g pavot",
      content: { kind: "new_ingredient", name: "Graines de pavot", unit: "gram", icon: "nut" },
      quantity: grams("20"),
    }),
  ],
  steps: [
    {
      text: "Blanchir les oeufs et le sucre, ajouter les zestes",
      textReadShown: null,
      readShown: null,
      workingMinutes: 10,
      workingShown: "10 min",
      restingMinutes: null,
      restingShown: null,
      appliance: null,
    },
    {
      text: "Incorporer la farine et le pavot, puis le beurre fondu",
      textReadShown: null,
      readShown: null,
      workingMinutes: 10,
      workingShown: "10 min",
      restingMinutes: null,
      restingShown: null,
      appliance: null,
    },
    {
      text: "Cuire à 165 °C",
      textReadShown: null,
      readShown: null,
      workingMinutes: null,
      workingShown: null,
      restingMinutes: null,
      restingShown: null,
      appliance: { name: "Four ventilé", applianceId: OVEN, minutes: 45, timeShown: "45 min" },
    },
  ],
  linesToReview: 0,
  linesToReviewShown: null,
  toReviewLeftShown: [null],
};

test("CPT-25.23 AC2: the draft shows in Prune A's sheet over the list, the photo beside it, each line with the icon of its article in its hue, the new ingredient to create, the steps with their times", async ({
  page,
}) => {
  await openTheDraft(page, "draft", {
    drafted: { state: "drafted", draft: OF_THE_MOCKUP_DRAFT },
    fileName: "fiche-cake-citron.jpg",
    categories: CATEGORIES,
  });
  const sheet = page.getByRole("dialog", { name: "Nouvelle recette depuis une photo" });

  await expect(sheet).toHaveAccessibleDescription("Relis avant de créer.");
  await expect(sheet.getByRole("img", { name: "La photo de la fiche" })).toBeVisible();
  await expect(sheet.getByText("fiche-cake-citron.jpg")).toBeVisible();
  await sheet.getByRole("combobox", { name: "Catégorie" }).click();
  await sheet.getByRole("option", { name: BISCUITS.name }).click();
  await expect(sheet.getByRole("combobox", { name: "Catégorie" })).toHaveText(BISCUITS.name);
  await expect(sheet.getByRole("heading", { name: "Composants, 6" })).toBeVisible();
  await expect(sheet.getByRole("heading", { name: "Étapes, 3" })).toBeVisible();
  const badgeOf = (name: string) =>
    lineOf(page, `Changer l'article de la ligne ${name}`).locator("[data-colour]").first();
  for (const [name, colour, icon] of [
    ["Farine T55", "slate", "farine"],
    ["Beurre doux 82 %", "gold", "beurre"],
    ["Oeufs entiers liquides", "amber", "egg"],
    ["Graines de pavot", "copper", "nut"],
  ] as const) {
    await expect(badgeOf(name)).toHaveAttribute("data-colour", colour);
    await expect(badgeOf(name).locator("svg")).toHaveAttribute("data-icon", icon);
  }
  await expect(lineOf(page, "Changer l'article de la ligne Graines de pavot")).toContainText(
    "à créer",
  );
  await expect(
    lineOf(page, "Changer l'article de la ligne Citron jaune").getByRole("textbox"),
  ).toHaveValue("2");
  await expect(sheet.getByText("Four ventilé 45 min")).toBeVisible();
  await expect(toReview(page)).toHaveCount(0);
  // The list stays under the sheet, hidden from assistive technology while it shows.
  await expect(page.getByRole("heading", { level: 1 })).toHaveCount(0);
  await keepScreen(page);
});

// The acceptance of 0.1.0-rc.5: a fictional brioche written short on its sheet, read and proposed
// by the reading, what differs from the sheet marked and what was read quoted under it.
const BRIOCHE = "00000000-0000-4000-8000-000000000a11";
const INTERPRETED = "Interprété par l'IA";
const read = (written: string) => `Lu «${NNBSP}${written}${NNBSP}»`;
// What was read in an accessible description, whose spaces are plain ones.
const described = (written: string) => `Lu « ${written} »`;

function aStep(
  step: Partial<RecipeDraft["steps"][number]> & { readonly text: string },
): RecipeDraft["steps"][number] {
  return {
    textReadShown: null,
    readShown: step.textReadShown ?? null,
    workingMinutes: null,
    workingShown: null,
    restingMinutes: null,
    restingShown: null,
    appliance: null,
    ...step,
  };
}

const THE_BRIOCHE: RecipeDraft = {
  name: "Brioche",
  nameReadShown: read("Recette brioche"),
  category: { kind: "new", name: "Viennoiseries" },
  yield: { written: null, quantity: null, noun: null },
  lines: [
    aLine({
      written: "500 g farine, → 25g (475g restants)",
      content: { kind: "article", id: FLOUR, name: "Farine T55", icon: "farine" },
      isInterpreted: true,
      quantity: grams("500"),
      note: "dont 25 g mis de côté",
    }),
    aLine({
      written: "250 g lait",
      content: { kind: "new_ingredient", name: "Lait", unit: "gram", icon: "milk" },
      isInterpreted: true,
      quantity: grams("250"),
    }),
    aLine({
      written: "100 g Beurre doux",
      content: { kind: "article", id: BUTTER, name: "Beurre doux", icon: "beurre" },
      quantity: grams("100"),
    }),
  ],
  steps: [
    aStep({
      text: "Pétrir 5 min, puis ajouter le sel.",
      textReadShown: read("petrir 5 min de pétrissage + sel"),
      appliance: { name: "Pétrin", applianceId: null, minutes: 5, timeShown: "5 min" },
    }),
    aStep({
      text: "Laisser pousser 1 h à 1 h 15 à température ambiante.",
      textReadShown: read("laisser pousser 1h à 1h15 a température"),
      restingMinutes: 75,
      restingShown: "1 h 15",
    }),
    aStep({
      text: "Dégazer, rabattre, puis mettre au frais 30 min.",
      textReadShown: read("degazer rabattre, mettre au repos au frais 30 min"),
      restingMinutes: 30,
      restingShown: "30 min",
    }),
    aStep({ text: "Façonner.", workingMinutes: 10, workingShown: "10 min" }),
  ],
  linesToReview: 0,
  linesToReviewShown: null,
  toReviewLeftShown: [null],
};

async function openTheBrioche(page: Page, state: string): Promise<void> {
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerCommand(page, {
    command: "readPhotoReading",
    arguments: [],
    answer: { state: "drafted", draft: THE_BRIOCHE },
  });
  answerCommand(page, { command: "listAppliances", arguments: [], answer: [] });
  answerCommand(page, {
    command: "readReadingPhoto",
    arguments: [],
    answer: { name: "fiche-brioche.jpg", jpeg: PHOTO },
  });
  answerCommand(page, {
    command: "listCategories",
    arguments: [],
    answer: { categories: [...CATEGORIES] },
  });
  await openScreen(page, { screen: Screen.RecipePhoto, state });
  await expect(page.getByRole("textbox", { name: "Nom", exact: true })).toHaveValue("Brioche");
}

const stepOf = (page: Page, text: string) => page.locator(".ui-line").filter({ hasText: text });

test("Recette rc.5, entries 9 and 16: the name and the category proposed show the mark, the name read under it, a new category to create", async ({
  page,
}) => {
  await openTheBrioche(page, "brioche-name");
  const name = page.getByRole("textbox", { name: "Nom", exact: true });
  const category = page.getByRole("combobox", { name: "Catégorie" });

  await expect(name).toHaveAccessibleDescription(`${INTERPRETED} ${described("Recette brioche")}`);
  await expect(category).toHaveText("Viennoiseries");
  await expect(category).toHaveAccessibleDescription(`${INTERPRETED} à créer`);

  await category.click();
  await page.getByRole("option", { name: BISCUITS.name }).click();

  await expect(category).toHaveText(BISCUITS.name);
  await expect(category).not.toHaveAccessibleDescription(/à créer/u);
  await expect(name).toHaveAccessibleDescription(`${INTERPRETED} ${described("Recette brioche")}`);
});

test("Recette rc.5, entries 10 and 13: a component and a step the reading proposed show the mark and what was read, those taken as written none", async ({
  page,
}) => {
  await openTheBrioche(page, "brioche-lines");
  const mark = (within: ReturnType<typeof lineOf>) =>
    within.getByRole("img", { name: INTERPRETED });

  const flour = lineOf(page, "Changer l'article de la ligne Farine T55");
  await expect(mark(flour)).toHaveCount(1);
  await expect(flour).toContainText(", dont 25 g mis de côté");
  await expect(flour).toContainText(read("500 g farine, → 25g (475g restants)"));
  await expect(mark(lineOf(page, "Changer l'article de la ligne Lait"))).toHaveCount(1);
  await expect(mark(lineOf(page, "Changer l'article de la ligne Beurre doux"))).toHaveCount(0);

  const kneading = stepOf(page, "Pétrir 5 min, puis ajouter le sel.");
  await expect(kneading.getByRole("img", { name: INTERPRETED })).toHaveCount(1);
  await expect(kneading).toContainText(read("petrir 5 min de pétrissage + sel"));
  const shaping = stepOf(page, "Façonner.");
  await expect(shaping.getByRole("img", { name: INTERPRETED })).toHaveCount(0);
  await expect(shaping).not.toContainText("Lu «");
});

test("Recette rc.5, entries 11, 12 and 19: the times of a step say work, rest and appliance, and are sent as they are, with the category to create", async ({
  page,
}) => {
  await openTheBrioche(page, "brioche");
  const created = answerCommand(page, {
    command: "createRecipeFromDraft",
    arguments: [
      {
        name: "Brioche",
        yield: { value: "2", unit: "piece" },
        yieldNoun: "pièces",
        newCategory: "Viennoiseries",
        lines: [
          {
            content: { kind: "article", id: FLOUR },
            quantity: { value: "500", unit: "gram" },
            note: "dont 25 g mis de côté",
          },
          {
            content: { kind: "new_ingredient", name: "Lait", unit: "gram" },
            quantity: { value: "250", unit: "gram" },
          },
          { content: { kind: "article", id: BUTTER }, quantity: { value: "100", unit: "gram" } },
        ],
        steps: [
          {
            text: "Pétrir 5 min, puis ajouter le sel.",
            appliance: "Pétrin",
            applianceTime: "5",
          },
          { text: "Laisser pousser 1 h à 1 h 15 à température ambiante.", restingTime: "75" },
          { text: "Dégazer, rabattre, puis mettre au frais 30 min.", restingTime: "30" },
          { text: "Façonner.", workingTime: "10" },
        ],
      },
    ],
    answer: { id: BRIOCHE, articlesCreated: [], createdShown: "Recette créée depuis la photo." },
  });
  answerTheRecipePage(page, {
    recipe: aRecipe().withId(BRIOCHE).build(),
    cost: aRecipeCost().build(),
  });

  await expect(stepOf(page, "Pétrir 5 min")).toContainText("Pétrin 5 min");
  await expect(stepOf(page, "Laisser pousser")).toContainText("Repos 1 h 15");
  await expect(stepOf(page, "Dégazer")).toContainText("Repos 30 min");
  await expect(stepOf(page, "Façonner.")).toContainText("Travail 10 min");
  await keepScreen(page);
  await page.getByRole("textbox", { name: "Rendement", exact: true }).fill("2");
  await create(page).click();

  await expect.poll(() => created.length).toBe(1);
});

// CPT-11.11: the fictional brioche of the mockups `Photo-appareils` and `Photo-appareil-relier`,
// read on a venue whose appliances are those of the example data of M2: its kneading on the venue's
// "Batteur mélangeur", its baking on "Four à sole", which the venue does not have.
const VIENNOISERIES = aCategory()
  .withId("00000000-0000-4000-8000-0000000005c6")
  .named("Viennoiseries")
  .coloured("gold")
  .withIcon("croissant")
  .build();
const THE_VENUES_APPLIANCES = [MIXER, CHILLER, THE_OVEN, HOB];
const OF_THAT_NAME = "aucun appareil de ce nom";
const DECK_OVEN_BAKING = "Four à sole 20 min";

const THE_BRIOCHE_OF_THE_VENUE: RecipeDraft = {
  name: "Brioche",
  nameReadShown: null,
  category: { kind: "existing", id: VIENNOISERIES.id, name: VIENNOISERIES.name },
  yield: { written: "2 moules", quantity: pieces("2"), noun: "moules" },
  lines: [
    aLine({
      written: "500 g farine",
      content: { kind: "article", id: FLOUR, name: "Farine T55", icon: "farine" },
      quantity: grams("500"),
    }),
    aLine({
      written: "250 g lait",
      content: { kind: "new_ingredient", name: "Lait", unit: "gram", icon: "milk" },
      quantity: grams("250"),
    }),
    aLine({
      written: "100 g beurre",
      content: { kind: "article", id: BUTTER, name: "Beurre doux", icon: "beurre" },
      quantity: grams("100"),
    }),
  ],
  steps: [
    aStep({
      text: "Pétrir 5 min, puis ajouter le sel.",
      textReadShown: read("petrir 5 min + sel"),
      readShown: `${read("petrir 5 min + sel")}, au batteur mélangeur de l'établissement`,
      appliance: { name: MIXER.name, applianceId: MIXER.id, minutes: 5, timeShown: "5 min" },
    }),
    aStep({
      text: "Laisser pousser 1 h à 1 h 15.",
      textReadShown: read("laisser pousser 1h à 1h15"),
      restingMinutes: 75,
      restingShown: "1 h 15",
    }),
    aStep({ text: "Façonner.", workingMinutes: 10, workingShown: "10 min" }),
    aStep({
      text: "Cuire 20 min à 180 °C.",
      textReadShown: read("cuire 20 min four à sole 180"),
      appliance: { name: "Four à sole", applianceId: null, minutes: 20, timeShown: "20 min" },
    }),
  ],
  linesToReview: 0,
  linesToReviewShown: null,
  toReviewLeftShown: [null],
};

/** What the brioche of the venue sends, its last step's appliance as the test gives it. */
function theBriocheSent(baking: Partial<DraftCreation["steps"][number]>): DraftCreation {
  return {
    name: "Brioche",
    yield: { value: "2", unit: "piece" },
    yieldNoun: "moules",
    categoryId: VIENNOISERIES.id,
    lines: [
      { content: { kind: "article", id: FLOUR }, quantity: { value: "500", unit: "gram" } },
      {
        content: { kind: "new_ingredient", name: "Lait", unit: "gram" },
        quantity: { value: "250", unit: "gram" },
      },
      { content: { kind: "article", id: BUTTER }, quantity: { value: "100", unit: "gram" } },
    ],
    steps: [
      { text: "Pétrir 5 min, puis ajouter le sel.", applianceId: MIXER.id, applianceTime: "5" },
      { text: "Laisser pousser 1 h à 1 h 15.", restingTime: "75" },
      { text: "Façonner.", workingTime: "10" },
      { text: "Cuire 20 min à 180 °C.", applianceTime: "20", ...baking },
    ],
  };
}

async function openTheBriocheOfTheVenue(page: Page, state: string): Promise<void> {
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerCommand(page, {
    command: "readPhotoReading",
    arguments: [],
    answer: { state: "drafted", draft: THE_BRIOCHE_OF_THE_VENUE },
  });
  answerCommand(page, {
    command: "readReadingPhoto",
    arguments: [],
    answer: { name: "fiche-brioche.jpg", jpeg: PHOTO },
  });
  answerCommand(page, {
    command: "listCategories",
    arguments: [],
    answer: { categories: [...CATEGORIES, VIENNOISERIES] },
  });
  answerCommand(page, {
    command: "listAppliances",
    arguments: [],
    answer: THE_VENUES_APPLIANCES,
  });
  await openScreen(page, { screen: Screen.RecipePhoto, state });
  await expect(page.getByRole("textbox", { name: "Nom", exact: true })).toHaveValue("Brioche");
}

/** The name of the appliance of the baking, which opens its menu. */
const theBaking = (page: Page) =>
  page.getByRole("button", { name: `Appareil de l'étape${NNBSP}: ${DECK_OVEN_BAKING}` });

/** Creates the brioche of the venue, and answers the call that sends what the test gives. */
function created(page: Page, baking: Partial<DraftCreation["steps"][number]>) {
  const sent = answerCommand(page, {
    command: "createRecipeFromDraft",
    arguments: [theBriocheSent(baking)],
    answer: { id: BRIOCHE, articlesCreated: [], createdShown: "Recette créée depuis la photo." },
  });
  answerTheRecipePage(page, {
    recipe: aRecipe().withId(BRIOCHE).build(),
    cost: aRecipeCost().build(),
  });
  return sent;
}

test("CPT-11.11 AC1, AC2 and AC5: a step uses the venue's appliance it names, one the venue does not have is marked beside its name, as in Photo-appareils", async ({
  page,
}) => {
  await openTheBriocheOfTheVenue(page, "appliances");

  const kneading = stepOf(page, "Pétrir 5 min, puis ajouter le sel.");
  await expect(kneading).toContainText("Batteur mélangeur 5 min");
  await expect(kneading).toContainText(
    `${read("petrir 5 min + sel")}, au batteur mélangeur de l'établissement`,
  );
  await expect(kneading).not.toContainText(OF_THAT_NAME);
  const baking = stepOf(page, "Cuire 20 min à 180 °C.");
  await expect(baking.locator(".ui-tag")).toHaveText(OF_THAT_NAME);
  await expect(theBaking(page)).toHaveText(DECK_OVEN_BAKING);
  await expect(page.getByText("Les appareils lus sont ceux de l'établissement.")).toBeVisible();
  await keepScreen(page);
});

test("CPT-11.11 AC2 and AC3: Garder keeps the mark and the recipe keeps the name on its step without an appliance", async ({
  page,
}) => {
  await openTheBriocheOfTheVenue(page, "appliance-kept");
  const sent = created(page, { appliance: "Four à sole" });

  await theBaking(page).click();
  await page
    .getByRole("menuitem", { name: `Garder «${NNBSP}Four à sole${NNBSP}» sans appareil` })
    .click();

  await expect(stepOf(page, "Cuire 20 min à 180 °C.").locator(".ui-tag")).toHaveText(OF_THAT_NAME);
  await create(page).click();
  await expect.poll(() => sent.length).toBe(1);
});

test("CPT-11.11 AC3 and AC5: the name opens the venue's appliances with their power, then Créer and Garder, as in Photo-appareil-relier; Four ventilé chosen is the step's", async ({
  page,
}) => {
  await openTheBriocheOfTheVenue(page, "appliance-link");
  const sent = created(page, { applianceId: THE_OVEN.id });

  await theBaking(page).click();
  const menu = page.getByRole("menu");
  await expect(menu.getByRole("menuitem")).toHaveText([
    `${MIXER.name}${MIXER.power}`,
    `${CHILLER.name}${CHILLER.power}`,
    `${THE_OVEN.name}${THE_OVEN.power}`,
    `${HOB.name}${HOB.power}`,
    `Créer l'appareil «${NNBSP}Four à sole${NNBSP}»…`,
    `Garder «${NNBSP}Four à sole${NNBSP}» sans appareil`,
  ]);
  await expect(menu.getByRole("menuitem").first()).toBeFocused();
  await keepScreen(page);
  await menu.getByRole("menuitem", { name: /Four ventilé/u }).click();

  const baking = stepOf(page, "Cuire 20 min à 180 °C.");
  await expect(baking.locator(".ui-tag")).toHaveCount(0);
  await expect(baking).toContainText("Four ventilé 20 min");
  await create(page).click();
  await expect.poll(() => sent.length).toBe(1);
});

test("CPT-11.11 AC3: Créer l'appareil « Four à sole »… with 9 kW and 100 % creates it, and the step uses it; a power refused is said on its field", async ({
  page,
}) => {
  await openTheBriocheOfTheVenue(page, "appliance-created");
  const deckOven = applianceOf("00000000-0000-4000-8000-000000011605", "Four à sole", "9", "100");
  const utilisation = `100${"\u00a0"}%`;
  failCommand(page, {
    command: "createAppliance",
    arguments: [{ name: "Four à sole", power: "0", utilisation }],
    refusal: {
      kind: "invalid_input",
      message: "An example of a message.",
      data: { field: "power", reason: "not_above_zero" },
    },
  });
  const made = answerCommand(page, {
    command: "createAppliance",
    arguments: [{ name: "Four à sole", power: "9 kW", utilisation }],
    answer: deckOven,
  });
  answerCommand(page, {
    command: "checkApplianceEnergy",
    arguments: [{ power: "9 kW", utilisation, time: "20" }],
    answer: {
      said: `Énergie de l'étape${NNBSP}: 9${"\u00a0"}kW × 20 min × 100${"\u00a0"}% × 0,25${"\u00a0"}€ = 0,75${"\u00a0"}€`,
      isMissing: false,
    },
  });
  failCommand(page, {
    command: "checkApplianceEnergy",
    arguments: [{ power: "0", utilisation, time: "20" }],
    refusal: {
      kind: "invalid_input",
      message: "An example of a message.",
      data: { field: "power", reason: "not_above_zero" },
    },
  });
  const sent = created(page, { applianceId: deckOven.id });

  await theBaking(page).click();
  await page
    .getByRole("menuitem", { name: `Créer l'appareil «${NNBSP}Four à sole${NNBSP}»…` })
    .click();
  const popover = page.getByRole("dialog", {
    name: `Créer l'appareil «${NNBSP}Four à sole${NNBSP}»`,
  });
  const power = popover.getByRole("textbox", { name: "Puissance" });
  await expect(power).toBeFocused();
  await expect(popover.getByRole("textbox", { name: "Utilisation" })).toHaveValue(utilisation);
  await power.fill("0");
  await popover.getByRole("button", { name: "Créer", exact: true }).click();
  await expect(power).toHaveAccessibleDescription(
    "Écris une puissance au-dessus de zéro, comme 6 kW.",
  );
  await power.fill("9 kW");
  await expect(popover).toContainText("= 0,75");
  await popover.getByRole("button", { name: "Créer", exact: true }).click();

  await expect(popover).toBeHidden();
  expect(made).toHaveLength(1);
  const baking = stepOf(page, "Cuire 20 min à 180 °C.");
  await expect(baking.locator(".ui-tag")).toHaveCount(0);
  await expect(baking).toContainText("Four à sole 20 min");
  await create(page).click();
  await expect.poll(() => sent.length).toBe(1);
});
