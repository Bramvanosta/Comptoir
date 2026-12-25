import type { Page } from "@playwright/test";
import { generatePath } from "react-router";
import { Path } from "../routes/paths.ts";
import { notTypedFactsOf } from "../testing/article-facts-of-the-example.ts";
import { answerTheArticlesOfTheExample } from "../testing/articles-of-the-example.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import {
  answerTheInvoiceScreen,
  BUTTER_ID,
  EX_2041,
  EX_2041_MASCARPONE_CREATED,
  EX_2041_RECORDING,
  MASCARPONE_ID,
} from "../testing/invoice-of-the-example.ts";
import { answerTheInvoices } from "../testing/invoices-of-the-example.ts";
import { PLAQUE } from "../testing/offer-comparison-of-the-example.ts";
import { openThePriceForm } from "../testing/price-change-form.ts";
import {
  answerTheArticlesOnceRecorded,
  BUTTER_PRICE_TYPED,
  INVOICES_ONCE_UNDONE,
  PRICES_WITH_A_PRICE_TYPED,
  TYPED_PRICE,
} from "../testing/prices-recorded-of-the-example.ts";
import {
  checkScreen,
  expect,
  keepScreen,
  nameTheScreen,
  openScreen,
  Screen,
  test,
} from "../testing/stage.ts";

// Examples, on the fictional example data set: EX-2041 recorded on the set's today, 30 November
// 2026, its mascarpone created, as the core answers it (CPT-29.17); the core is the test's, in the
// stage. Every word of a price, an invoice and the banner is the core's.

const mainOf = (page: Page) => page.getByRole("main");
const rowsOf = (page: Page) =>
  mainOf(page).getByRole("table", { name: "Articles" }).locator("tbody tr");
const rowOf = (page: Page, name: string) => rowsOf(page).filter({ hasText: name });
const bannerOf = (page: Page) => page.locator(".pending-removal .ui-banner");
const inspectorOf = (page: Page) => page.getByRole("region", { name: "Inspecteur de l'article" });
const pricesOf = (page: Page) => page.getByRole("region", { name: "Prix de l'offre retenue" });
const sourceOf = (page: Page) => page.getByRole("region", { name: "D'où vient ce prix" });
const curveOf = (page: Page) =>
  page.getByRole("figure", { name: "Courbe des prix de l'offre retenue" });

/**
 * Opens EX-2041 with its mascarpone created, records it as the core answers it, and names the
 * screen Articles opens: the butter selected, the banner over it.
 */
async function recordEx2041(page: Page): Promise<void> {
  answerTheInvoiceScreen(page, EX_2041_MASCARPONE_CREATED);
  await openScreen(page, {
    screen: Screen.Invoice,
    state: "mascarpone-created",
    path: generatePath(Path.Invoice, { id: EX_2041 }),
  });
  answerTheArticlesOnceRecorded(page);
  const recorded = answerCommand(page, {
    command: "recordInvoice",
    arguments: [EX_2041],
    answer: EX_2041_RECORDING,
  });
  await mainOf(page).getByRole("button", { name: "Enregistrer 2 prix", exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`/achats/articles/${BUTTER_ID}$`, "u"));
  expect(recorded).toHaveLength(1);
}

test("CPT-29.8 AC1: EX-2041 recorded opens Articles on the butter, the banner saying 2 prix enregistrés depuis la facture EX-2041, the butter at 9,60 € / kg since 28 November with its invoice, the mascarpone new at 6,80 €", async ({
  page,
}) => {
  await recordEx2041(page);
  nameTheScreen(page, { screen: Screen.Articles, state: "prices-recorded" });

  await expect(bannerOf(page)).toContainText("2 prix enregistrés depuis la facture EX-2041");
  await expect(bannerOf(page).getByRole("button", { name: "Annuler" })).toBeVisible();
  await expect(bannerOf(page)).toContainText("⌘Z");
  const butter = rowOf(page, "Beurre doux 82 %");
  await expect(butter).toHaveAttribute("aria-current", "true");
  const price = butter.locator("td").nth(2);
  await expect(price).toContainText("9,60");
  await expect(price).toContainText("/ kg");
  await expect(price).toContainText("depuis le 28 nov., facture EX-2041");
  const mascarpone = rowOf(page, "Mascarpone 40 %");
  await expect(mascarpone).toContainText("Ingrédient, nouveau");
  await expect(mascarpone).toContainText("Laiterie exemple");
  await expect(mascarpone).toContainText("pot de 500 g");
  await expect(mascarpone).toContainText("6,80 €");
  // Another article selected keeps the banner and the mascarpone new.
  await rowOf(page, "Gobelet à emporter").click();
  await expect(bannerOf(page)).toContainText("2 prix enregistrés depuis la facture EX-2041");
  await expect(mascarpone).toContainText("Ingrédient, nouveau");
  await rowOf(page, "Beurre doux 82 %").click();
  await expect(sourceOf(page)).toBeVisible();
  await keepScreen(page);
});

test("CPT-29.8 AC2: the butter's inspector says 9,60 € / kg, its pack, a curve of four points ending at 9,60 € on 28 November, and where the price came from, Facture EX-2041 of Laiterie exemple recorded by Ce poste, which opens the invoice", async ({
  page,
}) => {
  await recordEx2041(page);
  nameTheScreen(page, { screen: Screen.Articles, state: "price-source" });

  await expect(pricesOf(page).locator(".ui-figure > b")).toHaveText("9,60\u00a0€");
  await expect(pricesOf(page).locator(".ui-figure")).toContainText("/ kg");
  await expect(
    pricesOf(page).getByText("Laiterie exemple, plaque de 1 kg à 9,60 € HT"),
  ).toBeVisible();
  const points = curveOf(page).getByRole("listitem");
  await expect(points).toHaveCount(4);
  await expect(points.last()).toHaveText("9,60 € le 28 nov. 2026, prix actuel");
  await expect(curveOf(page).locator(".ui-price-chart-current")).toContainText("9,60 €");
  const invoice = sourceOf(page).getByRole("link", { name: "Facture EX-2041" });
  await expect(invoice).toBeVisible();
  await expect(sourceOf(page)).toContainText("Laiterie exemple, 28 nov. 2026");
  await expect(sourceOf(page).locator(".ui-line").last()).toHaveText(
    "Enregistré parCe poste, aujourd'hui à 14:12",
  );
  // The part of the source and the mascarpone shown, for the evidence.
  await sourceOf(page).scrollIntoViewIfNeeded();
  await rowOf(page, "Mascarpone 40 %").scrollIntoViewIfNeeded();
  await keepScreen(page);

  answerTheInvoiceScreen(page, EX_2041_MASCARPONE_CREATED);
  await invoice.click();
  await expect(page).toHaveURL(new RegExp(`/achats/factures/${EX_2041}$`, "u"));
  await expect(mainOf(page).getByRole("heading", { level: 1 })).toHaveText("Facture EX-2041");
  // Leaving Articles closes the banner.
  await expect(bannerOf(page)).toHaveCount(0);
});

test("CPT-29.8 AC3: Annuler undoes the recording, the butter at 9,40 € since 12 November again, the mascarpone gone, EX-2041 to review in Factures with its mascarpone still to create", async ({
  page,
}) => {
  await recordEx2041(page);
  nameTheScreen(page, { screen: Screen.Articles, state: "recording-undone" });

  const undone = answerCommand(page, {
    command: "undoWrite",
    arguments: [EX_2041_RECORDING.write],
    answer: { write: "0193a000-0000-7000-8000-0000000000f2" },
  });
  answerTheArticlesOfTheExample(page);
  await bannerOf(page).getByRole("button", { name: "Annuler" }).click();

  const butter = rowOf(page, "Beurre doux 82 %");
  await expect(butter.locator("td").nth(2)).toContainText("9,40");
  await expect(butter.locator("td").nth(2)).toContainText("depuis le 12 nov.");
  await expect(rowOf(page, "Mascarpone 40 %")).toHaveCount(0);
  expect(undone).toHaveLength(1);
  await expect(bannerOf(page)).toHaveCount(0);
  // The inspector reads the butter again once the undo is done.
  await expect(pricesOf(page).locator(".ui-figure > b")).toHaveText("9,40\u00a0€");
  await expect(sourceOf(page).getByRole("link")).toHaveText("Facture EX-2026");
  await keepScreen(page);

  answerTheInvoices(page, INVOICES_ONCE_UNDONE);
  await page
    .getByRole("navigation")
    .getByRole("link")
    .filter({ has: page.getByText("Factures", { exact: true }) })
    .click();
  const ex2041 = mainOf(page).getByRole("row").filter({ hasText: "EX-2041" });
  await expect(ex2041).toContainText("À relire");
  answerTheInvoiceScreen(page, EX_2041_MASCARPONE_CREATED);
  await ex2041.click();
  await expect(
    mainOf(page).getByRole("list", { name: "Lignes" }).getByRole("listitem").filter({
      hasText: "Mascarpone 40 %",
    }),
  ).toContainText("créé");
});

test("CPT-29.8: ⌘Z acts the banner, and an undo the core refuses is said under it in its words", async ({
  page,
}) => {
  await recordEx2041(page);
  nameTheScreen(page, { screen: Screen.Articles, state: "undo-refused" });

  failCommand(page, {
    command: "undoWrite",
    arguments: [EX_2041_RECORDING.write],
    refusal: {
      kind: "write_not_undone",
      message: "the invoice changed since",
      data: { reason: "changed_since", said: "La facture EX-2041 a changé depuis." },
    },
  });
  await mainOf(page).focus();
  await page.keyboard.press("Meta+KeyZ");
  await expect(page.locator(".pending-removal-failure")).toHaveText(
    "L'enregistrement de la facture n'a pas été annulé. La facture EX-2041 a changé depuis.",
  );
  await expect(rowOf(page, "Mascarpone 40 %")).toBeVisible();
  await checkScreen(page);
});

test("CPT-29.8 AC4: before any recording, the butter's price says it came from Facture EX-2026 of 12 November, never EX-2033; a price typed by hand since shows no invoice; no state of the screen breaks an accessibility rule", async ({
  page,
}) => {
  answerTheArticlesOfTheExample(page);
  await openScreen(page, {
    screen: Screen.Articles,
    state: "price-source-example",
    path: generatePath(Path.Article, { id: BUTTER_ID }),
  });

  await expect(sourceOf(page).getByRole("link")).toHaveText("Facture EX-2026");
  await expect(sourceOf(page)).toContainText("Laiterie exemple, 12 nov. 2026");
  await expect(sourceOf(page)).not.toContainText("EX-2033");
  // Recorded by the loading of the example data, as the core says its actor.
  await expect(sourceOf(page).locator(".ui-line").last()).toHaveText(
    "Enregistré parDonnées d'exemple, aujourd'hui à 12:00",
  );
  await sourceOf(page).scrollIntoViewIfNeeded();
  await keepScreen(page);

  const added = answerCommand(page, {
    command: "addPurchasePrice",
    arguments: [PLAQUE, { date: "30 nov. 2026", amount: "9,50" }],
    answer: TYPED_PRICE,
  });
  answerCommand(page, {
    command: "listPurchasePricesOfOffer",
    arguments: [PLAQUE],
    answer: PRICES_WITH_A_PRICE_TYPED,
  });
  answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER_ID],
    answer: BUTTER_PRICE_TYPED,
  });
  const form = await openThePriceForm(page, "Laiterie exemple");
  await form.getByRole("textbox", { name: "Nouveau prix" }).fill("9,50");
  await form.getByRole("button", { name: "Enregistrer" }).click();
  await expect(pricesOf(page).locator(".ui-figure > b")).toHaveText("9,50\u00a0€");
  await expect(sourceOf(page)).toHaveCount(0);
  expect(added).toHaveLength(1);
  await checkScreen(page);
  await expect(inspectorOf(page)).not.toContainText("D'où vient ce prix");
});

test("CPT-29.8: Annuler while the mascarpone the recording created is selected says it is gone, its inspector no longer editable", async ({
  page,
}) => {
  await recordEx2041(page);
  nameTheScreen(page, { screen: Screen.Articles, state: "created-undone" });
  answerCommand(page, {
    command: "readArticle",
    arguments: [MASCARPONE_ID],
    answer: {
      id: MASCARPONE_ID,
      name: "Mascarpone 40 %",
      type: "ingredient",
      icon: "creme",
      unit: "gram",
      referenceUnit: "kilogram",
      pieceWeight: null,
      litreWeight: null,
      conversions: ["pieceWeight", "litreWeight"],
      variants: [],
      facts: notTypedFactsOf("Mascarpone 40 %"),
    },
  });
  answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [MASCARPONE_ID],
    answer: { offers: [], variants: [], canBeCompared: false, todayShown: "30 nov. 2026" },
  });
  answerCommand(page, {
    command: "readArticleUses",
    arguments: [MASCARPONE_ID],
    answer: { uses: [], recipesShown: "0 recette", offersShown: "0 offre" },
  });
  await rowOf(page, "Mascarpone 40 %").click();
  await expect(inspectorOf(page).getByRole("textbox")).not.toHaveCount(0);

  // Undone, the core knows the mascarpone no more.
  const unknown = { kind: "unknown_article", message: "unknown article" } as const;
  failCommand(page, { command: "readArticle", arguments: [MASCARPONE_ID], refusal: unknown });
  failCommand(page, {
    command: "listOffersOfArticle",
    arguments: [MASCARPONE_ID],
    refusal: unknown,
  });
  failCommand(page, { command: "readArticleUses", arguments: [MASCARPONE_ID], refusal: unknown });
  answerCommand(page, {
    command: "undoWrite",
    arguments: [EX_2041_RECORDING.write],
    answer: { write: "0193a000-0000-7000-8000-0000000000f2" },
  });
  answerTheArticlesOfTheExample(page);
  await bannerOf(page).getByRole("button", { name: "Annuler" }).click();

  await expect(rowOf(page, "Mascarpone 40 %")).toHaveCount(0);
  await expect(
    inspectorOf(page).getByRole("heading", { name: "Article introuvable" }),
  ).toBeVisible();
  await expect(inspectorOf(page).getByRole("textbox")).toHaveCount(0);
  await expect(inspectorOf(page).getByRole("button")).toHaveCount(0);
  await checkScreen(page);
});
