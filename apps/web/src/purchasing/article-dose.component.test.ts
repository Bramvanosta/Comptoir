import type { Page } from "@playwright/test";
import type { ShownArticleDose, ShownDoseRow } from "../api/bindings.ts";
import { anArticle } from "../testing/article-builder.ts";
import { type ArticleHeld, answerTheArticle } from "../testing/article-page-answered.ts";
import { answerCommand, commandsCalledBy } from "../testing/command-answers.ts";
import { answerTheInvoiceScreen, EX_2041 } from "../testing/invoice-of-the-example.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on fictional articles (mockups `Dosage-conversions`, `Dosage-convertit`,
// `Dosage-poids-manquant`, `Dosage-bloque` and `Dosage-fait`): eggs dosed in grams, a piece of
// 60 g or none, a lemonade sold on a channel, a box that is a packaging. The core is the test's,
// in the stage: every sentence of the sheet is written here as the core writes it.

const EGGS = anArticle().named("Œufs exemple").dosedIn("gram").typedIn("gram").build();
const WEIGHED_EGGS = anArticle()
  .named("Œufs exemple")
  .dosedIn("gram")
  .typedIn("gram")
  .holding(["pieceWeight"])
  .weighingAPiece({ value: "60", unit: "gram" })
  .build();
const LEMONADE = anArticle().named("Limonade exemple").dosedIn("piece").typedIn("piece").build();
const BOX = anArticle()
  .named("Boîte exemple")
  .ofType("packaging")
  .dosedIn("piece")
  .typedIn("piece")
  .build();
const WRITE = "00000000-0000-4000-8000-00000000d05e";
const UNDO = "00000000-0000-4000-8000-00000000d05f";
const OFFER = "00000000-0000-4000-8000-0000000000f1";
const LINE = "00000000-0000-4000-8000-0000000000c1";
const OTHER_LINE = "00000000-0000-4000-8000-0000000000c2";
const PACKAGING = "00000000-0000-4000-8000-0000000000e1";
const MARCHE = "00000000-0000-4000-8000-0000000000a1";
const OTHER_INVOICE = "00000000-0000-4000-8000-0000000000b9";

const chip = (page: Page, name: string) =>
  page.getByRole("button", { name, exact: true }).and(page.locator("[aria-haspopup]"));
const sheetOf = (page: Page) => page.getByRole("dialog", { name: /^Doser/u });
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });
const primaryOf = (page: Page, name: string) =>
  sheetOf(page).getByRole("button", { name, exact: true });

/** A row of the sheet, as the core writes it. */
const aRow = (row: Partial<ShownDoseRow> & Pick<ShownDoseRow, "id" | "title" | "detail">) => ({
  kind: "component" as const,
  warns: false,
  fate: "converts" as const,
  tag: "se convertit",
  value: null,
  unitShown: null,
  recipeId: null,
  ...row,
});

/** What the core previews of the eggs dosed in pieces, everything converting with 60 g a piece. */
const CONVERTING: ShownArticleDose = {
  articleId: WEIGHED_EGGS.id,
  unit: "piece",
  title: "Doser Œufs exemple en pièces",
  text: "Ce qui se convertit reste tel que tu l'as saisi.",
  action: "Doser en pièces",
  weights: [
    {
      weight: "pieceWeight",
      label: "Poids d'une pièce",
      value: { value: "60", unit: "gram" },
      hint: "Ce que l'article tient déjà. Il convertit ce qui reste en grammes.",
    },
  ],
  offers: [
    aRow({
      kind: "offer",
      id: OFFER,
      title: "Grossiste exemple",
      detail: "Carton de 3 kg à 16,80 €, soit 50 pièces",
    }),
  ],
  recipes: [
    aRow({ id: LINE, title: "Flan exemple", detail: "120 g, soit 2 pièces", recipeId: LINE }),
    aRow({
      id: OTHER_LINE,
      title: "Cake exemple",
      detail: "3 pièces",
      fate: "inTheUnit",
      tag: "déjà en pièces",
      recipeId: OTHER_LINE,
    }),
  ],
  packaging: [],
  invoices: [],
  invoicesSaid: null,
  changes: [{ label: "Prix de l'offre retenue", before: "5,60 € / kg", value: "0,34 € / pièce" }],
  changesSaid: "Aucun coût ne change : chaque quantité garde son poids.",
  incomplete: null,
  blocked: null,
  canDose: true,
};

/** The eggs without a weight of a piece: what stops converting takes a value in pieces. */
const WITHOUT_A_WEIGHT: ShownArticleDose = {
  ...CONVERTING,
  articleId: EGGS.id,
  weights: [
    {
      weight: "pieceWeight",
      label: "Poids d'une pièce",
      value: null,
      hint: "Sans lui, donne une valeur en pièces à chaque ligne en grammes.",
    },
  ],
  offers: [
    aRow({
      kind: "offer",
      id: OFFER,
      title: "Grossiste exemple",
      detail: "Carton de 3 kg à 16,80 €",
      fate: "leftWithout",
      tag: null,
      value: "",
      unitShown: "pièces",
    }),
  ],
  recipes: [
    aRow({
      id: LINE,
      title: "Flan exemple",
      detail: "120 g, rien de saisi : coût incomplet",
      warns: true,
      fate: "leftWithout",
      tag: null,
      value: "",
      unitShown: "pièces",
      recipeId: LINE,
    }),
  ],
  changes: [{ label: "Prix de l'offre retenue", before: "5,60 € / kg", value: "inconnu" }],
  changesSaid: null,
  incomplete: {
    title: "1 recette aura un coût incomplet",
    text: "Flan exemple, sans quantité en pièces.",
  },
};

/**
 * The eggs dosed in pieces with two invoices still to review that hold them (CPT-6, 2026-12-23):
 * EX-2041, whose line is counted in pieces, and one without a number whose line is in litres.
 */
const WITH_INVOICES: ShownArticleDose = {
  ...CONVERTING,
  invoices: [
    {
      invoiceId: EX_2041,
      title: "Facture EX-2041",
      detail: "Laiterie exemple, 28 nov. 2026. Sa ligne se compte en pièces.",
      warns: false,
    },
    {
      invoiceId: OTHER_INVOICE,
      title: "Facture sans numéro",
      detail: "Ferme exemple, 20 déc. 2026. Il lui faut un format en pièces.",
      warns: true,
    },
  ],
  invoicesSaid:
    "Elles restent à relire\u202f: chaque ligne est vérifiée de nouveau à l'enregistrement.",
};

/** The lemonade, sold on Marché: the sheet says why, nothing to dose. */
const BLOCKED: ShownArticleDose = {
  ...CONVERTING,
  articleId: LEMONADE.id,
  unit: "gram",
  title: "Doser Limonade exemple en grammes",
  text: "Ses offres et ses recettes se compteraient ensuite en grammes.",
  action: "Doser en grammes",
  weights: [],
  offers: [],
  recipes: [],
  changes: [],
  changesSaid: null,
  blocked: {
    title: "Vendu sur le canal Marché",
    text: "Limonade exemple s'y vend 2,50 € la pièce. Sur un canal, un article se vend en pièces seulement\u202f: retire-le de Marché, puis reviens changer son dosage.",
    channels: [{ id: MARCHE, name: "Marché" }],
    opensShown: ["Ouvrir Marché"],
  },
  canDose: false,
};

/** The box, a packaging, dosed in grams: its packaging takes its quantity in grams. */
const THE_BOX_IN_GRAMS: ShownArticleDose = {
  ...WITHOUT_A_WEIGHT,
  articleId: BOX.id,
  unit: "gram",
  title: "Doser Boîte exemple en grammes",
  action: "Doser en grammes",
  offers: [],
  recipes: [],
  packaging: [
    aRow({
      kind: "packaging",
      id: PACKAGING,
      title: "Tarte exemple, Marché",
      detail: "1 pièce par pièce vendue, à donner pour doser",
      warns: true,
      fate: "leftWithout",
      tag: null,
      value: "",
      unitShown: "g",
    }),
  ],
  changes: [],
  incomplete: null,
  canDose: false,
};

/** Opens the page of the article held, its reads answered from now on. */
async function openTheArticle(page: Page, state: string, held: ArticleHeld): Promise<void> {
  answerTheArticle(page, held);
  await openScreen(page, {
    screen: Screen.ArticleOffers,
    state,
    path: `/achats/articles/${held.article.id}`,
  });
}

/** Chooses the unit given in "Se dose en" of the conversions of the article. */
async function doseIn(page: Page, chipName: string, unit: string): Promise<void> {
  await chip(page, chipName).click();
  await page.getByRole("radio", { name: unit, exact: true }).click();
  await expect(sheetOf(page)).toBeVisible();
}

test("CPT-6: the conversions say what the article is dosed in on top, with the hint, the unit it is dosed in checked", async ({
  page,
}) => {
  await openTheArticle(page, "dose-conversions", { article: EGGS });

  await chip(page, "En grammes").click();

  const dose = page.getByRole("radiogroup", { name: "Se dose en" });
  await expect(dose.getByRole("radio")).toHaveText(["Grammes", "Pièces", "Litres"]);
  await expect(dose.getByRole("radio", { name: "Grammes" })).toBeChecked();
  await expect(
    page.getByText("Une autre unité montre d'abord ce qui change dans ses offres et ses recettes."),
  ).toBeVisible();
  await keepScreen(page);
});

test("CPT-6: another unit closes the conversions and opens the sheet, everything converting as typed, the weight of the article in its field, nothing written", async ({
  page,
}) => {
  await openTheArticle(page, "dose-converts", { article: WEIGHED_EGGS });
  answerCommand(page, {
    command: "previewArticleDose",
    arguments: [WEIGHED_EGGS.id, { unit: "piece", values: [] }],
    answer: CONVERTING,
  });

  await doseIn(page, "En grammes", "Pièces");

  await expect(page.getByRole("radiogroup", { name: "Se dose en" })).toHaveCount(0);
  await expect(sheetOf(page)).toHaveAccessibleName("Doser Œufs exemple en pièces");
  await expect(
    sheetOf(page).getByRole("textbox", { name: "Poids d'une pièce", exact: true }),
  ).toHaveValue("60");
  await expect(sheetOf(page).getByRole("group", { name: "Offres" })).toContainText(
    "Carton de 3 kg à 16,80 €, soit 50 pièces",
  );
  await expect(sheetOf(page).getByRole("group", { name: "Recettes" })).toContainText([
    "se convertit",
  ]);
  await expect(sheetOf(page).getByText("déjà en pièces")).toBeVisible();
  await expect(sheetOf(page).getByRole("group", { name: "Emballages" })).toHaveCount(0);
  await expect(sheetOf(page).getByRole("group", { name: "Ce que ça change" })).toContainText(
    "Aucun coût ne change : chaque quantité garde son poids.",
  );
  await expect(primaryOf(page, "Doser en pièces")).toBeEnabled();
  expect(commandsCalledBy(page)).not.toContain("change_article_dose");
  await keepScreen(page);
});

test("CPT-6: without a weight, the rows that stop converting take a value in pieces, sent with the preview, and the recipes left incomplete are said", async ({
  page,
}) => {
  await openTheArticle(page, "dose-missing-weight", { article: EGGS });
  answerCommand(page, {
    command: "previewArticleDose",
    arguments: [EGGS.id, { unit: "piece", values: [] }],
    answer: WITHOUT_A_WEIGHT,
  });
  const typed = answerCommand(page, {
    command: "previewArticleDose",
    arguments: [EGGS.id, { unit: "piece", values: [{ kind: "offer", id: OFFER, value: "50" }] }],
    answer: {
      ...WITHOUT_A_WEIGHT,
      offers: WITHOUT_A_WEIGHT.offers.map((offer) => ({ ...offer, value: "50" })),
    },
  });

  await doseIn(page, "En grammes", "Pièces");

  await expect(
    sheetOf(page).getByText("Sans lui, donne une valeur en pièces à chaque ligne en grammes."),
  ).toBeVisible();
  await expect(sheetOf(page).getByRole("group", { name: "Ce que ça change" })).toContainText(
    "1 recette aura un coût incomplet",
  );
  await keepScreen(page);
  await sheetOf(page)
    .getByRole("textbox", { name: "Valeur en pièces, Grossiste exemple" })
    .fill("50");

  await expect.poll(() => typed.length).toBe(1);
});

test("CPT-25: in a row that takes a value, the unit stands as far after its field as soit before it", async ({
  page,
}) => {
  await openTheArticle(page, "dose-value-spaced", { article: EGGS });
  answerCommand(page, {
    command: "previewArticleDose",
    arguments: [EGGS.id, { unit: "piece", values: [] }],
    answer: WITHOUT_A_WEIGHT,
  });

  await doseIn(page, "En grammes", "Pièces");

  const value = sheetOf(page).locator(".article-dose-value").first();
  const so = await value.getByText("soit", { exact: true }).boundingBox();
  const field = await value.getByRole("textbox").boundingBox();
  const unit = await value.getByText("pièces", { exact: true }).boundingBox();
  if (so === null || field === null || unit === null) {
    throw new Error("The row shows no soit, field and unit.");
  }
  const before = field.x - (so.x + so.width);
  expect(before).toBeGreaterThan(0);
  expect(unit.x - (field.x + field.width)).toBeCloseTo(before, 0);
});

test("CPT-26: a sheet higher than the window stops at its foot, its title kept at its top, what it holds scrolling under it", async ({
  page,
}) => {
  await openTheArticle(page, "dose-in-a-low-window", { article: EGGS });
  answerCommand(page, {
    command: "previewArticleDose",
    arguments: [EGGS.id, { unit: "piece", values: [] }],
    answer: WITHOUT_A_WEIGHT,
  });
  await page.setViewportSize({ width: 1280, height: 420 });

  await doseIn(page, "En grammes", "Pièces");

  const sheet = await sheetOf(page).boundingBox();
  expect((sheet?.y ?? 0) + (sheet?.height ?? 0)).toBeLessThanOrEqual(420);
  const title = sheetOf(page).getByRole("heading", { name: "Doser Œufs exemple en pièces" });
  const before = await title.boundingBox();
  const body = sheetOf(page).locator(".ui-sheet-body");
  expect(await body.evaluate((shown) => shown.scrollHeight - shown.clientHeight)).toBeGreaterThan(
    0,
  );

  await body.evaluate((shown) => shown.scrollTo(0, shown.scrollHeight));
  await expect(primaryOf(page, "Doser en pièces")).toBeInViewport();
  expect(await title.boundingBox()).toEqual(before);
  expect(await page.evaluate(() => window.scrollY)).toBe(0);
});

test("CPT-6 (2026-12-23): the invoices still to review that hold the article are named under Factures à relire, each opened from the sheet", async ({
  page,
}) => {
  await openTheArticle(page, "dose-invoices", { article: WEIGHED_EGGS });
  answerCommand(page, {
    command: "previewArticleDose",
    arguments: [WEIGHED_EGGS.id, { unit: "piece", values: [] }],
    answer: WITH_INVOICES,
  });

  await doseIn(page, "En grammes", "Pièces");

  const invoices = sheetOf(page).getByRole("group", { name: "Factures à relire" });
  await expect(invoices).toContainText("Facture EX-2041");
  await expect(invoices).toContainText(
    "Laiterie exemple, 28 nov. 2026. Sa ligne se compte en pièces.",
  );
  await expect(invoices).toContainText(
    "Ferme exemple, 20 déc. 2026. Il lui faut un format en pièces.",
  );
  await expect(invoices).toContainText(
    "Elles restent à relire\u202f: chaque ligne est vérifiée de nouveau à l'enregistrement.",
  );
  await expect(invoices.getByRole("button", { name: "Ouvrir" })).toHaveCount(2);
  await expect(primaryOf(page, "Doser en pièces")).toBeEnabled();
  await keepScreen(page);

  answerTheInvoiceScreen(page);
  await invoices.getByRole("button", { name: "Ouvrir" }).first().click();

  await expect(page).toHaveURL(new RegExp(`/achats/factures/${EX_2041}$`, "u"));
  await expect(page.getByRole("heading", { name: "Facture EX-2041" })).toBeVisible();
});

test("CPT-6: an article sold on a channel is blocked: the sheet names the channel with its button, and the action is disabled", async ({
  page,
}) => {
  await openTheArticle(page, "dose-blocked", { article: LEMONADE });
  answerCommand(page, {
    command: "previewArticleDose",
    arguments: [LEMONADE.id, { unit: "gram", values: [] }],
    answer: BLOCKED,
  });

  await doseIn(page, "En pièces", "Grammes");

  await expect(sheetOf(page)).toContainText("Vendu sur le canal Marché");
  await expect(sheetOf(page)).toContainText("Limonade exemple s'y vend 2,50 € la pièce.");
  await expect(sheetOf(page).getByRole("button", { name: "Ouvrir Marché" })).toBeVisible();
  await expect(primaryOf(page, "Doser en grammes")).toBeDisabled();
  await keepScreen(page);
});

test("CPT-6: a packaging shows its packaging, each taking its quantity in grams before the change can be made", async ({
  page,
}) => {
  await openTheArticle(page, "dose-packaging", { article: BOX });
  answerCommand(page, {
    command: "previewArticleDose",
    arguments: [BOX.id, { unit: "gram", values: [] }],
    answer: THE_BOX_IN_GRAMS,
  });

  await doseIn(page, "En pièces", "Grammes");

  await expect(sheetOf(page).getByRole("group", { name: "Emballages" })).toContainText(
    "à donner pour doser",
  );
  await expect(primaryOf(page, "Doser en grammes")).toBeDisabled();
});

test("CPT-6: Doser en pièces sends the change, the banner says what followed, and Annuler undoes the write", async ({
  page,
}) => {
  await openTheArticle(page, "dose-done", { article: WEIGHED_EGGS });
  answerCommand(page, {
    command: "previewArticleDose",
    arguments: [WEIGHED_EGGS.id, { unit: "piece", values: [] }],
    answer: CONVERTING,
  });
  const sent = answerCommand(page, {
    command: "changeArticleDose",
    arguments: [
      WEIGHED_EGGS.id,
      { unit: "piece", pieceWeight: { value: "60", unit: "gram" }, values: [] },
    ],
    answer: {
      articleId: WEIGHED_EGGS.id,
      write: WRITE,
      said: "Œufs exemple se dose en pièces. 1 offre et 1 recette ajustées.",
    },
  });
  const undone = answerCommand(page, {
    command: "undoWrite",
    arguments: [WRITE],
    answer: { write: UNDO },
  });
  await doseIn(page, "En grammes", "Pièces");

  await primaryOf(page, "Doser en pièces").click();

  await expect(sheetOf(page)).toHaveCount(0);
  expect(sent).toHaveLength(1);
  await expect(banner(page)).toContainText(
    "Œufs exemple se dose en pièces. 1 offre et 1 recette ajustées.",
  );
  await keepScreen(page);

  await banner(page).getByRole("button", { name: "Annuler", exact: true }).click();

  await expect.poll(() => undone.length).toBe(1);
  await expect(banner(page)).toHaveCount(0);
});
