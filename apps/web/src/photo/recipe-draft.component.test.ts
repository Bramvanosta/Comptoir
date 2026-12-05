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

const NNBSP = " ";

function aLine(line: Partial<DraftLine> & Pick<DraftLine, "written" | "content">): DraftLine {
  return {
    readShown: `Lu «${NNBSP}${line.written}${NNBSP}»`,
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
      content: { kind: "new_ingredient", name: "Graines de pavot", unit: "gram", icon: "wheat" },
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
      workingMinutes: 10,
      workingShown: "10 min",
      appliance: null,
    },
    {
      text: "Cuire à 165 °C.",
      workingMinutes: null,
      workingShown: null,
      appliance: { name: "Four ventilé", minutes: 45, timeShown: "45 min" },
    },
    {
      text: "Imbiber de sirop de citron à la sortie du four.",
      workingMinutes: null,
      workingShown: null,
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
  { text: "Cuire à 165 °C.", appliance: "Four ventilé", applianceTime: "45" },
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
      content: { kind: "new_ingredient", name: "Graines de pavot", unit: "gram", icon: "wheat" },
      quantity: grams("20"),
    }),
  ],
  steps: [
    {
      text: "Blanchir les oeufs et le sucre, ajouter les zestes",
      workingMinutes: 10,
      workingShown: "10 min",
      appliance: null,
    },
    {
      text: "Incorporer la farine et le pavot, puis le beurre fondu",
      workingMinutes: 10,
      workingShown: "10 min",
      appliance: null,
    },
    {
      text: "Cuire à 165 °C",
      workingMinutes: null,
      workingShown: null,
      appliance: { name: "Four ventilé", minutes: 45, timeShown: "45 min" },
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
    ["Graines de pavot", "amber", "wheat"],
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
