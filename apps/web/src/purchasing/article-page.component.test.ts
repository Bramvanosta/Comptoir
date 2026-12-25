import type { Page } from "@playwright/test";
import type {
  ArticleOnItsPage as Article,
  ArticleChange,
  ErrorDto,
  OfferAddition,
} from "../api/bindings.ts";
import { anArticle } from "../testing/article-builder.ts";
import {
  type ArticleHeld,
  answerTheArticle,
  answerTheInspector,
  answerTheSidebarOfPurchasing,
  rowOf,
} from "../testing/article-page-answered.ts";
import {
  OF_THE_MOCKUP as ARTICLES_OF_THE_MOCKUP,
  article,
  BUTTER_ROW,
  countsOf,
  LIME,
  listing,
  listingTheSuppliersOfTheMockup,
  MOCKUP_COUNTS,
  openTheArticles,
  RECIPES_OF_THE_BUTTER,
} from "../testing/articles-of-the-mockup.ts";
import { aCategory } from "../testing/category-builder.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  commandsCalledBy,
  failCommand,
  failToReachCommand,
} from "../testing/command-answers.ts";
import { anOffer } from "../testing/offer-builder.ts";
import { aShownPrice, thePricesOfAnOffer } from "../testing/offer-prices-builder.ts";
import { quantityOf } from "../testing/quantities.ts";
import { aRecipe } from "../testing/recipe-builder.ts";
import { aShownOffer, less, more, same } from "../testing/shown-offer-builder.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { aSupplier } from "../testing/supplier-builder.ts";
import {
  DARK_CHOCOLATE,
  FIFTY,
  SEVENTY,
  SIXTY_FOUR,
  THE_DARK_CHOCOLATE,
  WHOLESALER_64,
} from "../testing/variants-of-the-mockup.ts";

// Examples, on the fictional butter of the mockup (m1.html, view 6): the core is the test's, in
// the stage.
const MESSAGE = "An example of a message.";
const BUTTER = anArticle().build();
// The identifier of the one price a preferred offer of a case is given: its current price.
const ITS_PRICE = "00000000-0000-4000-8000-0000000007c0";

/**
 * The prices of a preferred offer with one price, current, as the core writes them, on 30
 * November 2026: its amount and value, its day and day of the year, and its drawn numbers.
 */
const itsPriceAlone = (
  written: readonly [string, string],
  day: readonly [string, string],
  drawn: readonly [number, number],
) =>
  thePricesOfAnOffer()
    .listing([aShownPrice(ITS_PRICE, "current", written, day, drawn)])
    .build();

/** The page of an article at its path, in the desktop window. */
function openThePageOf(page: Page, state: string, article: Article): Promise<void> {
  return openScreen(page, {
    screen: Screen.ArticleOffers,
    state,
    path: `/achats/articles/${article.id}`,
  });
}

async function openTheArticle(page: Page, state: string, held: ArticleHeld) {
  const reads = answerTheArticle(page, held);
  await openThePageOf(page, state, held.article);
  return reads;
}

/** Answers a change of the butter with the article given, from now on. */
const changing = (page: Page, change: ArticleChange, answer: Article) =>
  answerCommand(page, { command: "changeArticle", arguments: [BUTTER.id, change], answer });

/** Refuses a change of the butter with the error given, from now on. */
const refusing = (page: Page, change: ArticleChange, refusal: ErrorDto) =>
  failCommand(page, { command: "changeArticle", arguments: [BUTTER.id, change], refusal });

/** Opens the page again, as a person who comes back to it, the core answering what it now holds. */
async function reopen(page: Page, held: ArticleHeld): Promise<void> {
  answerTheArticle(page, held);
  await page.reload();
  await page.getByRole("main").waitFor();
  await checkScreen(page);
}

const nameField = (page: Page) => page.getByRole("textbox", { name: "Nom de l'article" });
/** The chip of the head that opens something, not what it opened. */
const chip = (page: Page, name: string) =>
  page.getByRole("button", { name, exact: true }).and(page.locator("[aria-haspopup]"));
/** The lines of the offers, in their order. */
const offerLines = (page: Page) =>
  page.getByRole("region", { name: /^Offres/u }).getByRole("listitem");
/**
 * What a card says under its supplier, its pack and its price then its difference on a line of its
 * own, as their text is, spaces that never break included.
 */
const descriptionOf = (page: Page, line: number) =>
  offerLines(page)
    .nth(line)
    .locator(".offer-card-body")
    .evaluate((body) =>
      [body.querySelector(".offer-card-pack > span"), body.querySelector(".offer-difference")]
        .map((element) => element?.textContent)
        .filter((text) => text !== undefined)
        .join("\n"),
    );
/** Deletes an offer from its menu "…", named by its supplier and its pack. */
async function deleteTheOffer(page: Page, offer: string): Promise<void> {
  await page.getByRole("button", { name: `Autres actions, l'offre ${offer}` }).click();
  await page.getByRole("menuitem", { name: "Supprimer l'offre" }).click();
}
/** What the inspector says of a change, to assistive technology. */
const said = (page: Page) =>
  page.getByRole("region", { name: "Inspecteur de l'article" }).getByRole("status");

test("CPT-06.7 AC1: the head shows the badge of the type, the name, and the chips of the type and of the unit", async ({
  page,
}) => {
  await openTheArticle(page, "head", { article: BUTTER });

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Articles");
  await expect(nameField(page)).toHaveValue("Beurre doux 82 %");
  await expect(chip(page, "Ingrédient")).toBeVisible();
  await expect(chip(page, "En grammes")).toBeVisible();
  await expect(page.getByRole("link", { name: /^Articles/u })).toHaveAttribute(
    "aria-current",
    "page",
  );
});

test("CPT-06.7 AC1: a name changed in the head is sent, shown, and shown again once the page is reopened", async ({
  page,
}) => {
  await openTheArticle(page, "name", { article: BUTTER });
  const renamed: Article = { ...BUTTER, name: "Beurre doux AOP" };
  // Sent as typed: the core trims it.
  const sent = changing(page, { name: "  Beurre doux AOP " }, renamed);

  await nameField(page).fill("  Beurre doux AOP ");
  await nameField(page).press("Enter");

  await expect(nameField(page)).toHaveValue("Beurre doux AOP");
  // Leaving the field after Enter sends nothing more.
  await nameField(page).blur();
  expect(sent).toHaveLength(1);

  await reopen(page, { article: renamed });
  await expect(nameField(page)).toHaveValue("Beurre doux AOP");
});

test("CPT-06.7 AC1: a name another article has is said beside the field, and Escape puts the name back", async ({
  page,
}) => {
  await openTheArticle(page, "name-used", { article: BUTTER });
  refusing(
    page,
    { name: "beurre demi-sel" },
    {
      kind: "article_name_already_used",
      message: MESSAGE,
      data: { article: { id: "00000000-0000-4000-8000-0000000007a2", name: "Beurre demi-sel" } },
    },
  );

  await nameField(page).fill("beurre demi-sel");
  await nameField(page).blur();

  await expect(nameField(page)).toHaveAccessibleDescription(
    "Ce nom est déjà celui de l'article « Beurre demi-sel ».",
  );
  await keepScreen(page);
  await nameField(page).press("Escape");
  await expect(nameField(page)).toHaveValue("Beurre doux 82 %");
  await expect(nameField(page)).toHaveAccessibleDescription("");
});

test("CPT-06.7 AC1: a name the core did not keep is sent again by Enter, never by leaving the field", async ({
  page,
}) => {
  await openTheArticle(page, "name-again", { article: BUTTER });
  const refused = refusing(
    page,
    { name: "Beurre doux AOP" },
    { kind: "database", message: MESSAGE },
  );

  await nameField(page).fill("Beurre doux AOP");
  await nameField(page).press("Enter");
  await expect(nameField(page)).toHaveAccessibleDescription(
    "La modification n'a pas abouti, et ce n'est pas de ton fait. Réessaie dans un instant.",
  );
  await nameField(page).blur();
  expect(refused).toHaveLength(1);

  const kept = changing(page, { name: "Beurre doux AOP" }, { ...BUTTER, name: "Beurre doux AOP" });
  await nameField(page).press("Enter");

  expect(kept).toHaveLength(1);
});

test("CPT-06.7 AC1 and CPT-23.6 AC4: an empty name is sent as typed, and the core's refusal said beside the field", async ({
  page,
}) => {
  await openTheArticle(page, "name-missing", { article: BUTTER });
  const refused = refusing(
    page,
    { name: "  " },
    { kind: "invalid_input", message: MESSAGE, data: { field: "name", reason: "empty" } },
  );

  await nameField(page).fill("  ");
  await nameField(page).press("Enter");

  await expect(nameField(page)).toHaveAccessibleDescription("Écris le nom de l'article.");
  expect(refused).toHaveLength(1);
});

test("CPT-06.7 AC1: a type chosen from its chip is sent, shown, and shown again once the page is reopened", async ({
  page,
}) => {
  await openTheArticle(page, "type", { article: BUTTER });
  const changed: Article = { ...BUTTER, type: "resold_as_it_is" };
  const sent = changing(page, { type: "resold_as_it_is" }, changed);

  await chip(page, "Ingrédient").click();
  await expect(page.getByRole("button", { name: "Ingrédient" }).last()).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await page.getByRole("button", { name: "Revendu tel quel" }).click();

  await expect(chip(page, "Revendu tel quel")).toBeVisible();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(sent).toHaveLength(1);

  await reopen(page, { article: changed });
  await expect(chip(page, "Revendu tel quel")).toBeVisible();
});

// The refusal of a change to packaging: two recipes use the butter as an ingredient.
const USED_AS_AN_INGREDIENT: ErrorDto = {
  kind: "article_used_as_an_ingredient",
  message: MESSAGE,
  data: {
    uses: [
      { kind: "recipe", id: "00000000-0000-4000-8000-0000000007c1", name: "Flan exemple" },
      { kind: "recipe", id: "00000000-0000-4000-8000-0000000007c2", name: "Tarte exemple" },
    ],
    // As the core says them.
    recipesUsingIt:
      "les recettes «\u202fFlan exemple\u202f» et «\u202fTarte exemple\u202f» l'utilisent",
  },
};

test("CPT-06.7 AC1: a change to packaging the core refuses, since recipes use the article, names them in the choice", async ({
  page,
}) => {
  await openTheArticle(page, "type-refused", { article: BUTTER });
  refusing(page, { type: "packaging" }, USED_AS_AN_INGREDIENT);

  await chip(page, "Ingrédient").click();
  await page.getByRole("button", { name: "Emballage" }).click();

  await expect(page.getByRole("alert")).toHaveText(
    "Cet article ne peut pas devenir un emballage : les recettes « Flan exemple » et « Tarte exemple » l'utilisent comme ingrédient.",
  );
  await expect(chip(page, "Ingrédient")).toBeVisible();
  await keepScreen(page);
});

test("CPT-06.7 AC1: a change that does not reach the core says so in the choice of the type", async ({
  page,
}) => {
  await openTheArticle(page, "type-unreachable", { article: BUTTER });
  failToReachCommand(page, {
    command: "changeArticle",
    arguments: [BUTTER.id, { type: "packaging" }],
  });

  await chip(page, "Ingrédient").click();
  await page.getByRole("button", { name: "Emballage" }).click();

  await expect(page.getByRole("alert")).toHaveText(
    "Comptoir ne répond pas. Vérifie ta connexion à Internet, puis réessaie.",
  );
});

const EGG = anArticle()
  .named("Oeuf entier")
  .dosedIn("piece")
  .typedIn("piece")
  .holding(["pieceWeight"])
  .build();
// A carton of 3 kg of eggs at 18,00 €: priced per piece once a piece has a weight.
const eggOffer = () =>
  aShownOffer()
    .from("Grossiste exemple")
    .inAPack("carton de 3 kg", "Carton de 3 kg")
    .pricedAt("18,00\u00a0€");
const EGG_PRICES = itsPriceAlone(
  ["18,00\u00a0€", "18,00"],
  ["3 nov. 2026", "3 nov."],
  [20_760, 180_000],
);
const EGG_HELD: ArticleHeld = {
  article: EGG,
  offers: [eggOffer().notPriced("missing_piece_weight").build()],
  prices: EGG_PRICES,
};
const pieceWeight = (page: Page) =>
  page.getByRole("textbox", { name: "Poids d'une pièce", exact: true });

test("CPT-06.7 AC1: the weight of a piece typed in the conversions is sent, and shown again once the page is reopened", async ({
  page,
}) => {
  const reads = await openTheArticle(page, "conversions", EGG_HELD);
  const weighed: Article = { ...EGG, pieceWeight: { value: "60", unit: "gram" } };
  const sent = answerCommand(page, {
    command: "changeArticle",
    arguments: [
      EGG.id,
      // As typed: the core reads it.
      { pieceWeight: { value: "60", unit: "gram" } },
    ],
    answer: weighed,
  });
  await expect(offerLines(page)).toContainText(["Poids d'une pièce manquant"]);
  const priced: ArticleHeld = {
    article: weighed,
    offers: [eggOffer().unitPricedAt("0,36\u00a0€ / pièce", "3 nov. 2026").build()],
    prices: EGG_PRICES,
  };
  const readAgain = answerTheArticle(page, priced);

  await chip(page, "En pièces").click();
  // "Se dose en" comes first (CPT-6): the focus goes to the unit the article is dosed in.
  await expect(page.getByRole("radio", { name: "Pièces", exact: true })).toBeFocused();
  // An article dosed in pieces has no weight of a litre: no conversion links pieces and a volume.
  await expect(page.getByRole("textbox", { name: /Poids d'un litre/u })).toHaveCount(0);
  await pieceWeight(page).fill("60");
  await keepScreen(page);
  await page.getByRole("dialog").getByRole("button", { name: "Enregistrer" }).click();

  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(sent).toHaveLength(1);
  await expect(said(page)).toHaveText("Les conversions de l'article sont enregistrées.");
  // The weight changes the unit prices, which the offers are read again for.
  await expect(
    page.getByRole("region", { name: "Prix de l'offre retenue" }).locator(".ui-figure"),
  ).toHaveText("0,36 € / pièce");
  expect(reads).toHaveLength(1);
  expect(readAgain).toHaveLength(1);

  await reopen(page, priced);
  await chip(page, "En pièces").click();
  await expect(pieceWeight(page)).toHaveValue("60");
  await expect(page.getByRole("radio", { name: "g", exact: true }).first()).toBeChecked();
});

test("CPT-06.7 AC1: the conversions show the weights as the article holds them, and a weight emptied is removed", async ({
  page,
}) => {
  const milk = anArticle()
    .named("Lait entier")
    .dosedIn("litre")
    .typedIn("litre")
    .holding(["litreWeight"])
    // As the core writes 2063/2000 of a kilogram.
    .weighingALitre({ value: "1,032", unit: "kilogram" })
    .build();
  await openTheArticle(page, "conversions-held", { article: milk });
  const sent = answerCommand(page, {
    command: "changeArticle",
    // Sent as typed: the core removes a weight left blank.
    arguments: [milk.id, { litreWeight: { value: "", unit: "kilogram" } }],
    answer: { ...milk, litreWeight: null },
  });

  await chip(page, "En litres").click();
  const litreWeight = page.getByRole("textbox", { name: "Poids d'un litre", exact: true });
  await expect(litreWeight).toHaveValue("1,032");
  await expect(page.getByRole("radio", { name: "kg" })).toBeChecked();
  await expect(pieceWeight(page)).toHaveCount(0);
  await litreWeight.fill("");
  await page.getByRole("dialog").getByRole("button", { name: "Enregistrer" }).click();

  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(sent).toHaveLength(1);
});

test("CPT-06.7 AC1 and CPT-23.6 AC4: a weight the core refuses as no number above zero is said beside it and takes the focus", async ({
  page,
}) => {
  await openTheArticle(page, "weight-refused", { article: BUTTER });
  const refused = refusing(
    page,
    { pieceWeight: { value: "0", unit: "gram" } },
    {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "pieceWeight", reason: "not_above_zero" },
    },
  );

  await chip(page, "En grammes").click();
  await pieceWeight(page).fill("0");
  await page.getByRole("dialog").getByRole("button", { name: "Enregistrer" }).click();

  await expect(pieceWeight(page)).toHaveAccessibleDescription(
    "Écris un poids plus grand que zéro, comme 60 ou 1,5, ou vide le champ.",
  );
  await expect(pieceWeight(page)).toBeFocused();
  expect(refused).toHaveLength(1);
});

test("CPT-06.7: an article the core does not know says so, with the way back to the articles", async ({
  page,
}) => {
  const unknown = { kind: "unknown_article", message: MESSAGE } as const;
  failCommand(page, { command: "readArticle", arguments: [BUTTER.id], refusal: unknown });
  failCommand(page, { command: "listOffersOfArticle", arguments: [BUTTER.id], refusal: unknown });
  failCommand(page, { command: "readArticleUses", arguments: [BUTTER.id], refusal: unknown });
  // The list holds another article: the butter has gone.
  const flour = rowOf({
    article: anArticle().withId("00000000-0000-4000-8000-0000000007a2").named("Farine T55").build(),
  });
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null, without: null }],
    answer: {
      articles: [flour],
      count: 1,
      countShown: "1 article",
      keptShown: "1 article",
      withoutPriceShown: "1",
      toCompleteShown: null,
      daysOldOfEveryPrice: [],
    },
  });
  answerTheSidebarOfPurchasing(page, {
    articlesShown: "1",
    suppliersShown: "0",
    invoicesShown: "0",
  });
  await openThePageOf(page, "unknown", BUTTER);

  await expect(page.getByRole("heading", { level: 2 })).toHaveText("Article introuvable");
  await expect(page.getByRole("link", { name: "Revenir aux articles" })).toHaveAttribute(
    "href",
    "/achats",
  );
});

test("CPT-06.7: when the core fails to give the article, the page says so and asks again on demand", async ({
  page,
}) => {
  answerTheArticle(page, { article: BUTTER });
  failCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER.id],
    refusal: { kind: "database", message: MESSAGE },
  });
  await openThePageOf(page, "failed", BUTTER);

  await expect(page.getByRole("alert")).toHaveText("L'article n'a pas pu être chargé.");
  answerTheArticle(page, { article: BUTTER });
  await page.getByRole("button", { name: "Réessayer" }).click();
  await expect(nameField(page)).toHaveValue("Beurre doux 82 %");
});

// The offers of the butter in the mockup: the plaque of the dairy, preferred, and the carton of
// the wholesaler, cheaper per kilogram.
const DAIRY = aShownOffer().build();
const WHOLESALER_SUPPLIER = {
  id: "00000000-0000-4000-8000-0000000007f2",
  name: "Grossiste exemple",
};
/** The carton of the wholesaler, without its difference to the preferred offer of a case. */
const wholesaler = () =>
  aShownOffer()
    .withId("00000000-0000-4000-8000-0000000007b2")
    .fromSupplier(WHOLESALER_SUPPLIER)
    .inAPack("carton de 10 kg", "Carton de 10 kg")
    .pricedAt("89,00\u00a0€")
    .unitPricedAt("8,90\u00a0€ / kg", "3 nov. 2026")
    .notPreferred();
const WHOLESALER = wholesaler().differing(less("5,3", "0,50\u00a0€")).build();
const OF_THE_MOCKUP: ArticleHeld = { article: BUTTER, offers: [DAIRY, WHOLESALER] };
// The offers as the core holds them, which a choice of the preferred one answers.
const DAIRY_HELD = anOffer().build();
const WHOLESALER_HELD = anOffer()
  .withId(WHOLESALER.id)
  .fromSupplier(WHOLESALER_SUPPLIER)
  .inAPack(quantityOf(10, "kilogram"), "carton")
  .pricedAt(8900, "2026-11-03")
  .unitPricedAt(890, "kilogram")
  .notPreferred()
  .build();
/** The plaquette of the creamery, dearer than the plaque, without its difference of a case. */
const plaquette = () =>
  aShownOffer()
    .withId("00000000-0000-4000-8000-0000000007b3")
    .from("Crémerie exemple")
    .inAPack("plaquette de 500 g", "Plaquette de 500 g")
    .pricedAt("4,94\u00a0€")
    .unitPricedAt("9,88\u00a0€ / kg", "20 nov. 2026")
    .notPreferred();
const PLAQUETTE_HELD = anOffer()
  .withId("00000000-0000-4000-8000-0000000007b3")
  .from("Crémerie exemple")
  .inAPack(quantityOf(500, "gram"), "plaquette")
  .pricedAt(494, "2026-11-20")
  .unitPricedAt(988, "kilogram")
  .notPreferred()
  .build();
const PLAQUETTE_PRICES = itsPriceAlone(
  ["4,94\u00a0€", "4,94"],
  ["20 nov. 2026", "20 nov."],
  [20_777, 494],
);
const notPreferred = { isPreferred: false };
const preferred = { isPreferred: true };

test("CPT-06.7 AC2: the preferred offer is selected, and the other shows its unit price and its difference in percent, as in the mockup", async ({
  page,
}) => {
  await openTheArticle(page, "default", OF_THE_MOCKUP);

  await expect(page.getByRole("heading", { level: 2, name: /^Offres/u })).toBeVisible();
  await expect(offerLines(page)).toHaveCount(2);
  const [preferred, other] = [offerLines(page).nth(0), offerLines(page).nth(1)];
  await expect(preferred).toContainText("Laiterie exemple");
  await expect(preferred).toContainText("Plaque de 1 kg à 9,40 €");
  await expect(preferred).toContainText("Retenue");
  await expect(preferred).toHaveAttribute("data-selected", "");
  await expect(other).toContainText("Grossiste exemple");
  expect(await descriptionOf(page, 1)).toBe(
    "Carton de 10 kg à 89,00\u00a0€\n0,50\u00a0€ de moins par kg (5,3\u00a0%)",
  );
  await expect(other).not.toContainText("Retenue");
  await expect(other).not.toHaveAttribute("data-selected");
  await expect(
    other.getByRole("button", { name: "Retenir l'offre Grossiste exemple, carton de 10 kg" }),
  ).toBeVisible();
  await keepScreen(page);
});

test("CPT-06.7 AC2: an offer dearer than the preferred one says how much more, and one without a unit price says why", async ({
  page,
}) => {
  const dearer = aShownOffer()
    .withId("00000000-0000-4000-8000-0000000007b3")
    .from("Crémerie exemple")
    .inAPack("500 g", "500 g")
    .pricedAt("4,94\u00a0€")
    .unitPricedAt("9,88\u00a0€ / kg", "20 nov. 2026")
    .differing(more("5,1", "0,48\u00a0€"))
    .notPreferred()
    .build();
  const unpriced = aShownOffer()
    .withId("00000000-0000-4000-8000-0000000007b4")
    .from("Épicerie exemple")
    .inAPack("bloc de 2 kg", "Bloc de 2 kg")
    .withoutAPrice()
    .notPreferred()
    .build();
  const inPieces = aShownOffer()
    .withId("00000000-0000-4000-8000-0000000007b5")
    .from("Primeur exemple")
    .inAPack("lot de 20 pièces", "Lot de 20 pièces")
    .pricedAt("15,00\u00a0€")
    .notPriced("missing_piece_weight")
    .notPreferred()
    .build();
  await openTheArticle(page, "differences", {
    ...OF_THE_MOCKUP,
    offers: [DAIRY, dearer, unpriced, inPieces],
  });

  await expect(offerLines(page).nth(1)).toContainText("500 g à 4,94 €");
  await expect(offerLines(page).nth(1)).toContainText("0,48 € de plus par kg (5,1 %)");
  await expect(offerLines(page).nth(2)).toContainText("Bloc de 2 kg");
  await expect(offerLines(page).nth(2)).toContainText("Aucun prix");
  await expect(offerLines(page).nth(3)).toContainText("Lot de 20 pièces à 15,00 €");
  await expect(offerLines(page).nth(3)).toContainText("Poids d'une pièce manquant");
  await expect(offerLines(page).nth(3)).not.toContainText("%");
});

test("CPT-06.7 AC2: the difference in percent keeps a space that never breaks before its sign, and one that rounds to nothing reads as the same price", async ({
  page,
}) => {
  const atAThousand = aShownOffer()
    .pricedAt("1\u202f000,00\u00a0€")
    .unitPricedAt("1\u202f000,00\u00a0€ / kg", "12 nov. 2026");
  const aCentMore = aShownOffer()
    .withId("00000000-0000-4000-8000-0000000007b3")
    .from("Crémerie exemple")
    .pricedAt("1\u202f000,01\u00a0€")
    .unitPricedAt("1\u202f000,01\u00a0€ / kg", "20 nov. 2026")
    .differing(same())
    .notPreferred()
    .build();
  await openTheArticle(page, "same-price", {
    article: BUTTER,
    offers: [
      atAThousand.build(),
      aCentMore,
      wholesaler().differing(less("99,1", "9,31\u00a0€")).build(),
    ],
    prices: itsPriceAlone(
      ["1\u202f000,00\u00a0€", "1\u202f000,00"],
      ["12 nov. 2026", "12 nov."],
      [20_769, 100_000],
    ),
  });

  expect(await descriptionOf(page, 1)).toBe("Plaque de 1 kg à 1\u202f000,01\u00a0€\nAu même prix");
  expect(await descriptionOf(page, 2)).toBe(
    "Carton de 10 kg à 89,00\u00a0€\n9,31\u00a0€ de moins par kg (99,1\u00a0%)",
  );
});

test("CPT-06.7 AC2: when the preferred offer costs nothing, the other offers show no difference in percent", async ({
  page,
}) => {
  const free = aShownOffer()
    .pricedAt("0,00\u00a0€")
    .unitPricedAt("0,00\u00a0€ / kg", "12 nov. 2026")
    .build();
  // The core answers no difference to a preferred offer that costs nothing.
  await openTheArticle(page, "free", {
    article: BUTTER,
    offers: [free, wholesaler().build()],
    prices: itsPriceAlone(["0,00\u00a0€", "0,00"], ["12 nov. 2026", "12 nov."], [20_769, 0]),
  });

  expect(await descriptionOf(page, 1)).toBe("Carton de 10 kg à 89,00\u00a0€");
});

// In the order the core answers them, the order of their names in French.
const SUPPLIERS = [
  aSupplier().withId("00000000-0000-4000-8000-0000000007f3").named("Épicerie exemple").build(),
  aSupplier().withId(WHOLESALER.supplier.id).build(),
  aSupplier().withId(DAIRY.supplier.id).named("Laiterie exemple").build(),
];

/** Answers the list of the suppliers, from now on. */
const listingTheSuppliers = (page: Page) =>
  answerCommand(page, {
    command: "listSuppliers",
    arguments: [],
    answer: { suppliers: SUPPLIERS, countShown: "3 fournisseurs" },
  });
const supplierSelect = (page: Page) => page.getByRole("combobox", { name: "Fournisseur" });
const packSize = (page: Page) => page.getByRole("textbox", { name: "Format", exact: true });

/** The menu + under the offers, which holds "Ajouter une offre" and "Ajouter une variante". */
const additionsOf = (page: Page) => page.getByRole("button", { name: "Ajouter", exact: true });

/** Opens the form of a new offer from the menu + under the offers. */
async function openTheOfferAddition(page: Page): Promise<void> {
  await additionsOf(page).click();
  await page.getByRole("menuitem", { name: "Ajouter une offre" }).click();
}

test("CPT-06.7 AC3: an offer added with a supplier, a pack and its name shows as a line", async ({
  page,
}) => {
  await openTheArticle(page, "addition", { ...OF_THE_MOCKUP, offers: [DAIRY] });
  listingTheSuppliers(page);
  const { unitPrice: _, ...added } = WHOLESALER_HELD;
  const sent = answerCommand(page, {
    command: "addOffer",
    arguments: [
      BUTTER.id,
      {
        supplierId: WHOLESALER.supplier.id,
        packSize: { value: "10", unit: "kilogram" },
        packName: " carton ",
      },
    ],
    answer: added,
  });
  const readAgain = answerTheArticle(page, OF_THE_MOCKUP);

  await openTheOfferAddition(page);
  await expect(supplierSelect(page)).toBeFocused();
  await supplierSelect(page).click();
  // The suppliers in the order the core answers them.
  await expect(page.getByRole("option")).toHaveText([
    "Épicerie exemple",
    "Grossiste exemple",
    "Laiterie exemple",
  ]);
  await page.getByRole("option", { name: "Grossiste exemple" }).click();
  await packSize(page).fill("10");
  // The pack is in kilograms unless said otherwise: the unit an article in grams is priced in.
  await expect(page.getByRole("combobox", { name: "Unité du format" })).toHaveText("kg");
  await page.getByRole("textbox", { name: "Contenant", exact: true }).fill(" carton ");
  await keepScreen(page);
  await page.getByRole("button", { name: "Ajouter l'offre" }).click();

  await expect(offerLines(page)).toHaveCount(2);
  await expect(offerLines(page).nth(1)).toContainText("0,50 € de moins par kg (5,3 %)");
  await expect(packSize(page)).toHaveCount(0);
  // The focus back on the menu + that opened the form.
  await expect(additionsOf(page)).toBeFocused();
  await expect(said(page)).toHaveText("L'offre Grossiste exemple, carton de 10 kg est ajoutée.");
  expect(sent).toHaveLength(1);
  expect(readAgain).toHaveLength(1);
});

/** Answers the addition of the carton of the wholesaler to the butter, from now on. */
function addingTheCarton(page: Page) {
  const { unitPrice: _, ...added } = WHOLESALER_HELD;
  return answerCommand(page, {
    command: "addOffer",
    arguments: [
      BUTTER.id,
      {
        supplierId: WHOLESALER.supplier.id,
        packSize: { value: "10", unit: "kilogram" },
        packName: "carton",
      },
    ],
    answer: added,
  });
}

/** Adds the carton of the wholesaler with the form. */
async function addTheCarton(page: Page): Promise<void> {
  await openTheOfferAddition(page);
  await supplierSelect(page).click();
  await page.getByRole("option", { name: "Grossiste exemple" }).click();
  await packSize(page).fill("10");
  await page.getByRole("textbox", { name: "Contenant", exact: true }).fill("carton");
  await page.getByRole("button", { name: "Ajouter l'offre" }).click();
}

test("CPT-23.5: an offer added is said by its supplier when the offers cannot be read again after it, so that it is not added twice", async ({
  page,
}) => {
  await openTheArticle(page, "addition-unread", { ...OF_THE_MOCKUP, offers: [DAIRY] });
  listingTheSuppliers(page);
  const sent = addingTheCarton(page);
  failCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER.id],
    refusal: { kind: "database", message: MESSAGE },
  });

  await addTheCarton(page);

  await expect(said(page)).toHaveText("L'offre de Grossiste exemple est ajoutée.");
  await expect(
    page.getByText("Les offres n'ont pas pu être relues. Recharge la page."),
  ).toBeVisible();
  expect(sent).toHaveLength(1);
});

test("CPT-23.5: an offer added is said by its supplier when a choice made meanwhile supersedes the read after it", async ({
  page,
}) => {
  const third = plaquette().build();
  await openTheArticle(page, "addition-superseded", {
    ...OF_THE_MOCKUP,
    offers: [DAIRY, plaquette().differing(more("5,1", "0,48\u00a0€")).build()],
  });
  listingTheSuppliers(page);
  addingTheCarton(page);
  const readAfterTheAddition = answerCommandOnceReleased(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER.id],
    answer: {
      offers: [DAIRY, WHOLESALER, plaquette().differing(more("5,1", "0,48\u00a0€")).build()],
      variants: [],
      canBeCompared: true,
      todayShown: "30 nov. 2026",
    },
  });

  await addTheCarton(page);
  await expect.poll(() => readAfterTheAddition.received.length).toBe(1);
  answerCommand(page, {
    command: "choosePreferredOffer",
    arguments: [BUTTER.id, { offerId: third.id }],
    answer: {
      offers: [
        { ...PLAQUETTE_HELD, ...preferred },
        { ...DAIRY_HELD, ...notPreferred },
        WHOLESALER_HELD,
      ],
    },
  });
  answerTheArticle(page, {
    article: BUTTER,
    offers: [
      { ...third, ...preferred },
      { ...DAIRY, ...notPreferred, difference: less("4,9", "0,46\u00a0€") },
      wholesaler().differing(less("9,9", "0,93\u00a0€")).build(),
    ],
    prices: PLAQUETTE_PRICES,
  });
  await page
    .getByRole("button", { name: "Retenir l'offre Crémerie exemple, plaquette de 500 g" })
    .click();
  await expect(said(page)).toHaveText("L'offre Crémerie exemple, plaquette de 500 g est retenue.");
  readAfterTheAddition.release();
  await readAfterTheAddition.handedBack();

  await expect(said(page)).toHaveText("L'offre de Grossiste exemple est ajoutée.");
  // The read the choice superseded is not shown: the offers are those read after the choice.
  await expect(offerLines(page).nth(0)).toContainText("Crémerie exemple");
  await expect(offerLines(page)).toHaveCount(3);
});

test("CPT-06.7 AC3: an offer without a supplier is said beside its choice, and nothing is sent", async ({
  page,
}) => {
  await openTheArticle(page, "addition-refused", OF_THE_MOCKUP);
  listingTheSuppliers(page);

  await openTheOfferAddition(page);
  await packSize(page).fill("0");
  await page.getByRole("button", { name: "Ajouter l'offre" }).click();

  await expect(supplierSelect(page)).toHaveAccessibleDescription(
    "Choisis le fournisseur de l'offre.",
  );
  // The size is the core's to judge, once a supplier is chosen.
  await expect(packSize(page)).toHaveAccessibleDescription("");
  await expect(supplierSelect(page)).toBeFocused();
  expect(commandsCalledBy(page)).not.toContain("add_offer");
  await keepScreen(page);
});

test("CPT-23.6: a pack size left empty is sent as typed, and the core's refusal said as missing", async ({
  page,
}) => {
  await openTheArticle(page, "addition-size-missing", OF_THE_MOCKUP);
  listingTheSuppliers(page);
  const refused = failCommand(page, {
    command: "addOffer",
    arguments: [
      BUTTER.id,
      {
        supplierId: WHOLESALER.supplier.id,
        packSize: { value: "", unit: "kilogram" },
        packName: "",
      },
    ],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "packSize.value", reason: "empty" },
    },
  });

  await openTheOfferAddition(page);
  await supplierSelect(page).click();
  await page.getByRole("option", { name: "Grossiste exemple" }).click();
  await page.getByRole("button", { name: "Ajouter l'offre" }).click();

  await expect(packSize(page)).toHaveAccessibleDescription("Écris le format, comme 10 ou 2,5.");
  await expect(packSize(page)).toBeFocused();
  expect(refused).toHaveLength(1);
});

test("CPT-06.7 AC3 and CPT-23.6 AC4: a pack size the core refuses as no number above zero is said beside it and takes the focus", async ({
  page,
}) => {
  await openTheArticle(page, "addition-size-refused", OF_THE_MOCKUP);
  listingTheSuppliers(page);
  const refused = failCommand(page, {
    command: "addOffer",
    arguments: [
      BUTTER.id,
      {
        supplierId: WHOLESALER.supplier.id,
        packSize: { value: "0", unit: "kilogram" },
        packName: "",
      },
    ],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "packSize", reason: "not_above_zero" },
    },
  });

  await openTheOfferAddition(page);
  await supplierSelect(page).click();
  await page.getByRole("option", { name: "Grossiste exemple" }).click();
  await packSize(page).fill("0");
  await page.getByRole("button", { name: "Ajouter l'offre" }).click();

  await expect(packSize(page)).toHaveAccessibleDescription(
    "Écris un format plus grand que zéro, comme 10 ou 2,5.",
  );
  await expect(packSize(page)).toBeFocused();
  await expect(supplierSelect(page)).toHaveAccessibleDescription("");
  expect(refused).toHaveLength(1);
});

// The first price of a new offer (decisions.md, 2026-12-18): today as the core writes it, the
// day of the offers answered.
const priceOfTheOffer = (page: Page) => page.getByRole("textbox", { name: "Prix HT", exact: true });
const dayOfThePrice = (page: Page) => page.getByRole("textbox", { name: "Depuis le", exact: true });

/** The carton of the wholesaler at 89,00 € as the form sends it, from the day given. */
const theCartonAt = (amount: string, date: string): OfferAddition => ({
  supplierId: WHOLESALER.supplier.id,
  packSize: { value: "10", unit: "kilogram" },
  packName: "carton",
  price: { date, amount },
});

/** Types the carton of the wholesaler and its price in "Nouvelle offre". */
async function typeTheCartonAt(page: Page, amount: string): Promise<void> {
  await openTheOfferAddition(page);
  await supplierSelect(page).click();
  await page.getByRole("option", { name: "Grossiste exemple" }).click();
  await packSize(page).fill("10");
  await page.getByRole("textbox", { name: "Contenant", exact: true }).fill("carton");
  await priceOfTheOffer(page).fill(amount);
}

test("Acceptance 0.2.0: Nouvelle offre adds the offer with its first price, from today unless another day is typed, in one call", async ({
  page,
}) => {
  await openTheArticle(page, "addition-priced", { ...OF_THE_MOCKUP, offers: [DAIRY] });
  listingTheSuppliers(page);
  const { unitPrice: _, ...added } = WHOLESALER_HELD;
  const sent = answerCommand(page, {
    command: "addOffer",
    arguments: [BUTTER.id, theCartonAt("89,00", "30 nov. 2026")],
    answer: added,
  });
  const readAgain = answerTheArticle(page, OF_THE_MOCKUP);

  await typeTheCartonAt(page, "89,00");
  // "Prix HT" and "Depuis le", optional, after the pack; the day is today until another is typed.
  await expect(priceOfTheOffer(page)).toHaveValue("89,00");
  await expect(dayOfThePrice(page)).toHaveValue("30 nov. 2026");
  await expect(priceOfTheOffer(page)).not.toHaveAttribute("required");
  await expect(dayOfThePrice(page)).not.toHaveAttribute("required");
  await keepScreen(page);
  await page.getByRole("button", { name: "Ajouter l'offre" }).click();

  await expect(offerLines(page)).toHaveCount(2);
  await expect(said(page)).toHaveText("L'offre Grossiste exemple, carton de 10 kg est ajoutée.");
  expect(sent).toHaveLength(1);
  expect(readAgain).toHaveLength(1);
});

test("Acceptance 0.2.0: an offer whose price is refused is not added, the refusal said on the price or on its day, which takes the focus", async ({
  page,
}) => {
  await openTheArticle(page, "addition-price-refused", OF_THE_MOCKUP);
  listingTheSuppliers(page);
  const amountRefused = failCommand(page, {
    command: "addOffer",
    arguments: [BUTTER.id, theCartonAt("-1", "30 nov. 2026")],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "amount", reason: "below_zero" },
    },
  });
  const dayRefused = failCommand(page, {
    command: "addOffer",
    arguments: [BUTTER.id, theCartonAt("89,00", "demain")],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "date", reason: "not_a_day" },
    },
  });

  await typeTheCartonAt(page, "-1");
  await page.getByRole("button", { name: "Ajouter l'offre" }).click();
  await expect(priceOfTheOffer(page)).toHaveAccessibleDescription(
    "Écris un montant de zéro ou plus, avec une virgule avant les centimes, comme 9,40.",
  );
  await expect(priceOfTheOffer(page)).toBeFocused();
  await keepScreen(page);
  await priceOfTheOffer(page).fill("89,00");
  await dayOfThePrice(page).fill("demain");
  await page.getByRole("button", { name: "Ajouter l'offre" }).click();

  await expect(dayOfThePrice(page)).toHaveAccessibleDescription(
    "Écris le jour comme 30 nov. 2026, 30/11/2026 ou 30/11.",
  );
  await expect(dayOfThePrice(page)).toBeFocused();
  await expect(priceOfTheOffer(page)).toHaveAccessibleDescription("");
  // Nothing added: the two offers, and the form still open under them.
  await expect(offerLines(page)).toHaveCount(3);
  await expect(offerLines(page).last()).toContainText("Nouvelle offre");
  expect(amountRefused).toHaveLength(1);
  expect(dayRefused).toHaveLength(1);
});

test("CPT-06.7 AC3: when another offer is made the preferred one, the selection moves to it and the offers are read again with their unit prices", async ({
  page,
}) => {
  const third = plaquette().build();
  const reads = await openTheArticle(page, "choice", {
    ...OF_THE_MOCKUP,
    offers: [DAIRY, WHOLESALER, plaquette().differing(more("5,1", "0,48\u00a0€")).build()],
  });
  const chosen = answerCommand(page, {
    command: "choosePreferredOffer",
    arguments: [BUTTER.id, { offerId: third.id }],
    answer: {
      offers: [
        { ...PLAQUETTE_HELD, ...preferred },
        { ...DAIRY_HELD, ...notPreferred },
        WHOLESALER_HELD,
      ],
    },
  });
  const readAgain = answerTheArticle(page, {
    article: BUTTER,
    offers: [
      { ...third, ...preferred },
      { ...DAIRY, ...notPreferred, difference: less("4,9", "0,46\u00a0€") },
      wholesaler().differing(less("9,9", "0,93\u00a0€")).build(),
    ],
    prices: PLAQUETTE_PRICES,
  });

  await page
    .getByRole("button", { name: "Retenir l'offre Crémerie exemple, plaquette de 500 g" })
    .click();

  await expect(offerLines(page).nth(0)).toContainText("Crémerie exemple");
  await expect(offerLines(page).nth(0)).toContainText("Retenue");
  await expect(offerLines(page).nth(0)).toHaveAttribute("data-selected", "");
  await expect(offerLines(page).nth(0)).toBeFocused();
  await expect(offerLines(page).nth(1)).toContainText("Laiterie exemple");
  await expect(offerLines(page).nth(1)).not.toHaveAttribute("data-selected");
  await expect(offerLines(page).nth(1)).toContainText("0,46 € de moins par kg (4,9 %)");
  await expect(said(page)).toHaveText("L'offre Crémerie exemple, plaquette de 500 g est retenue.");
  expect(chosen).toHaveLength(1);
  expect(reads).toHaveLength(1);
  expect(readAgain).toHaveLength(1);
  await keepScreen(page);
});

test("CPT-06.7 AC3: of two choices made one after the other, a read of the offers that answers after a later one is ignored", async ({
  page,
}) => {
  const third = plaquette().build();
  await openTheArticle(page, "choices", { ...OF_THE_MOCKUP, offers: [DAIRY, WHOLESALER, third] });
  // As the core answers each choice, and the offers it reads again after it.
  const wholesalerChosen = [
    { ...wholesaler().build(), ...preferred },
    { ...DAIRY, ...notPreferred, difference: more("5,6", "0,53\u00a0€") },
    plaquette().differing(more("11,0", "1,03\u00a0€")).build(),
  ];
  const thirdChosen = [
    { ...third, ...preferred },
    { ...DAIRY, ...notPreferred, difference: less("4,9", "0,46\u00a0€") },
    wholesaler().differing(less("9,9", "0,93\u00a0€")).build(),
  ];
  for (const [chosen, offers] of [
    [
      WHOLESALER_HELD,
      [{ ...WHOLESALER_HELD, ...preferred }, { ...DAIRY_HELD, ...notPreferred }, PLAQUETTE_HELD],
    ],
    [
      PLAQUETTE_HELD,
      [{ ...PLAQUETTE_HELD, ...preferred }, { ...DAIRY_HELD, ...notPreferred }, WHOLESALER_HELD],
    ],
  ] as const) {
    answerCommand(page, {
      command: "choosePreferredOffer",
      arguments: [BUTTER.id, { offerId: chosen.id }],
      answer: { offers: [...offers] },
    });
    // The panel of the prices reads those of the offer the page shows as the preferred one.
    answerCommand(page, {
      command: "listPurchasePricesOfOffer",
      arguments: [chosen.id],
      answer: thePricesOfAnOffer().none().build(),
    });
  }
  const firstRead = answerCommandOnceReleased(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER.id],
    answer: {
      offers: wholesalerChosen,
      variants: [],
      canBeCompared: true,
      todayShown: "30 nov. 2026",
    },
  });

  await page
    .getByRole("button", { name: "Retenir l'offre Grossiste exemple, carton de 10 kg" })
    .click();
  await expect.poll(() => firstRead.received.length).toBe(1);
  answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER.id],
    answer: { offers: thirdChosen, variants: [], canBeCompared: true, todayShown: "30 nov. 2026" },
  });
  await page
    .getByRole("button", { name: "Retenir l'offre Crémerie exemple, plaquette de 500 g" })
    .click();
  await expect(offerLines(page).nth(0)).toContainText("Crémerie exemple");
  firstRead.release();
  await firstRead.handedBack();
  // A frame for the page to do what it would of the answer.
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));

  await expect(offerLines(page).nth(0)).toContainText("Crémerie exemple");
  await expect(offerLines(page).nth(0)).toContainText("Retenue");
  await expect(said(page)).toHaveText("L'offre Crémerie exemple, plaquette de 500 g est retenue.");
});

const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });

test("rc5 entry 30: an offer deleted from its menu leaves at once behind the banner, without a question, deleted by the core at once; Annuler has the core bring it back from the journal, the focus on it", async ({
  page,
}) => {
  await openTheArticle(page, "offer-deletion-cancelled", OF_THE_MOCKUP);
  const deleted = answerCommand(page, {
    command: "deleteOffer",
    arguments: [WHOLESALER.id],
    answer: null,
  });
  answerTheArticle(page, { ...OF_THE_MOCKUP, offers: [DAIRY] });
  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "offer", id: WHOLESALER.id }],
    answer: null,
  });

  await deleteTheOffer(page, "Grossiste exemple, carton de 10 kg");

  await expect(page.getByRole("alertdialog")).toHaveCount(0);
  await expect(banner(page)).toContainText("Offre supprimée : Grossiste exemple, carton de 10 kg.");
  await expect(offerLines(page)).toHaveCount(1);
  await expect.poll(() => deleted.length).toBe(1);
  await keepScreen(page);

  const readAgain = answerTheArticle(page, OF_THE_MOCKUP);
  await page.getByRole("button", { name: "Annuler", exact: true }).focus();
  await page.keyboard.press("Enter");
  await expect(offerLines(page)).toHaveCount(2);
  await expect(offerLines(page).filter({ hasText: "Grossiste exemple" })).toBeFocused();
  expect(undone).toHaveLength(1);
  expect(readAgain.length).toBeGreaterThan(0);
});

test("rc5 entry 30: an undo the core refuses leaves the offer deleted and says why where the banner was", async ({
  page,
}) => {
  await openTheArticle(page, "offer-undo-refused", OF_THE_MOCKUP);
  answerCommand(page, { command: "deleteOffer", arguments: [WHOLESALER.id], answer: null });
  answerTheArticle(page, { ...OF_THE_MOCKUP, offers: [DAIRY] });
  failCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "offer", id: WHOLESALER.id }],
    refusal: {
      kind: "deletion_not_undone",
      message: MESSAGE,
      data: { reason: "gone", said: "Ce dont il dépend a été supprimé depuis." },
    },
  });

  await deleteTheOffer(page, "Grossiste exemple, carton de 10 kg");
  await page.getByRole("button", { name: "Annuler", exact: true }).click();

  await expect(page.getByRole("alert").filter({ hasText: "annulée" })).toHaveText(
    "La suppression n'a pas été annulée. Ce dont il dépend a été supprimé depuis.",
  );
  await expect(offerLines(page)).toHaveCount(1);
});

test("CPT-06.7 AC4, rc5 entry 30: an offer that is not the preferred one is deleted at once, the offers read again, and the banner closed sends nothing more", async ({
  page,
}) => {
  await openTheArticle(page, "offer-deletion", OF_THE_MOCKUP);
  const deleted = answerCommand(page, {
    command: "deleteOffer",
    arguments: [WHOLESALER.id],
    answer: null,
  });
  const readAgain = answerTheArticle(page, { ...OF_THE_MOCKUP, offers: [DAIRY] });

  await deleteTheOffer(page, "Grossiste exemple, carton de 10 kg");

  await expect.poll(() => deleted.length).toBe(1);
  await expect.poll(() => readAgain.length).toBe(1);
  await expect(offerLines(page)).toHaveCount(1);
  await expect(offerLines(page)).toContainText(["Laiterie exemple"]);
  await page.getByRole("button", { name: "Fermer", exact: true }).click();
  await expect(banner(page)).toHaveCount(0);
  expect(deleted).toHaveLength(1);
  expect(commandsCalledBy(page)).not.toContain("undo_deletion");
});

test("CPT-06.7 AC4, rc5 entry 30: the deletion of the preferred offer of an article with other offers is refused at once, the offer back, its banner closed and the reason said", async ({
  page,
}) => {
  await openTheArticle(page, "offer-preferred", OF_THE_MOCKUP);
  failCommand(page, {
    command: "deleteOffer",
    arguments: [DAIRY.id],
    refusal: { kind: "offer_is_preferred", message: MESSAGE },
  });

  await deleteTheOffer(page, "Laiterie exemple, plaque de 1 kg");

  await expect(page.getByRole("alert").filter({ hasText: "n'a pas été supprimée" })).toHaveText(
    "L'offre Laiterie exemple, plaque de 1 kg n'a pas été supprimée. L'offre retenue ne peut pas être supprimée tant que l'article a d'autres offres : retiens-en d'abord une autre.",
  );
  await expect(offerLines(page)).toHaveCount(2);
  await keepScreen(page);
});

test("Recette rc.5 A: the deletion of an offer a recipe is costed at is refused at once, the offer back and the recipes said", async ({
  page,
}) => {
  await openTheArticle(page, "offer-pinned", OF_THE_MOCKUP);
  failCommand(page, {
    command: "deleteOffer",
    arguments: [WHOLESALER.id],
    refusal: {
      kind: "offer_in_use",
      message: MESSAGE,
      data: {
        uses: [
          { kind: "recipe", id: "00000000-0000-4000-8000-0000000007a1", name: "Tarte exemple" },
        ],
        usesShown: "la recette «\u202fTarte exemple\u202f»",
      },
    },
  });

  await deleteTheOffer(page, "Grossiste exemple, carton de 10 kg");

  await expect(banner(page)).toHaveCount(0);
  await expect(page.getByRole("alert").filter({ hasText: "n'a pas été supprimée" })).toHaveText(
    "L'offre Grossiste exemple, carton de 10 kg n'a pas été supprimée. Cette offre ne peut pas être supprimée tant qu'une recette est calculée à son prix : la recette «\u202fTarte exemple\u202f».",
  );
  await expect(offerLines(page)).toHaveCount(2);
});

test("Recette rc.5 B: the name of a supplier is on one line with Retenir and the menu of its offer, what the offer says below on the whole width of its card", async ({
  page,
}) => {
  await openTheArticle(page, "offer-name-whole", OF_THE_MOCKUP);

  const line = offerLines(page).nth(1);
  const name = line.locator(".offer-card-name");
  await expect(name).toHaveText("Grossiste exemple");
  const nameBox = await name.boundingBox();
  const lineHeight = await name.evaluate((element) =>
    Number.parseFloat(getComputedStyle(element).lineHeight),
  );
  expect(nameBox?.height).toBeLessThanOrEqual(lineHeight);
  const choose = await line.getByRole("button", { name: /^Retenir/u }).boundingBox();
  const menu = await line.getByRole("button", { name: /^Autres actions/u }).boundingBox();
  const pack = await line.locator(".offer-card-pack").boundingBox();
  const card = await line.boundingBox();
  expect(choose?.y).toBeLessThan((nameBox?.y ?? 0) + (nameBox?.height ?? 0));
  expect(menu?.x).toBeGreaterThan(choose?.x ?? 0);
  expect(pack?.y).toBeGreaterThanOrEqual((nameBox?.y ?? 0) + (nameBox?.height ?? 0));
  // The width of the card within its padding of 16 on each side.
  expect(pack?.width).toBeGreaterThanOrEqual((card?.width ?? 0) - 2 * 16 - 8);
});

test("Recette rc.5, entry 27: Sert dans shows each recipe as a row, its icon in the hue of its category, its category and the quantity of the article under its name, the whole row its link", async ({
  page,
}) => {
  const tarts = aCategory().build();
  const tart = aRecipe()
    .withId("00000000-0000-4000-8000-00000000b000")
    .named("Tartelette citron meringuée")
    .inCategory(tarts)
    .withIngredient(BUTTER, ["120", "gram", "g"])
    .build();
  const dough = aRecipe()
    .withId("00000000-0000-4000-8000-00000000b010")
    .named("Pâte sucrée")
    .withIngredient(BUTTER, ["0,25", "kilogram", "kg"])
    .build();
  await openTheArticle(page, "uses-rows", {
    article: BUTTER,
    uses: {
      uses: [
        { kind: "recipe", id: tart.id, name: tart.name },
        { kind: "recipe", id: dough.id, name: dough.name },
      ],
      recipesShown: "2 recettes",
      offersShown: "0 offre",
    },
    recipesUsing: [tart, dough],
    categories: [tarts],
  });

  const uses = page.getByRole("region", { name: /^Sert dans/u });
  const rows = uses.getByRole("listitem");
  await expect(rows).toHaveCount(2);
  await expect(rows.nth(0)).toContainText("Tartes et flans, 120\u00a0g");
  await expect(rows.nth(1)).toContainText("Sans catégorie, 0,25\u00a0kg");
  await expect(rows.nth(0).locator(".ui-badge")).toHaveAttribute("data-colour", "gold");
  await expect(rows.nth(1).locator(".ui-badge")).toHaveAttribute("data-colour", "grey");
  await expect(uses.getByRole("link", { name: "Tartelette citron meringuée" })).toHaveAttribute(
    "href",
    `/recettes/${tart.id}`,
  );
  // The chevron, at the end of the row, is under its link.
  const box = await rows.nth(0).boundingBox();
  const under = await page.evaluate(
    ([x, y]) => document.elementFromPoint(x ?? 0, y ?? 0)?.closest("a")?.textContent ?? "",
    [(box?.x ?? 0) + (box?.width ?? 0) - 8, (box?.y ?? 0) + (box?.height ?? 0) / 2],
  );
  expect(under).toBe("Tartelette citron meringuée");
  await keepScreen(page);
});

// The states of an article on the screen of the mockup (Prune A, CPT-25.21): its fifteen
// articles, the butter selected with its two offers, its three prices and its six recipes.

/** Opens Articles at the butter of the mockup, as its screenshots take it. */
async function openTheButterOfTheMockup(page: Page, state: string): Promise<void> {
  listing(page, ARTICLES_OF_THE_MOCKUP, MOCKUP_COUNTS);
  listingTheSuppliersOfTheMockup(page);
  await openTheArticles(page, state, BUTTER_ROW);
}

const menuButton = (page: Page) =>
  page.getByRole("button", { name: "Autres actions", exact: true });
const deleteEntry = (page: Page) => page.getByRole("menuitem", { name: "Supprimer l'article" });
const rowsOfTheTable = (page: Page) =>
  page.getByRole("table", { name: "Articles" }).locator("tbody tr td:first-child b");

test("CPT-25.21 AC1: the conversions open from the tag En grammes in a popover, each weight with its unit, as in the mockup", async ({
  page,
}) => {
  await openTheButterOfTheMockup(page, "conversions");

  await chip(page, "En grammes").click();
  const conversions = page.getByRole("dialog", { name: "Conversions de l'article" });
  await expect(conversions.getByText("Conversions de l'article")).toBeVisible();
  // "Se dose en" comes first (CPT-6): the focus goes to the unit the article is dosed in.
  await expect(conversions.getByRole("radio", { name: "Grammes", exact: true })).toBeFocused();
  await expect(
    page.getByRole("textbox", { name: "Poids d'un litre", exact: true }),
  ).toHaveAttribute("placeholder", "facultatif");
  await pieceWeight(page).fill("250");
  await expect(conversions.getByRole("radio")).toHaveText([
    "Grammes",
    "Pièces",
    "Litres",
    "g",
    "kg",
    "g",
    "kg",
  ]);
  await expect(conversions.getByRole("button")).toHaveText(["Annuler", "Enregistrer"]);
  await keepScreen(page);

  // "Annuler" closes it, and sends nothing.
  await conversions.getByRole("button", { name: "Annuler" }).click();
  await expect(conversions).toHaveCount(0);
  await expect(chip(page, "En grammes")).toBeFocused();
  expect(commandsCalledBy(page)).not.toContain("change_article");
});

test("CPT-25.21 AC1: an offer is added in the last row of the offers, as in the mockup", async ({
  page,
}) => {
  await openTheButterOfTheMockup(page, "offer");

  await openTheOfferAddition(page);
  const form = page.getByRole("form", { name: "Nouvelle offre" });
  await expect(offerLines(page).last()).toContainText("Nouvelle offre");
  await expect(supplierSelect(page)).toBeFocused();
  await supplierSelect(page).click();
  await page.getByRole("option", { name: "Primeur exemple" }).click();
  await packSize(page).fill("250");
  await form.getByRole("combobox", { name: "Unité du format" }).click();
  await page.getByRole("option", { name: "g", exact: true }).click();
  // "Format" over the size and its unit, "Contenant" with what it may be in its field.
  const format = form.getByRole("group", { name: "Format" });
  await expect(format.getByRole("textbox", { name: "Format", exact: true })).toHaveValue("250");
  await expect(format.getByRole("combobox", { name: "Unité du format" })).toHaveText("g");
  const container = form.getByRole("textbox", { name: "Contenant", exact: true });
  await expect(container).toHaveAttribute("placeholder", "sachet, plaque, carton");
  await container.fill("plaquette");
  await expect(form.getByText("Comme plaque, sac ou carton.")).toHaveCount(0);
  await expect(form.getByRole("combobox")).toHaveText(["Primeur exemple", "g"]);
  await expect(form.getByRole("button")).toHaveText(["Annuler", "Ajouter l'offre"]);
  await keepScreen(page);
});

test("CPT-25.21 AC3, CPT-9: an article recipes use is kept, and a sheet says what to do and names them as tags side by side, each a link; nothing is deleted", async ({
  page,
}) => {
  await openTheButterOfTheMockup(page, "deletion-refused");

  await menuButton(page).click();
  await deleteEntry(page).click();

  const sheet = page.getByRole("alertdialog", {
    name: "Beurre doux 82 % ne peut pas être supprimé",
  });
  await expect(sheet).toHaveAccessibleDescription(
    "Ces 6 recettes l'utilisent. Retire-le de ces recettes, ou remplace-le, puis supprime-le.",
  );
  await expect(sheet.getByRole("listitem")).toHaveCount(RECIPES_OF_THE_BUTTER.length);
  await expect(sheet.getByRole("link")).toHaveText(RECIPES_OF_THE_BUTTER);
  await expect(sheet.getByRole("link").first()).toHaveAttribute(
    "href",
    "/recettes/00000000-0000-4000-8000-00000000b000",
  );
  // Side by side: the second tag on the line of the first, not under it.
  const first = await sheet.getByRole("link").nth(0).boundingBox();
  const second = await sheet.getByRole("link").nth(1).boundingBox();
  expect(second?.y).toBe(first?.y);
  expect(second?.x ?? 0).toBeGreaterThan((first?.x ?? 0) + (first?.width ?? 0));
  await expect(sheet.getByRole("button", { name: "OK" })).toBeFocused();
  await keepScreen(page);

  await sheet.getByRole("button", { name: "OK" }).click();
  await expect(sheet).toHaveCount(0);
  await expect(menuButton(page)).toBeFocused();
  expect(commandsCalledBy(page)).not.toContain("delete_article");
  await expect(page).toHaveURL(new RegExp(`/achats/articles/${BUTTER.id}$`, "u"));
});

test("CPT-10: an article with offers and no recipe is deleted with them once a sheet asked it, saying they go too; Annuler in the sheet sends nothing, the banner's brings everything back", async ({
  page,
}) => {
  await openTheButterOfTheMockup(page, "deletion-asked");
  await rowsOfTheTable(page).getByText("Citron vert", { exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`/achats/articles/${LIME.id}$`, "u"));
  answerCommand(page, {
    command: "readArticleUses",
    arguments: [LIME.id],
    answer: {
      uses: [
        { kind: "offer", id: DAIRY.id, name: "Laiterie exemple" },
        { kind: "offer", id: WHOLESALER.id, name: "Grossiste exemple" },
      ],
      recipesShown: "0 recette",
      offersShown: "2 offres",
    },
  });
  const deleted = answerCommand(page, {
    command: "deleteArticle",
    arguments: [LIME.id],
    answer: null,
  });
  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "article", id: LIME.id }],
    answer: null,
  });

  await menuButton(page).click();
  await deleteEntry(page).click();

  const sheet = page.getByRole("alertdialog", { name: "Supprimer Citron vert ?" });
  await expect(sheet).toHaveAccessibleDescription("Ses 2 offres seront supprimées aussi.");
  await expect(sheet.getByRole("button")).toHaveText(["Annuler", "Supprimer"]);
  await expect(sheet.getByRole("button", { name: "Annuler" })).toBeFocused();
  await keepScreen(page);

  // "Annuler" closes it, and sends nothing.
  await sheet.getByRole("button", { name: "Annuler" }).click();
  await expect(sheet).toHaveCount(0);
  expect(commandsCalledBy(page)).not.toContain("delete_article");
  await expect(page).toHaveURL(new RegExp(`/achats/articles/${LIME.id}$`, "u"));

  // "Supprimer" deletes it behind its banner, whose "Annuler" has the core bring it back.
  await menuButton(page).click();
  await deleteEntry(page).click();
  await sheet.getByRole("button", { name: "Supprimer" }).click();
  await expect(page).toHaveURL(/\/achats$/u);
  await expect(banner(page)).toContainText("Article supprimé : Citron vert.");
  await expect.poll(() => deleted.length).toBe(1);
  await page.getByRole("button", { name: "Annuler", exact: true }).click();
  await expect.poll(() => undone.length).toBe(1);
  await expect(rowsOfTheTable(page)).toHaveCount(ARTICLES_OF_THE_MOCKUP.length);
});

test("CPT-25.21 AC3: an article nothing uses is deleted at once, the banner offering Annuler, which has the core bring it back from the journal; the banner closed sends nothing more", async ({
  page,
}) => {
  await openTheButterOfTheMockup(page, "deletion");
  await rowsOfTheTable(page).getByText("Citron vert", { exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`/achats/articles/${LIME.id}$`, "u"));
  const deleted = answerCommand(page, {
    command: "deleteArticle",
    arguments: [LIME.id],
    answer: null,
  });
  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "article", id: LIME.id }],
    answer: null,
  });

  await menuButton(page).click();
  await deleteEntry(page).click();

  // Hidden and sent at once, Articles open on its first article.
  await expect(page).toHaveURL(/\/achats$/u);
  await expect(banner(page)).toContainText("Article supprimé\u202f: Citron vert.");
  await expect(rowsOfTheTable(page)).toHaveCount(ARTICLES_OF_THE_MOCKUP.length - 1);
  await expect(rowsOfTheTable(page).first()).toHaveText("Beurre doux 82 %");
  await expect.poll(() => deleted.length).toBe(1);

  // "Annuler" has the core bring it back, and the list is read again with it.
  await page.getByRole("button", { name: "Annuler", exact: true }).click();
  await expect.poll(() => undone.length).toBe(1);
  await expect(rowsOfTheTable(page)).toHaveCount(ARTICLES_OF_THE_MOCKUP.length);

  // Deleted again, and the list is read again without it; the banner closed sends nothing more.
  await rowsOfTheTable(page).getByText("Citron vert", { exact: true }).click();
  listing(page, ARTICLES_OF_THE_MOCKUP.slice(1), countsOf(14, 0));
  await menuButton(page).click();
  await deleteEntry(page).click();

  await expect.poll(() => deleted.length).toBe(2);
  await expect(page.getByText("14 articles", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Fermer", exact: true }).click();
  await expect(banner(page)).toHaveCount(0);
  await expect(rowsOfTheTable(page)).toHaveCount(ARTICLES_OF_THE_MOCKUP.length - 1);
  expect(deleted).toHaveLength(2);
  expect(undone).toHaveLength(1);
});

test("CPT-25.21 AC3: a deletion the core refuses brings the article back, its banner closed, and says why", async ({
  page,
}) => {
  await openTheArticle(page, "deletion-refused-later", { article: BUTTER });
  failCommand(page, {
    command: "deleteArticle",
    arguments: [BUTTER.id],
    refusal: {
      kind: "article_in_use",
      message: MESSAGE,
      data: {
        uses: [
          { kind: "recipe", id: "00000000-0000-4000-8000-0000000007c2", name: "Tarte exemple" },
        ],
        usesShown: "la recette « Tarte exemple »",
      },
    },
  });

  await menuButton(page).click();
  await deleteEntry(page).click();
  await expect(banner(page)).toHaveCount(0);

  await expect(page.getByRole("alert").filter({ hasText: "n'a pas été supprimé" })).toHaveText(
    "L'article « Beurre doux 82 % » n'a pas été supprimé. Cet article ne peut pas être supprimé tant que quelque chose l'utilise : la recette « Tarte exemple ».",
  );
  await expect(rowsOfTheTable(page)).toHaveText(["Beurre doux 82 %"]);
});

// The sheet of a new article (CPT-25.21, P-18), on the screen of the mockup.
const NEW_ID = "00000000-0000-4000-8000-00000000a0f0";
const DAIRY_ID = DAIRY.supplier.id;
const sheetOfANewArticle = (page: Page) => page.getByRole("dialog", { name: "Nouvel article" });
const inTheSheet = (page: Page, name: string) =>
  sheetOfANewArticle(page).getByRole("textbox", { name, exact: true });

/** Types the cream of the mockup in the sheet, with its first offer: a pot of 1 kg at 4,80 €. */
async function typeTheCream(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Nouvel article" }).click();
  await expect(inTheSheet(page, "Nom")).toBeFocused();
  await inTheSheet(page, "Nom").fill("Crème fraîche épaisse");
  const sheet = sheetOfANewArticle(page);
  await sheet.getByRole("combobox", { name: "Fournisseur" }).click();
  await page.getByRole("option", { name: "Laiterie exemple" }).click();
  await inTheSheet(page, "Format").fill("1");
  await sheet.getByRole("combobox", { name: "Unité du format" }).click();
  await page.getByRole("option", { name: "kg", exact: true }).click();
  await inTheSheet(page, "Contenant").fill("pot");
  await inTheSheet(page, "Prix HT").fill("4,80");
}

/** An ingredient in grams the core created, as it answers it. */
const createdNamed = (name: string) =>
  ({
    id: NEW_ID,
    name,
    type: "ingredient",
    unit: "gram",
    icon: "creme",
    pieceWeight: null,
    litreWeight: null,
  }) as const;

/** The cream with its first offer, as the sheet sends it. */
const THE_CREAM = {
  name: "Crème fraîche épaisse",
  type: "ingredient",
  unit: "gram",
  firstOffer: {
    supplierId: DAIRY_ID,
    packSize: { value: "1", unit: "kilogram" },
    packName: "pot",
    amount: "4,80",
  },
} as const;

test("CPT-25.21 AC1: Nouvel article opens a sheet with its name, its type, its unit and an optional first offer, as in the mockup", async ({
  page,
}) => {
  await openTheButterOfTheMockup(page, "new");

  await typeTheCream(page);
  const sheet = sheetOfANewArticle(page);
  await expect(sheet).toHaveAccessibleDescription(
    "Un ingrédient, un emballage ou un article revendu tel quel. Sa première offre peut attendre.",
  );
  await expect(sheet.getByRole("radiogroup", { name: "Type" }).getByRole("radio")).toHaveText([
    "Ingrédient",
    "Emballage",
    "Revendu tel quel",
  ]);
  await expect(sheet.getByRole("radio", { name: "Ingrédient" })).toBeChecked();
  await expect(sheet.getByRole("radiogroup", { name: "Se dose en" }).getByRole("radio")).toHaveText(
    ["Grammes", "Pièces", "Litres"],
  );
  await expect(sheet.getByRole("radio", { name: "Grammes" })).toBeChecked();
  await expect(sheet.getByRole("group", { name: "Première offre, facultative" })).toBeVisible();
  await inTheSheet(page, "Nom").focus();
  await keepScreen(page);
});

test("CPT-25.21 AC2: Créer l'article with a first offer has the core create both, and selects the row of the article", async ({
  page,
}) => {
  await openTheButterOfTheMockup(page, "new-created");
  answerTheInspector(page, { article: anArticle().withId(NEW_ID).named(THE_CREAM.name).build() });
  const created = answerCommand(page, {
    command: "createArticle",
    arguments: [THE_CREAM],
    answer: createdNamed(THE_CREAM.name),
  });
  const creamRow = article(15)
    .withId(NEW_ID)
    .named(THE_CREAM.name)
    .offeredBy("Laiterie exemple", "1 kg", "pot")
    .pricedAt("4,80 € / kg", "30 nov. 2026")
    .build();
  listing(page, [...ARTICLES_OF_THE_MOCKUP, creamRow], countsOf(16, 1));

  await typeTheCream(page);
  await sheetOfANewArticle(page).getByRole("button", { name: "Créer l'article" }).click();

  await expect(page).toHaveURL(new RegExp(`/achats/articles/${NEW_ID}$`, "u"));
  await expect(sheetOfANewArticle(page)).toHaveCount(0);
  expect(created).toHaveLength(1);
  await expect(
    page.getByRole("row").filter({ has: page.getByText(THE_CREAM.name, { exact: true }) }),
  ).toHaveAttribute("aria-current", "true");
});

test("CPT-25.21 AC2: an article without an offer is created alone, the supplier left on Aucun", async ({
  page,
}) => {
  await openTheButterOfTheMockup(page, "new-alone");
  answerTheInspector(page, { article: anArticle().withId(NEW_ID).named("Sel fin").build() });
  const created = answerCommand(page, {
    command: "createArticle",
    arguments: [{ name: "Sel fin", type: "ingredient", unit: "gram" }],
    answer: createdNamed("Sel fin"),
  });

  await page.getByRole("button", { name: "Nouvel article" }).click();
  await expect(sheetOfANewArticle(page).getByRole("combobox", { name: "Fournisseur" })).toHaveText(
    "Aucun",
  );
  await inTheSheet(page, "Nom").fill("Sel fin");
  await sheetOfANewArticle(page).getByRole("button", { name: "Créer l'article" }).click();

  await expect(page).toHaveURL(new RegExp(`/achats/articles/${NEW_ID}$`, "u"));
  expect(created).toHaveLength(1);
});

test("CPT-25.21 AC2: a field of the first offer the core refuses is said on it, which takes the focus, and nothing is created", async ({
  page,
}) => {
  await openTheButterOfTheMockup(page, "new-refused");
  const refusedAmount = failCommand(page, {
    command: "createArticle",
    arguments: [THE_CREAM],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "amount", reason: "ambiguous" },
    },
  });

  await typeTheCream(page);
  await sheetOfANewArticle(page).getByRole("button", { name: "Créer l'article" }).click();

  await expect(inTheSheet(page, "Prix HT")).toHaveAccessibleDescription(
    "Une virgule avant les centimes, comme 9,40.",
  );
  await expect(inTheSheet(page, "Prix HT")).toBeFocused();
  await expect(page).toHaveURL(new RegExp(`/achats/articles/${BUTTER.id}$`, "u"));
  expect(refusedAmount).toHaveLength(1);

  // A size refused, then a supplier no one has any more, each on its field.
  failCommand(page, {
    command: "createArticle",
    arguments: [THE_CREAM],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "packSize.value", reason: "not_a_number" },
    },
  });
  await sheetOfANewArticle(page).getByRole("button", { name: "Créer l'article" }).click();
  await expect(inTheSheet(page, "Format")).toHaveAccessibleDescription(
    "Écris un format plus grand que zéro, comme 10 ou 2,5.",
  );
  await expect(inTheSheet(page, "Format")).toBeFocused();

  failCommand(page, {
    command: "createArticle",
    arguments: [THE_CREAM],
    refusal: { kind: "unknown_supplier", message: MESSAGE },
  });
  await sheetOfANewArticle(page).getByRole("button", { name: "Créer l'article" }).click();
  const supplier = sheetOfANewArticle(page).getByRole("combobox", { name: "Fournisseur" });
  await expect(supplier).toHaveAccessibleDescription(
    "Ce fournisseur n'existe plus. Choisis-en un autre.",
  );
  await expect(supplier).toBeFocused();
  await expect(sheetOfANewArticle(page)).toBeVisible();
});

test("CPT-25.21 AC2: a pack typed without a supplier is refused on the supplier, and nothing is sent", async ({
  page,
}) => {
  await openTheButterOfTheMockup(page, "new-without-supplier");

  await page.getByRole("button", { name: "Nouvel article" }).click();
  await inTheSheet(page, "Nom").fill("Sel fin");
  await inTheSheet(page, "Prix HT").fill("1,20");
  await sheetOfANewArticle(page).getByRole("button", { name: "Créer l'article" }).click();

  const supplier = sheetOfANewArticle(page).getByRole("combobox", { name: "Fournisseur" });
  await expect(supplier).toHaveAccessibleDescription("Choisis le fournisseur de l'offre.");
  await expect(supplier).toBeFocused();
  expect(commandsCalledBy(page)).not.toContain("create_article");
});

test("Recette rc.5, entry 31: the difference of an offer is read whole on its own line, in euros and in percent, dearer in the tone of an alert and cheaper in the tone of a good outcome", async ({
  page,
}) => {
  const dearer = aShownOffer()
    .withId("00000000-0000-4000-8000-0000000007b3")
    .from("Crémerie exemple")
    .inAPack("500 g", "500 g")
    .pricedAt("4,94\u00a0€")
    .unitPricedAt("9,88\u00a0€ / kg", "20 nov. 2026")
    .differing(more("5,1", "0,48\u00a0€"))
    .notPreferred()
    .build();
  await page.setViewportSize({ width: 1180, height: 800 });
  await openTheArticle(page, "difference-whole", {
    ...OF_THE_MOCKUP,
    offers: [DAIRY, WHOLESALER, dearer],
  });

  for (const line of [1, 2]) {
    const subtitle = offerLines(page).nth(line).locator(".offer-card-body");
    expect(await subtitle.evaluate((element) => element.scrollWidth <= element.clientWidth)).toBe(
      true,
    );
  }
  const cheaper = offerLines(page).nth(1).locator(".offer-difference");
  const dearerDifference = offerLines(page).nth(2).locator(".offer-difference");
  await expect(cheaper).toHaveText("0,50\u00a0€ de moins par kg (5,3\u00a0%)");
  await expect(dearerDifference).toHaveText("0,48\u00a0€ de plus par kg (5,1\u00a0%)");
  const [good, warn] = await Promise.all(
    ["--good", "--warn"].map((token) =>
      page.evaluate(
        (name) => getComputedStyle(document.documentElement).getPropertyValue(name).trim(),
        token,
      ),
    ),
  );
  expect(good).not.toBe("");
  expect(warn).not.toBe("");
  await expect(cheaper).not.toHaveCSS(
    "color",
    await dearerDifference.evaluate((e) => getComputedStyle(e).color),
  );
  await keepScreen(page);
});

// B of the acceptance of 0.1.0-rc.5: the details of an offer, on the fictional chocolate of the
// mockups Offre-menu and Offre-modifier.
const CHOCOLATE = anArticle().named("Chocolat noir 64 %").build();
const SUPERMARKET = aShownOffer()
  .from("Supermarché exemple")
  .inAPack("sachet de 1 kg", "Sachet de 1 kg")
  .heldAs("1", "kilogram", "sachet")
  .pricedAt("13,95 €")
  .unitPricedAt("13,95 € / kg", "20 nov. 2026")
  .detailed({ brand: "Marque exemple", range: "Dessert 64 %" })
  .build();
const DELICATESSEN = aShownOffer()
  .withId("00000000-0000-4000-8000-0000000007b6")
  .from("Épicerie fine exemple")
  .inAPack("seau de 3 kg", "Seau de 3 kg")
  .heldAs("3", "kilogram", "seau")
  .pricedAt("52,62 €")
  .unitPricedAt("17,54 € / kg", "20 nov. 2026")
  .differing(more("25,7", "3,59 €"))
  .detailed({
    brand: "Marque exemple",
    range: "Inaya 65 %, pistoles",
    label: "bio",
    link: "https://epicerie-exemple.fr/inaya-65",
    note: "Épuisé en décembre",
  })
  .notPreferred()
  .build();
const CARTON = wholesaler()
  .inAPack("carton de 5 kg", "Carton de 5 kg")
  .pricedAt("74,00 €")
  .unitPricedAt("14,80 € / kg", "3 nov. 2026")
  .differing(more("6,1", "0,85 €"))
  .build();
const THE_CHOCOLATE: ArticleHeld = {
  article: CHOCOLATE,
  offers: [SUPERMARKET, DELICATESSEN, CARTON],
  prices: itsPriceAlone(["13,95 €", "13,95"], ["20 nov. 2026", "20 nov."], [20_769, 1_395]),
};
const ITS_MENU = "Autres actions, l'offre Épicerie fine exemple, seau de 3 kg";

test("Recette rc.5 B: an offer shows its brand, its range and its label as tags, the page of its product and its note, and its menu, as in the mockup Offre-menu", async ({
  page,
}) => {
  await openTheArticle(page, "offer-details", THE_CHOCOLATE);

  const card = offerLines(page).nth(1);
  await expect(card.locator(".offer-tag")).toHaveText([
    "Marque exemple",
    "Inaya 65 %, pistoles",
    "bio",
  ]);
  await expect(card.getByRole("button", { name: "Page du produit" })).toBeVisible();
  await expect(card.locator(".offer-card-note")).toHaveText("Épuisé en décembre");
  await expect(offerLines(page).nth(0).locator(".offer-tag")).toHaveText([
    "Marque exemple",
    "Dessert 64 %",
  ]);
  await expect(offerLines(page).nth(2).locator(".offer-card-details")).toHaveCount(0);

  await page.getByRole("button", { name: ITS_MENU }).click();
  await expect(page.getByRole("menuitem")).toHaveText([
    "Changer le prix",
    "Modifier l'offre",
    "Ouvrir la page du produit",
    "Déplacer vers un autre article",
    "Supprimer l'offre",
  ]);
  await keepScreen(page);
  await page.keyboard.press("Escape");
  await page
    .getByRole("button", { name: "Autres actions, l'offre Grossiste exemple, carton de 5 kg" })
    .click();
  await expect(page.getByRole("menuitem")).toHaveText([
    "Changer le prix",
    "Modifier l'offre",
    "Déplacer vers un autre article",
    "Supprimer l'offre",
  ]);
});

test("Recette rc.5 B: the page of the product opens from the menu and from the link of the card", async ({
  page,
}) => {
  await openTheArticle(page, "offer-page", THE_CHOCOLATE);
  const opened = answerCommand(page, {
    command: "openProductPage",
    arguments: [DELICATESSEN.id],
    answer: null,
  });

  await page.getByRole("button", { name: ITS_MENU }).click();
  await page.getByRole("menuitem", { name: "Ouvrir la page du produit" }).click();
  await offerLines(page).nth(1).getByRole("button", { name: "Page du produit" }).click();

  await expect.poll(() => opened.length).toBe(2);
});

const inThePopover = (page: Page) =>
  page.getByRole("dialog", { name: "Offre de Épicerie fine exemple" });

test("Recette rc.5 B: Modifier l'offre opens its form beside the card, each value as the offer holds it, as in the mockup Offre-modifier", async ({
  page,
}) => {
  await openTheArticle(page, "offer-edit", THE_CHOCOLATE);

  await page.getByRole("button", { name: ITS_MENU }).click();
  await page.getByRole("menuitem", { name: "Modifier l'offre" }).click();

  const form = inThePopover(page);
  // The pack in two rows: "Format", its size and its unit, then "Contenant", its name.
  const format = form.getByRole("group", { name: "Format" });
  await expect(format.getByRole("textbox", { name: "Format", exact: true })).toHaveValue("3");
  await expect(format.getByRole("combobox", { name: "Unité du format" })).toHaveText(/kg/u);
  const container = form.getByRole("textbox", { name: "Contenant", exact: true });
  await expect(container).toHaveValue("seau");
  await expect(container).toHaveAttribute("placeholder", "sachet, plaque, carton");
  const formatBox = await format.boundingBox();
  const containerBox = await container.boundingBox();
  expect(containerBox?.y ?? 0).toBeGreaterThan((formatBox?.y ?? 0) + (formatBox?.height ?? 0) - 1);
  await expect(form.getByRole("textbox", { name: "Marque" })).toHaveValue("Marque exemple");
  await expect(form.getByRole("textbox", { name: "Gamme" })).toHaveValue("Inaya 65 %, pistoles");
  await expect(form.getByRole("textbox", { name: "Label" })).toHaveValue("bio");
  await expect(form.getByRole("textbox", { name: "Label" })).toHaveAccessibleDescription(
    "Bio, Label Rouge, AOP… Un texte libre.",
  );
  await expect(form.getByRole("textbox", { name: "Page du produit" })).toHaveValue(
    "https://epicerie-exemple.fr/inaya-65",
  );
  await expect(form.getByRole("textbox", { name: "Note" })).toHaveValue("Épuisé en décembre");
  const popover = await form.boundingBox();
  const card = await offerLines(page).nth(1).boundingBox();
  expect((popover?.x ?? 0) + (popover?.width ?? 0)).toBeLessThanOrEqual(card?.x ?? 0);
  await form.getByRole("textbox", { name: "Marque" }).focus();
  await keepScreen(page);
});

test("Recette 0.3.0-rc.3 CPT-21: the note of Modifier l'offre is a text area that grows with its text, and Return writes no line break in it", async ({
  page,
}) => {
  await openTheArticle(page, "offer-edit-note-wraps", THE_CHOCOLATE);

  await page.getByRole("button", { name: ITS_MENU }).click();
  await page.getByRole("menuitem", { name: "Modifier l'offre" }).click();
  const note = inThePopover(page).getByRole("textbox", { name: "Note" });
  expect(await note.evaluate((field) => field.tagName)).toBe("TEXTAREA");
  const oneLine = (await note.boundingBox())?.height ?? 0;
  await note.fill("Épuisé en décembre");
  await note.press("Enter");
  await page.keyboard.type(", à commander le lundi pour une livraison le jeudi suivant");
  await expect(note).toHaveValue(
    "Épuisé en décembre, à commander le lundi pour une livraison le jeudi suivant",
  );
  expect((await note.boundingBox())?.height ?? 0).toBeGreaterThan(oneLine);
});

test("Recette rc.5 B: what differs is sent as typed, a detail emptied removed, and the offers are read again", async ({
  page,
}) => {
  await openTheArticle(page, "offer-edited", THE_CHOCOLATE);
  const changed = answerCommand(page, {
    command: "changeOffer",
    arguments: [DELICATESSEN.id, { brand: "Autre marque exemple", note: "" }],
    answer: anOffer().withId(DELICATESSEN.id).build(),
  });
  const readAgain = answerTheArticle(page, THE_CHOCOLATE);

  await page.getByRole("button", { name: ITS_MENU }).click();
  await page.getByRole("menuitem", { name: "Modifier l'offre" }).click();
  const form = inThePopover(page);
  await form.getByRole("textbox", { name: "Marque" }).fill("Autre marque exemple");
  await form.getByRole("textbox", { name: "Note" }).fill("");
  await form.getByRole("button", { name: "Enregistrer" }).click();

  await expect.poll(() => changed.length).toBe(1);
  await expect(form).toHaveCount(0);
  await expect.poll(() => readAgain.length).toBe(1);
  await expect(said(page)).toHaveText("L'offre de Épicerie fine exemple est enregistrée.");
});

test("Recette rc.5 B: a link the core refuses as no page is said beside its field, which takes the focus", async ({
  page,
}) => {
  await openTheArticle(page, "offer-link-refused", THE_CHOCOLATE);
  failCommand(page, {
    command: "changeOffer",
    arguments: [DELICATESSEN.id, { link: "epicerie-exemple.fr" }],
    refusal: {
      kind: "invalid_input",
      message: MESSAGE,
      data: { field: "link", reason: "not_a_link" },
    },
  });

  await page.getByRole("button", { name: ITS_MENU }).click();
  await page.getByRole("menuitem", { name: "Modifier l'offre" }).click();
  const link = inThePopover(page).getByRole("textbox", { name: "Page du produit" });
  await link.fill("epicerie-exemple.fr");
  await inThePopover(page).getByRole("button", { name: "Enregistrer" }).click();

  await expect(link).toHaveAccessibleDescription(
    "Écris l'adresse d'une page, comme https://exemple.fr/produit.",
  );
  await expect(link).toBeFocused();
});

// J of the acceptance of 0.1.0-rc.5: the variants of the fictional dark chocolate of the mockup
// Variante-article.
const variantsOf = (page: Page) => page.getByRole("region", { name: /^Variantes/u });
/** Chooses an entry of the menu "…" of a variant. */
async function chooseForTheVariant(page: Page, variant: string, entry: string): Promise<void> {
  await page.getByRole("button", { name: `Autres actions, la variante ${variant}` }).click();
  await page.getByRole("menuitem", { name: entry }).click();
}
/** The chocolate as the core answers it once a change of its variants is made. */
const chocolateWith = (variants: Article["variants"]): Article => ({ ...DARK_CHOCOLATE, variants });

test("Recette rc.5 J: Retenir chooses an offer in its variant; Retenir pour l'article sends the variant, greyed on the one for the article and on one without offer", async ({
  page,
}) => {
  await openTheArticle(page, "variant-chosen", THE_DARK_CHOCOLATE);
  const offerChosen = answerCommand(page, {
    command: "choosePreferredOffer",
    arguments: [DARK_CHOCOLATE.id, { offerId: WHOLESALER_64.id }],
    answer: { offers: [] },
  });
  const seventyForTheArticle = { ...SEVENTY, isForTheArticle: true };
  const variantChosen = answerCommand(page, {
    command: "chooseVariantForArticle",
    arguments: [SEVENTY.id],
    answer: chocolateWith([seventyForTheArticle, { ...SIXTY_FOUR, isForTheArticle: false }, FIFTY]),
  });

  await variantsOf(page)
    .getByRole("button", { name: /^Retenir l'offre Grossiste/u })
    .click();
  await expect.poll(() => offerChosen.length).toBe(1);

  await page.getByRole("button", { name: "Autres actions, la variante 50 %" }).click();
  await expect(page.getByRole("menuitem", { name: "Retenir pour l'article" })).toHaveAttribute(
    "aria-disabled",
    "true",
  );
  // Greyed, it is chosen in vain: the menu stays, and nothing is sent.
  await page.getByRole("menuitem", { name: "Retenir pour l'article" }).click({ force: true });
  await expect(page.getByRole("menu")).toBeVisible();
  await page.keyboard.press("Escape");
  answerTheArticle(page, {
    ...THE_DARK_CHOCOLATE,
    article: chocolateWith([
      seventyForTheArticle,
      { ...SIXTY_FOUR, isForTheArticle: false },
      FIFTY,
    ]),
  });
  await chooseForTheVariant(page, "70 %", "Retenir pour l'article");

  await expect.poll(() => variantChosen.length).toBe(1);
  await expect(said(page)).toHaveText("La variante 70 % est retenue pour l'article.");
  await expect(variantsOf(page).locator(".article-variant-head").first()).toHaveText(
    /^70 %1 offrePour l'article/u,
  );
  expect(commandsCalledBy(page)).not.toContain("delete_variant");
});

test("Recette rc.5 J: Renommer la variante opens its name beside its head, sent as typed; a name another variant has is said beside it", async ({
  page,
}) => {
  await openTheArticle(page, "variant-renamed", THE_DARK_CHOCOLATE);
  failCommand(page, {
    command: "changeVariant",
    arguments: [SEVENTY.id, { name: "64 %" }],
    refusal: { kind: "variant_name_already_used", message: MESSAGE },
  });
  const renamed = answerCommand(page, {
    command: "changeVariant",
    arguments: [SEVENTY.id, { name: "72 %" }],
    answer: chocolateWith([SIXTY_FOUR, FIFTY, { ...SEVENTY, name: "72 %" }]),
  });

  await chooseForTheVariant(page, "70 %", "Renommer la variante");
  const form = page.getByRole("dialog", { name: "Renommer la variante 70 %" });
  const name = form.getByRole("textbox", { name: "Nom" });
  await expect(name).toHaveValue("70 %");
  await name.fill("64 %");
  await form.getByRole("button", { name: "Enregistrer" }).click();
  await expect(name).toHaveAccessibleDescription("Une autre variante de l'article a déjà ce nom.");
  await expect(name).toBeFocused();
  await keepScreen(page);

  answerTheArticle(page, {
    ...THE_DARK_CHOCOLATE,
    article: chocolateWith([SIXTY_FOUR, FIFTY, { ...SEVENTY, name: "72 %" }]),
  });
  await name.fill("72 %");
  await form.getByRole("button", { name: "Enregistrer" }).click();
  await expect.poll(() => renamed.length).toBe(1);
  await expect(form).toHaveCount(0);
  await expect(said(page)).toHaveText("La variante s'appelle maintenant 72 %.");
});

test("Recette rc.5 J: Poids d'un litre ou d'une pièce opens the weights of the variant, comme l'article when it has none, sent to the variant", async ({
  page,
}) => {
  await openTheArticle(page, "variant-weights", THE_DARK_CHOCOLATE);
  const weighed = answerCommand(page, {
    command: "changeVariant",
    arguments: [SEVENTY.id, { litreWeight: { value: "1100", unit: "gram" } }],
    answer: chocolateWith([
      SIXTY_FOUR,
      FIFTY,
      { ...SEVENTY, litreWeight: { value: "1100", unit: "gram" } },
    ]),
  });

  await chooseForTheVariant(page, "70 %", "Poids d'un litre ou d'une pièce");
  const form = page.getByRole("dialog", { name: "Poids de la variante 70 %" });
  await expect(form.getByRole("textbox", { name: "Poids d'une pièce" })).toHaveAttribute(
    "placeholder",
    "comme l'article",
  );
  await form.getByRole("textbox", { name: "Poids d'un litre" }).fill("1100");
  await keepScreen(page);
  await form.getByRole("button", { name: "Enregistrer" }).click();

  await expect.poll(() => weighed.length).toBe(1);
  await expect(said(page)).toHaveText("Les poids de la variante 70 % sont enregistrés.");
});

test("Recette rc.5 J, entry 30: a variant deleted leaves at once, sent without a question; one with offers or that recipes ask for comes back once refused, its banner closed, and why is said", async ({
  page,
}) => {
  await openTheArticle(page, "variant-deletion-refused", THE_DARK_CHOCOLATE);
  failCommand(page, {
    command: "deleteVariant",
    arguments: [SEVENTY.id],
    refusal: { kind: "variant_has_offers", message: MESSAGE },
  });
  failCommand(page, {
    command: "deleteVariant",
    arguments: [FIFTY.id],
    refusal: {
      kind: "variant_in_use",
      message: MESSAGE,
      data: {
        uses: [
          { kind: "recipe", id: "00000000-0000-4000-8000-0000000007a1", name: "Tarte exemple" },
        ],
        usesShown: "la recette « Tarte exemple »",
      },
    },
  });

  await chooseForTheVariant(page, "50 %", "Supprimer la variante");
  await expect(page.getByRole("alertdialog")).toHaveCount(0);
  await expect(banner(page)).toHaveCount(0);
  await expect(page.getByRole("alert").filter({ hasText: "n'a pas été supprimée" })).toHaveText(
    "La variante « 50 % » n'a pas été supprimée. Cette variante ne peut pas être supprimée tant qu'une recette la demande : la recette « Tarte exemple ».",
  );
  await expect(variantsOf(page).locator(".article-variant-head")).toHaveCount(3);
  await keepScreen(page);

  await chooseForTheVariant(page, "70 %", "Supprimer la variante");
  await expect(page.getByRole("alert").filter({ hasText: "n'a pas été supprimée" })).toHaveText(
    "La variante « 70 % » n'a pas été supprimée. Cette variante ne peut pas être supprimée tant qu'elle a des offres : supprime-les d'abord.",
  );
});

test("Recette rc.5 J: a variant without offer is deleted at once behind its banner, and the article is read again; Annuler has the core bring it back from the journal", async ({
  page,
}) => {
  await openTheArticle(page, "variant-deletion", THE_DARK_CHOCOLATE);
  const deleted = answerCommand(page, {
    command: "deleteVariant",
    arguments: [FIFTY.id],
    answer: chocolateWith([SIXTY_FOUR, SEVENTY]),
  });
  const readAgain = answerTheArticle(page, {
    ...THE_DARK_CHOCOLATE,
    article: chocolateWith([SIXTY_FOUR, SEVENTY]),
  });

  const undone = answerCommand(page, {
    command: "undoDeletion",
    arguments: [{ kind: "variant", id: FIFTY.id }],
    answer: null,
  });

  await chooseForTheVariant(page, "50 %", "Supprimer la variante");
  await expect(banner(page)).toContainText("Variante supprimée\u202f: 50 %.");

  await expect.poll(() => deleted.length).toBe(1);
  await expect.poll(() => readAgain.length).toBe(1);
  await expect(variantsOf(page).getByRole("heading", { level: 2 })).toHaveText("Variantes 2");

  answerTheArticle(page, THE_DARK_CHOCOLATE);
  await page.getByRole("button", { name: "Annuler", exact: true }).click();
  await expect(variantsOf(page).getByRole("heading", { level: 2 })).toHaveText("Variantes 3");
  await expect(variantsOf(page).locator(".article-variant-head")).toHaveCount(3);
  expect(undone).toHaveLength(1);
});

test("Recette rc.5 J: Ajouter une offre of a variant without offer adds the offer to that variant", async ({
  page,
}) => {
  listingTheSuppliersOfTheMockup(page);
  await openTheArticle(page, "variant-offer-added", THE_DARK_CHOCOLATE);
  const added = answerCommand(page, {
    command: "addOffer",
    arguments: [
      DARK_CHOCOLATE.id,
      {
        supplierId: "00000000-0000-4000-8000-0000000007f2",
        packSize: { value: "5", unit: "kilogram" },
        packName: "seau",
        variantId: FIFTY.id,
      },
    ],
    answer: (({ unitPrice: _, ...offer }) => ({ ...offer, variantId: FIFTY.id }))(
      anOffer().build(),
    ),
  });

  await page.getByRole("button", { name: "Ajouter une offre à la variante 50 %" }).click();
  await page.getByRole("combobox", { name: "Fournisseur" }).click();
  await page.getByRole("option", { name: "Grossiste exemple" }).click();
  await page.getByRole("textbox", { name: "Format", exact: true }).fill("5");
  await page.getByRole("textbox", { name: "Contenant", exact: true }).fill("seau");
  await keepScreen(page);
  await page.getByRole("button", { name: "Ajouter l'offre" }).click();

  await expect.poll(() => added.length).toBe(1);
});

test("Recette rc.5 J: Ajouter une variante at the end adds a variant, with the weight of a litre typed in grams", async ({
  page,
}) => {
  await openTheArticle(page, "variant-added", THE_DARK_CHOCOLATE);
  const ninety = { ...FIFTY, id: "00000000-0000-4000-8000-0000000009a4", name: "90 %" };
  const added = answerCommand(page, {
    command: "addVariant",
    arguments: [DARK_CHOCOLATE.id, { name: "90 %", litreWeight: { value: "1200", unit: "gram" } }],
    answer: chocolateWith([SIXTY_FOUR, FIFTY, SEVENTY, ninety]),
  });

  await variantsOf(page).getByRole("button", { name: "Ajouter une variante" }).click();
  const form = page.getByRole("dialog", { name: "Nouvelle variante de Chocolat noir" });
  await form.getByRole("textbox", { name: "Nom" }).fill("90 %");
  await form.getByRole("textbox", { name: "Poids d'un litre" }).fill("1200");
  await keepScreen(page);
  answerTheArticle(page, {
    ...THE_DARK_CHOCOLATE,
    article: chocolateWith([SIXTY_FOUR, FIFTY, SEVENTY, ninety]),
  });
  await form.getByRole("button", { name: "Ajouter la variante" }).click();

  await expect.poll(() => added.length).toBe(1);
  await expect(said(page)).toHaveText("La variante 90 % est ajoutée.");
  await expect(variantsOf(page).getByRole("heading", { level: 2 })).toHaveText("Variantes 4");
});
