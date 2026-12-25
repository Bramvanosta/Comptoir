import type { Locator, Page } from "@playwright/test";
import type {
  ArticleChange,
  ArticleOnItsPage,
  LabelNameShown,
  LabelNameTyped,
} from "../api/bindings.ts";
import {
  CHOCOLATE_HELD,
  FACTS_OF_THE_CHOCOLATE,
  FACTS_OF_THE_LIME,
  FLOUR_HELD,
  LIME_HELD,
} from "../testing/article-facts-of-the-example.ts";
import type { ArticleHeld } from "../testing/article-page-answered.ts";
import { answerTheInspector } from "../testing/article-page-answered.ts";
import { ARTICLES_OF_THE_EXAMPLE } from "../testing/articles-of-the-example.ts";
import {
  answerCommand,
  answerEveryCallUnlessAnswered,
  commandsCalledBy,
  failCommand,
} from "../testing/command-answers.ts";
import { SIDEBAR_OF_THE_EXAMPLE } from "../testing/offer-comparison-of-the-example.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional example data set (CPT-26.4): the sheet "Modifier" of the chocolat
// noir 64 %, the citron vert and the farine T55, opened from their inspector in Articles. The core
// is the test's, in the stage: it writes the line "Sur l'étiquette" and checks and refuses each
// change; the sheet shows what it answers.
const MESSAGE = "An example of a message.";

const inspector = (page: Page) => page.getByRole("region", { name: "Inspecteur de l'article" });
const sheetOf = (page: Page, name: string) => page.getByRole("dialog", { name });
/** The chips of a group of the sheet, by what they turn on. */
const chipsOf = (sheet: Locator, group: string) =>
  sheet.getByRole("group", { name: group, exact: true }).getByRole("button");
/** The names of the chips of a group that are on. */
const onIn = (sheet: Locator, group: string) =>
  sheet.getByRole("group", { name: group, exact: true }).locator('button[aria-pressed="true"]');
const valueField = (sheet: Locator, name: string) =>
  sheet.getByRole("textbox", { name, exact: true });
const onTheLabel = (sheet: Locator) => sheet.locator(".article-facts-on-the-label");

/** The seven values, by their labels, in the order of the sheet. */
const VALUE_LABELS = [
  "Énergie",
  "Matières grasses",
  "dont saturées",
  "Glucides",
  "dont sucres",
  "Protéines",
  "Sel",
] as const;

/** The fourteen, by their words, in the order of Annex II. */
const FOURTEEN = [
  "Gluten",
  "Crustacés",
  "Œufs",
  "Poissons",
  "Arachides",
  "Soja",
  "Lait",
  "Fruits à coque",
  "Céleri",
  "Moutarde",
  "Sésame",
  "Sulfites",
  "Lupin",
  "Mollusques",
];

const plain = (text: string) => ({ text, bold: false });
const bold = (text: string) => ({ text, bold: true });

/** What the core writes on the line "Sur l'étiquette" of each article as the sheet opens. */
const CHOCOLATE_ON_THE_LABEL: LabelNameShown = {
  runs: [
    plain("chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de "),
    bold("soja"),
    plain(", "),
    bold("lait"),
    plain(" entier en poudre)"),
  ],
  note: null,
};
const ALLERGENS_ADDED =
  "Aucun mot entre astérisques : ses allergènes suivent son nom entre parenthèses, en gras. Les recettes qui l'utilisent le disent à compléter sur leur onglet Étiquette, tant que son nom ne les nomme pas.";
const CHOCOLATE_UNMARKED: LabelNameShown = {
  runs: [plain("chocolat noir 64 % ("), bold("soja"), plain(", "), bold("lait"), plain(")")],
  note: ALLERGENS_ADDED,
};
const FLOUR_ON_THE_LABEL: LabelNameShown = {
  runs: [plain("farine de "), bold("blé")],
  note: null,
};
const LIME_ON_THE_LABEL: LabelNameShown = { runs: [plain("citron vert")], note: null };

/** What the sheet of an article asks the core for its line as it opens. */
function typedOf({ article }: ArticleHeld): LabelNameTyped {
  const form = article.facts?.form;
  if (form === undefined) {
    throw new Error(`${article.name} has no facts`);
  }
  return {
    name: form.labelNamePlaceholder,
    labelName: form.labelName,
    allergens: form.allergens,
    cereals: form.allergens.includes("gluten") ? form.cereals : [],
    nutKinds: form.allergens.includes("nuts") ? form.nutKinds : [],
  };
}

/** Answers the line "Sur l'étiquette" for what the sheet holds, from now on. */
function answerTheLine(page: Page, typed: LabelNameTyped, shown: LabelNameShown): void {
  answerCommand(page, { command: "previewLabelName", arguments: [typed], answer: shown });
}

/**
 * Opens Articles on the example data at an article, its inspector answered, and its sheet
 * "Modifier" from its inspector; the line of the sheet answered as it opens, and, for the states a
 * test does not look at, as it opened.
 */
async function openTheSheet(
  page: Page,
  held: ArticleHeld,
  shown: LabelNameShown,
  state: string,
): Promise<Locator> {
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
    answer: ARTICLES_OF_THE_EXAMPLE,
  });
  answerCommand(page, { command: "readSidebar", arguments: [], answer: SIDEBAR_OF_THE_EXAMPLE });
  answerTheInspector(page, held);
  answerEveryCallUnlessAnswered(page, "preview_label_name", shown);
  answerTheLine(page, typedOf(held), shown);
  await openScreen(page, {
    screen: Screen.Article,
    state,
    path: `/achats/articles/${held.article.id}`,
  });
  await inspector(page).getByRole("button", { name: "Modifier", exact: true }).click();
  const sheet = sheetOf(page, held.article.name);
  await expect(sheet).toBeVisible();
  return sheet;
}

/** The change the sheet of an article sends as it opened: every field as the core holds them. */
function changeOf({ article }: ArticleHeld): ArticleChange {
  const form = article.facts?.form;
  if (form === undefined) {
    throw new Error(`${article.name} has no facts`);
  }
  return {
    labelName: form.labelName,
    allergens: form.allergens,
    cereals: form.cereals,
    nutKinds: form.nutKinds,
    traces: form.traces,
    nutrition: form.values,
    ...(form.valuesSource === null ? {} : { valuesSource: form.valuesSource }),
  };
}

/** The citron vert once typed with none and seven values from a reference table, as the core answers it. */
const LIME_TYPED: ArticleOnItsPage = {
  ...LIME_HELD.article,
  facts: {
    allergens: {
      state: "typed",
      countShown: "aucun sur 14",
      contained: [],
      traces: [],
      noneShown: "Ne contient aucun des 14, ni trace.",
    },
    values: {
      state: "typed",
      lines: [
        { label: "Énergie", value: "30 kcal", detail: null },
        { label: "Matières grasses", value: "0,2 g", detail: "dont saturées 0 g" },
        { label: "Glucides", value: "1,9 g", detail: "dont sucres 1,7 g" },
        { label: "Protéines", value: "0,7 g", detail: null },
        { label: "Sel", value: "0 g", detail: null },
      ],
      source: { source: "Table de référence", detail: null, day: "30 nov. 2026" },
    },
    form: {
      ...FACTS_OF_THE_LIME.form,
      values: {
        energy: "30",
        fat: "0,2",
        saturates: "0",
        carbohydrate: "1,9",
        sugars: "1,7",
        protein: "0,7",
        salt: "0",
      },
      valuesSource: "reference_table",
    },
  },
};

/** The seven values of the citron vert from a reference table, as an example. */
const LIME_VALUES = ["30", "0,2", "0", "1,9", "1,7", "0,7", "0"] as const;

test("CPT-26.4 AC1: Modifier of the chocolat noir 64 % opens its sheet with Soja and Lait on, Fruits à coque among the traces, its seven values, its source and its name on the label, as AL-article-modifier and AL-M2-nom-etiquette draw them", async ({
  page,
}) => {
  const sheet = await openTheSheet(page, CHOCOLATE_HELD, CHOCOLATE_ON_THE_LABEL, "allergens-edit");

  await expect(sheet).toHaveAccessibleDescription(
    "Le nom sur l'étiquette, les allergènes et les valeurs pour 100 g.",
  );
  await expect(sheet.getByRole("textbox", { name: "Nom sur l'étiquette" })).toHaveValue(
    "chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de *soja*, *lait* entier en poudre)",
  );
  await expect(sheet.getByRole("textbox", { name: "Nom sur l'étiquette" })).toBeFocused();
  await expect(onTheLabel(sheet)).toHaveText(
    "Sur l'étiquettechocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de soja, lait entier en poudre)",
  );
  await expect(onTheLabel(sheet).locator("b")).toHaveText(["soja", "lait"]);
  await expect(chipsOf(sheet, "Allergènes")).toHaveText(FOURTEEN);
  await expect(onIn(sheet, "Allergènes")).toHaveText(["Soja", "Lait"]);
  await expect(chipsOf(sheet, "Traces possibles")).toHaveText(["Fruits à coque"]);
  await expect(onIn(sheet, "Traces possibles")).toHaveText(["Fruits à coque"]);
  // No kind is asked while neither Gluten nor Fruits à coque is on.
  await expect(sheet.getByRole("group", { name: "Céréales du gluten" })).toHaveCount(0);
  const values = ["565", "41", "25", "38", "34", "8,1", "0,02"];
  for (const [at, label] of VALUE_LABELS.entries()) {
    await expect(valueField(sheet, label)).toHaveValue(values[at] ?? "");
  }
  const source = sheet.getByRole("combobox", { name: "D'après" });
  await expect(source).toHaveText("Étiquette du fournisseur");
  await expect(source).toHaveAccessibleDescription(
    "Chocolatier exemple, sac de 5 kg, l'offre retenue le jour de l'enregistrement",
  );
  await keepScreen(page);
});

test("CPT-26.4 AC2: the citron vert with no chip on, seven values typed and Table de référence chosen, Enregistrer sends one change, the sheet closes and the inspector says aucun and its values, as AL-M2-premiere-saisie draws it", async ({
  page,
}) => {
  const sheet = await openTheSheet(page, LIME_HELD, LIME_ON_THE_LABEL, "first-typing-source");

  await expect(sheet.getByRole("textbox", { name: "Nom sur l'étiquette" })).toHaveValue("");
  await expect(sheet.getByRole("textbox", { name: "Nom sur l'étiquette" })).toHaveAttribute(
    "placeholder",
    "Citron vert",
  );
  await expect(sheet.getByText("Vide, l'étiquette dit son nom.", { exact: false })).toBeVisible();
  await expect(onTheLabel(sheet)).toHaveText("Sur l'étiquettecitron vert");
  await expect(onIn(sheet, "Allergènes")).toHaveCount(0);
  await expect(
    sheet.getByText(
      "Aucun allumé à l'enregistrement : il n'en contient aucun. Tant qu'il n'est pas enregistré, il est à compléter.",
    ),
  ).toBeVisible();
  await expect(sheet.getByText("Les sept ensemble, ou aucune. 0 est une valeur.")).toBeVisible();
  // The menu of the four, open on the sheet not yet typed, as the mockup draws it.
  await sheet.getByRole("combobox", { name: "D'après" }).click();
  await expect(page.getByRole("option")).toHaveText([
    "Étiquette du fournisseur",
    "Fiche technique du fournisseur",
    "Table de référence",
    "Estimé",
  ]);
  await keepScreen(page);
  await page.getByRole("option", { name: "Table de référence" }).click();
  for (const [at, label] of VALUE_LABELS.entries()) {
    await valueField(sheet, label).fill(LIME_VALUES[at] ?? "");
  }

  const changes = answerCommand(page, {
    command: "changeArticle",
    arguments: [
      LIME_HELD.article.id,
      {
        labelName: "",
        allergens: [],
        cereals: [],
        nutKinds: [],
        traces: [],
        nutrition: {
          energy: "30",
          fat: "0,2",
          saturates: "0",
          carbohydrate: "1,9",
          sugars: "1,7",
          protein: "0,7",
          salt: "0",
        },
        valuesSource: "reference_table",
      },
    ],
    answer: LIME_TYPED,
  });
  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(sheet).toBeHidden();
  expect(changes).toHaveLength(1);
  const allergens = inspector(page).getByRole("region", { name: "Allergènes" });
  await expect(allergens.getByRole("heading")).toHaveText("Allergènes aucun sur 14");
  await expect(allergens.getByText("Ne contient aucun des 14, ni trace.")).toBeVisible();
  await expect(
    inspector(page).getByRole("region", { name: "Valeurs pour 100 g" }).locator(".ui-line"),
  ).toHaveText([
    /^Énergie\s*30 kcal$/u,
    /^Matières grasses\s*dont saturées 0 g\s*0,2 g$/u,
    /^Glucides\s*dont sucres 1,7 g\s*1,9 g$/u,
    /^Protéines\s*0,7 g$/u,
    /^Sel\s*0 g$/u,
  ]);
  await expect(
    inspector(page).getByRole("region", { name: "D'après" }).locator(".ui-line"),
  ).toHaveText([/^Table de référence\s*30 nov\. 2026$/u]);
  await checkScreen(page);
});

test("CPT-26.4 AC3: six values typed, Enregistrer leaves the sheet open and the salt says the core's refusal, the focus on it", async ({
  page,
}) => {
  const sheet = await openTheSheet(page, LIME_HELD, LIME_ON_THE_LABEL, "values-refused");
  for (const [at, label] of VALUE_LABELS.slice(0, 6).entries()) {
    await valueField(sheet, label).fill(LIME_VALUES[at] ?? "");
  }
  failCommand(page, {
    command: "changeArticle",
    arguments: [
      LIME_HELD.article.id,
      {
        labelName: "",
        allergens: [],
        cereals: [],
        nutKinds: [],
        traces: [],
        nutrition: {
          energy: "30",
          fat: "0,2",
          saturates: "0",
          carbohydrate: "1,9",
          sugars: "1,7",
          protein: "0,7",
        },
        valuesSource: "supplier_label",
      },
    ],
    refusal: { kind: "incomplete_values", message: MESSAGE, data: { field: "salt" } },
  });
  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  await expect(valueField(sheet, "Sel")).toHaveAccessibleDescription(
    "Les sept valeurs se donnent ensemble : celle-ci manque.",
  );
  await expect(valueField(sheet, "Sel")).toBeFocused();
  await expect(sheet).toBeVisible();
  await keepScreen(page);
});

test("CPT-26.4 AC3: Lait both on and added as a trace, Enregistrer leaves the sheet open and the traces say the core's refusal", async ({
  page,
}) => {
  const sheet = await openTheSheet(page, CHOCOLATE_HELD, CHOCOLATE_ON_THE_LABEL, "traces-refused");
  await sheet.getByRole("button", { name: "Ajouter" }).click();
  await page.getByRole("menuitem", { name: "Lait" }).click();
  await expect(chipsOf(sheet, "Traces possibles")).toHaveText(["Lait", "Fruits à coque"]);

  failCommand(page, {
    command: "changeArticle",
    arguments: [
      CHOCOLATE_HELD.article.id,
      { ...changeOf(CHOCOLATE_HELD), traces: ["milk", "nuts"] },
    ],
    refusal: { kind: "invalid_traces", message: MESSAGE, data: { field: "traces" } },
  });
  await sheet.getByRole("button", { name: "Enregistrer" }).click();

  const traces = sheet.getByRole("group", { name: "Traces possibles", exact: true });
  await expect(traces).toHaveAccessibleDescription(
    "Un allergène qu'il contient n'est pas aussi une trace : retire-le des allergènes ou des traces.",
  );
  await expect(sheet).toBeVisible();
  await keepScreen(page);
});

test("CPT-26.4 AC4: the farine T55 opens with Gluten on and its six cereals, Blé chosen, as AL-R-modifier-cereales draws it; Blé turned off is refused on the row; Fruits à coque on shows its eight, off takes them away", async ({
  page,
}) => {
  const sheet = await openTheSheet(page, FLOUR_HELD, FLOUR_ON_THE_LABEL, "gluten-cereals");

  await expect(onIn(sheet, "Allergènes")).toHaveText(["Gluten"]);
  await expect(chipsOf(sheet, "Céréales du gluten")).toHaveText([
    "Blé",
    "Seigle",
    "Orge",
    "Avoine",
    "Épeautre",
    "Kamut",
  ]);
  await expect(onIn(sheet, "Céréales du gluten")).toHaveText(["Blé"]);
  await expect(onTheLabel(sheet)).toHaveText("Sur l'étiquettefarine de blé");
  await expect(
    sheet.getByText("Avec le gluten, au moins une céréale, comme l'annexe II les nomme.", {
      exact: false,
    }),
  ).toBeVisible();
  await keepScreen(page);

  await chipsOf(sheet, "Céréales du gluten").filter({ hasText: "Blé" }).click();
  failCommand(page, {
    command: "changeArticle",
    arguments: [FLOUR_HELD.article.id, { ...changeOf(FLOUR_HELD), cereals: [] }],
    refusal: { kind: "kinds_missing", message: MESSAGE, data: { field: "cereals" } },
  });
  await sheet.getByRole("button", { name: "Enregistrer" }).click();
  const cereals = sheet.getByRole("group", { name: "Céréales du gluten" });
  await expect(cereals).toHaveAccessibleDescription(
    "Avec le gluten, choisis au moins une céréale.",
  );
  await expect(sheet).toBeVisible();
  await checkScreen(page);

  await chipsOf(sheet, "Allergènes").filter({ hasText: "Fruits à coque" }).click();
  await expect(chipsOf(sheet, "Fruits à coque")).toHaveText([
    "Amandes",
    "Noisettes",
    "Noix",
    "Noix de cajou",
    "Noix de pécan",
    "Noix du Brésil",
    "Pistaches",
    "Noix de macadamia",
  ]);
  await expect(onIn(sheet, "Fruits à coque")).toHaveCount(0);
  await checkScreen(page);
  await chipsOf(sheet, "Allergènes").filter({ hasText: "Fruits à coque" }).click();
  await expect(sheet.getByRole("group", { name: "Fruits à coque", exact: true })).toHaveCount(0);
});

test("CPT-26.4 AC5: a name that marks no word shows its allergens added and what that means, as AL-M2-nom-sans-marque draws it; emptied and saved, the name on the label is sent empty and the sheet opens again on the article's name", async ({
  page,
}) => {
  const sheet = await openTheSheet(
    page,
    CHOCOLATE_HELD,
    CHOCOLATE_ON_THE_LABEL,
    "label-name-unmarked",
  );
  const name = sheet.getByRole("textbox", { name: "Nom sur l'étiquette" });
  answerTheLine(
    page,
    { ...typedOf(CHOCOLATE_HELD), labelName: "chocolat noir 64 %" },
    CHOCOLATE_UNMARKED,
  );
  await name.fill("chocolat noir 64 %");
  await expect(onTheLabel(sheet)).toHaveText("Sur l'étiquettechocolat noir 64 % (soja, lait)");
  await expect(onTheLabel(sheet).locator("b")).toHaveText(["soja", "lait"]);
  await expect(sheet.getByRole("note")).toHaveText(ALLERGENS_ADDED);
  await keepScreen(page);

  const emptied: ArticleOnItsPage = {
    ...CHOCOLATE_HELD.article,
    facts: {
      ...FACTS_OF_THE_CHOCOLATE,
      form: { ...FACTS_OF_THE_CHOCOLATE.form, labelName: "" },
    },
  };
  answerTheLine(page, { ...typedOf(CHOCOLATE_HELD), labelName: "" }, CHOCOLATE_UNMARKED);
  await name.fill("");
  const changes = answerCommand(page, {
    command: "changeArticle",
    arguments: [CHOCOLATE_HELD.article.id, { ...changeOf(CHOCOLATE_HELD), labelName: "" }],
    answer: emptied,
  });
  await sheet.getByRole("button", { name: "Enregistrer" }).click();
  await expect(sheet).toBeHidden();
  expect(changes).toHaveLength(1);

  await inspector(page).getByRole("button", { name: "Modifier", exact: true }).click();
  await expect(name).toHaveValue("");
  await expect(name).toHaveAttribute("placeholder", "Chocolat noir 64 %");
  await expect(onTheLabel(sheet)).toHaveText("Sur l'étiquettechocolat noir 64 % (soja, lait)");
});

test("CPT-26.4 AC5: Annuler closes the sheet, sends nothing and gives the focus back to Modifier", async ({
  page,
}) => {
  const sheet = await openTheSheet(page, CHOCOLATE_HELD, CHOCOLATE_ON_THE_LABEL, "cancelled");
  await chipsOf(sheet, "Allergènes").filter({ hasText: "Sésame" }).click();
  await valueField(sheet, "Sel").fill("0,05");
  await sheet.getByRole("button", { name: "Annuler" }).click();

  await expect(sheet).toBeHidden();
  await expect(
    inspector(page).getByRole("button", { name: "Modifier", exact: true }),
  ).toBeFocused();
  expect(commandsCalledBy(page)).not.toContain("change_article");
  await checkScreen(page);
});

test("CPT-26.4 AC6: the fields of the sheet are reached in order with the keyboard, the name, the fourteen, the cereals, the traces, the source, the seven values, then Annuler and Enregistrer", async ({
  page,
}) => {
  const sheet = await openTheSheet(page, FLOUR_HELD, FLOUR_ON_THE_LABEL, "keyboard");
  const name = sheet.getByRole("textbox", { name: "Nom sur l'étiquette" });
  await expect(name).toBeFocused();
  const inOrder: Locator[] = [
    ...FOURTEEN.map((allergen) =>
      chipsOf(sheet, "Allergènes").filter({ hasText: new RegExp(`^${allergen}$`, "u") }),
    ),
    ...["Blé", "Seigle", "Orge", "Avoine", "Épeautre", "Kamut"].map((cereal) =>
      chipsOf(sheet, "Céréales du gluten").filter({ hasText: cereal }),
    ),
    sheet.getByRole("button", { name: "Ajouter" }),
    sheet.getByRole("combobox", { name: "D'après" }),
    ...VALUE_LABELS.map((label) => valueField(sheet, label)),
    sheet.getByRole("button", { name: "Annuler" }),
    sheet.getByRole("button", { name: "Enregistrer" }),
  ];
  for (const next of inOrder) {
    await page.keyboard.press("Tab");
    await expect(next).toBeFocused();
  }
  // Space turns the chip the focus is on.
  const rye = chipsOf(sheet, "Céréales du gluten").filter({ hasText: "Seigle" });
  await rye.focus();
  await page.keyboard.press(" ");
  await expect(onIn(sheet, "Céréales du gluten")).toHaveText(["Blé", "Seigle"]);
  await checkScreen(page);
});
