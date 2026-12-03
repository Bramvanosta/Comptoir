import type { Page } from "@playwright/test";
import type { ArticleOnItsPage as Article, ArticleChange, ErrorDto } from "../api/bindings.ts";
import { anArticle } from "../testing/article-builder.ts";
import { type ArticleHeld, answerTheArticle } from "../testing/article-page-answered.ts";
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
import { aShownOffer, less, more, same } from "../testing/shown-offer-builder.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { aSupplier } from "../testing/supplier-builder.ts";

// Examples, on the fictional butter of the mockup (m1.html, view 6): the core is the test's, in
// the stage.
const MESSAGE = "An example of a message.";
const BUTTER = anArticle().build();
// The width of a small phone, narrower than the 390 pixels the screenshots are taken at.
const PHONE = { width: 375, height: 812 };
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
/** What a line says under its supplier, as its text is, spaces that never break included. */
const descriptionOf = (page: Page, line: number) =>
  offerLines(page)
    .nth(line)
    .locator("span", { hasText: " de " })
    .last()
    .evaluate((element) => element.textContent);

test("CPT-06.7 AC1: the head shows the badge of the type, the name, and the chips of the type and of the unit", async ({
  page,
}) => {
  await openTheArticle(page, "head", { article: BUTTER });

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Beurre doux 82 %");
  await expect(nameField(page)).toHaveValue("Beurre doux 82 %");
  await expect(page.getByText("Achats, articles")).toBeVisible();
  await expect(chip(page, "Ingrédient")).toBeVisible();
  await expect(chip(page, "En grammes")).toBeVisible();
  await expect(page.getByRole("link", { name: "Achats" })).toHaveAttribute("aria-current", "page");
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

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Beurre doux AOP");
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

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Beurre doux AOP");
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

test("CPT-06.7 AC1: on a phone, the choice of the type holds its refusal within the width of the page", async ({
  page,
}) => {
  await page.setViewportSize(PHONE);
  await openTheArticle(page, "type-refused-phone", { article: BUTTER });
  refusing(page, { type: "packaging" }, USED_AS_AN_INGREDIENT);

  await chip(page, "Ingrédient").click();
  await page.getByRole("button", { name: "Emballage" }).click();
  await expect(page.getByRole("alert")).toBeVisible();

  // How far the page reaches past the window, once the popover has taken its place again: the
  // library places it anew a frame after what it holds grows.
  await expect
    .poll(() =>
      page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
      ),
    )
    .toBeLessThanOrEqual(0);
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
  [20_760, 1800],
);
const EGG_HELD: ArticleHeld = {
  article: EGG,
  offers: [eggOffer().notPriced("missing_piece_weight").build()],
  prices: EGG_PRICES,
};
const pieceWeight = (page: Page) =>
  page.getByRole("textbox", { name: "Poids d'une pièce (facultatif)" });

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

  await chip(page, "À la pièce").click();
  await expect(pieceWeight(page)).toBeFocused();
  // An article dosed in pieces has no weight of a litre: no conversion links pieces and a volume.
  await expect(page.getByRole("textbox", { name: /Poids d'un litre/u })).toHaveCount(0);
  await pieceWeight(page).fill("60");
  await keepScreen(page);
  await page.getByRole("dialog").getByRole("button", { name: "Enregistrer" }).click();

  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(sent).toHaveLength(1);
  await expect(page.getByRole("status")).toHaveText(
    "Les conversions de l'article sont enregistrées.",
  );
  // The weight changes the unit prices, which the offers are read again for.
  await expect(offerLines(page)).toContainText(["0,36 € / pièce"]);
  expect(reads).toHaveLength(1);
  expect(readAgain).toHaveLength(1);

  await reopen(page, priced);
  await chip(page, "À la pièce").click();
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
  const litreWeight = page.getByRole("textbox", { name: "Poids d'un litre (facultatif)" });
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
  await openThePageOf(page, "unknown", BUTTER);

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Article introuvable");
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
const WHOLESALER = wholesaler().differing(less("5,3")).build();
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
// The frame of the preferred offer, the mockup's `.line.on`.
const FRAME = /inset/u;

test("CPT-06.7 AC2: the preferred offer is framed, and the other shows its unit price and its difference in percent, as in the mockup", async ({
  page,
}) => {
  await openTheArticle(page, "default", OF_THE_MOCKUP);

  await expect(page.getByRole("heading", { level: 2, name: /^Offres/u })).toBeVisible();
  await expect(offerLines(page)).toHaveCount(2);
  const [preferred, other] = [offerLines(page).nth(0), offerLines(page).nth(1)];
  await expect(preferred).toContainText("Laiterie exemple");
  await expect(preferred).toContainText("Plaque de 1 kg à 9,40 €");
  await expect(preferred).toContainText("9,40 € / kg");
  await expect(preferred).toContainText("Retenue");
  await expect(preferred).toHaveCSS("box-shadow", FRAME);
  await expect(other).toContainText("Grossiste exemple");
  expect(await descriptionOf(page, 1)).toBe("Carton de 10 kg à 89,00\u00a0€, 5,3\u00a0% de moins");
  await expect(other).toContainText("8,90 € / kg");
  await expect(other).not.toContainText("Retenue");
  await expect(other).toHaveCSS("box-shadow", "none");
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
    .differing(more("5,1"))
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

  await expect(offerLines(page).nth(1)).toContainText("500 g à 4,94 €, 5,1 % de plus");
  await expect(offerLines(page).nth(1)).toContainText("9,88 € / kg");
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
    offers: [atAThousand.build(), aCentMore, wholesaler().differing(less("99,1")).build()],
    prices: itsPriceAlone(
      ["1\u202f000,00\u00a0€", "1\u202f000,00"],
      ["12 nov. 2026", "12 nov."],
      [20_769, 100_000],
    ),
  });

  expect(await descriptionOf(page, 1)).toBe("Plaque de 1 kg à 1\u202f000,01\u00a0€, au même prix");
  expect(await descriptionOf(page, 2)).toBe("Carton de 10 kg à 89,00\u00a0€, 99,1\u00a0% de moins");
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

  await expect(offerLines(page).nth(0)).toContainText("0,00 € / kg");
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
const packSize = (page: Page) => page.getByRole("textbox", { name: "Taille du conditionnement" });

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

  await page.getByRole("button", { name: "Ajouter une offre" }).click();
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
  await expect(page.getByRole("combobox", { name: "Unité" })).toHaveText("Kilogramme");
  await page.getByRole("textbox", { name: "Nom du conditionnement (facultatif)" }).fill(" carton ");
  await keepScreen(page);
  await page.getByRole("button", { name: "Ajouter l'offre" }).click();

  await expect(offerLines(page)).toHaveCount(2);
  await expect(offerLines(page).nth(1)).toContainText("Carton de 10 kg à 89,00 €, 5,3 % de moins");
  await expect(packSize(page)).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Ajouter une offre" })).toBeFocused();
  await expect(page.getByRole("status")).toHaveText(
    "L'offre Grossiste exemple, carton de 10 kg est ajoutée.",
  );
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
  await page.getByRole("button", { name: "Ajouter une offre" }).click();
  await supplierSelect(page).click();
  await page.getByRole("option", { name: "Grossiste exemple" }).click();
  await packSize(page).fill("10");
  await page.getByRole("textbox", { name: "Nom du conditionnement (facultatif)" }).fill("carton");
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

  await expect(page.getByRole("status")).toHaveText("L'offre de Grossiste exemple est ajoutée.");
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
    offers: [DAIRY, plaquette().differing(more("5,1")).build()],
  });
  listingTheSuppliers(page);
  addingTheCarton(page);
  const readAfterTheAddition = answerCommandOnceReleased(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER.id],
    answer: { offers: [DAIRY, WHOLESALER, plaquette().differing(more("5,1")).build()] },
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
      { ...DAIRY, ...notPreferred, difference: less("4,9") },
      wholesaler().differing(less("9,9")).build(),
    ],
    prices: PLAQUETTE_PRICES,
  });
  await page
    .getByRole("button", { name: "Retenir l'offre Crémerie exemple, plaquette de 500 g" })
    .click();
  await expect(page.getByRole("status")).toHaveText(
    "L'offre Crémerie exemple, plaquette de 500 g est retenue.",
  );
  readAfterTheAddition.release();
  await readAfterTheAddition.handedBack();

  await expect(page.getByRole("status")).toHaveText("L'offre de Grossiste exemple est ajoutée.");
  // The read the choice superseded is not shown: the offers are those read after the choice.
  await expect(offerLines(page).nth(0)).toContainText("Crémerie exemple");
  await expect(offerLines(page)).toHaveCount(3);
});

test("CPT-06.7 AC3: an offer without a supplier is said beside its choice, and nothing is sent", async ({
  page,
}) => {
  await openTheArticle(page, "addition-refused", OF_THE_MOCKUP);
  listingTheSuppliers(page);

  await page.getByRole("button", { name: "Ajouter une offre" }).click();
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

  await page.getByRole("button", { name: "Ajouter une offre" }).click();
  await supplierSelect(page).click();
  await page.getByRole("option", { name: "Grossiste exemple" }).click();
  await page.getByRole("button", { name: "Ajouter l'offre" }).click();

  await expect(packSize(page)).toHaveAccessibleDescription(
    "Écris la taille du conditionnement, comme 10 ou 2,5.",
  );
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

  await page.getByRole("button", { name: "Ajouter une offre" }).click();
  await supplierSelect(page).click();
  await page.getByRole("option", { name: "Grossiste exemple" }).click();
  await packSize(page).fill("0");
  await page.getByRole("button", { name: "Ajouter l'offre" }).click();

  await expect(packSize(page)).toHaveAccessibleDescription(
    "Écris une taille plus grande que zéro, comme 10 ou 2,5.",
  );
  await expect(packSize(page)).toBeFocused();
  await expect(supplierSelect(page)).toHaveAccessibleDescription("");
  expect(refused).toHaveLength(1);
});

test("CPT-06.7 AC3: when another offer is made the preferred one, the frame moves to it and the offers are read again with their unit prices", async ({
  page,
}) => {
  const third = plaquette().build();
  const reads = await openTheArticle(page, "choice", {
    ...OF_THE_MOCKUP,
    offers: [DAIRY, WHOLESALER, plaquette().differing(more("5,1")).build()],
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
      { ...DAIRY, ...notPreferred, difference: less("4,9") },
      wholesaler().differing(less("9,9")).build(),
    ],
    prices: PLAQUETTE_PRICES,
  });

  await page
    .getByRole("button", { name: "Retenir l'offre Crémerie exemple, plaquette de 500 g" })
    .click();

  await expect(offerLines(page).nth(0)).toContainText("Crémerie exemple");
  await expect(offerLines(page).nth(0)).toContainText("Retenue");
  await expect(offerLines(page).nth(0)).toHaveCSS("box-shadow", FRAME);
  await expect(offerLines(page).nth(0)).toBeFocused();
  await expect(offerLines(page).nth(1)).toContainText("Laiterie exemple");
  await expect(offerLines(page).nth(1)).toHaveCSS("box-shadow", "none");
  await expect(offerLines(page).nth(1)).toContainText("Plaque de 1 kg à 9,40 €, 4,9 % de moins");
  await expect(page.getByRole("status")).toHaveText(
    "L'offre Crémerie exemple, plaquette de 500 g est retenue.",
  );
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
    { ...DAIRY, ...notPreferred, difference: more("5,6") },
    plaquette().differing(more("11,0")).build(),
  ];
  const thirdChosen = [
    { ...third, ...preferred },
    { ...DAIRY, ...notPreferred, difference: less("4,9") },
    wholesaler().differing(less("9,9")).build(),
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
    answer: { offers: wholesalerChosen },
  });

  await page
    .getByRole("button", { name: "Retenir l'offre Grossiste exemple, carton de 10 kg" })
    .click();
  await expect.poll(() => firstRead.received.length).toBe(1);
  answerCommand(page, {
    command: "listOffersOfArticle",
    arguments: [BUTTER.id],
    answer: { offers: thirdChosen },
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
  await expect(page.getByRole("status")).toHaveText(
    "L'offre Crémerie exemple, plaquette de 500 g est retenue.",
  );
});

const dialog = (page: Page) => page.getByRole("alertdialog");

test("CPT-06.7 AC4: an offer that is not the preferred one is deleted after a confirmation", async ({
  page,
}) => {
  await openTheArticle(page, "offer-deletion", OF_THE_MOCKUP);
  const deleted = answerCommand(page, {
    command: "deleteOffer",
    arguments: [WHOLESALER.id],
    answer: null,
  });
  const readAgain = answerTheArticle(page, { ...OF_THE_MOCKUP, offers: [DAIRY] });

  await page
    .getByRole("button", { name: "Supprimer l'offre Grossiste exemple, carton de 10 kg" })
    .click();
  await expect(dialog(page)).toHaveAccessibleName("Supprimer l'offre\u202f?");
  await expect(dialog(page)).toHaveAccessibleDescription(
    "L'offre Grossiste exemple, carton de 10 kg et ses prix seront supprimés.",
  );
  await expect(dialog(page).getByRole("button", { name: "Annuler" })).toBeFocused();
  await keepScreen(page);
  await dialog(page).getByRole("button", { name: "Supprimer l'offre" }).click();

  await expect(offerLines(page)).toHaveCount(1);
  await expect(offerLines(page)).toContainText(["Laiterie exemple"]);
  await expect(page.getByRole("status")).toHaveText("L'offre a été supprimée.");
  expect(deleted).toHaveLength(1);
  expect(readAgain).toHaveLength(1);
});

test("CPT-06.7 AC4: an offer whose deletion is cancelled is kept, and nothing is sent", async ({
  page,
}) => {
  await openTheArticle(page, "offer-deletion-cancelled", OF_THE_MOCKUP);
  const deleted = answerCommand(page, {
    command: "deleteOffer",
    arguments: [WHOLESALER.id],
    answer: null,
  });

  await page
    .getByRole("button", { name: "Supprimer l'offre Grossiste exemple, carton de 10 kg" })
    .click();
  await dialog(page).getByRole("button", { name: "Annuler" }).click();

  await expect(dialog(page)).toHaveCount(0);
  await expect(offerLines(page)).toHaveCount(2);
  expect(deleted).toHaveLength(0);
});

test("CPT-06.7 AC4: the deletion of the preferred offer of an article with other offers is refused, and the page says why", async ({
  page,
}) => {
  await openTheArticle(page, "offer-preferred", OF_THE_MOCKUP);
  failCommand(page, {
    command: "deleteOffer",
    arguments: [DAIRY.id],
    refusal: { kind: "offer_is_preferred", message: MESSAGE },
  });

  await page
    .getByRole("button", { name: "Supprimer l'offre Laiterie exemple, plaque de 1 kg" })
    .click();
  await dialog(page).getByRole("button", { name: "Supprimer l'offre" }).click();

  await expect(page.getByRole("alert")).toHaveText(
    "L'offre retenue ne peut pas être supprimée tant que l'article a d'autres offres : retiens-en d'abord une autre.",
  );
  await expect(offerLines(page)).toHaveCount(2);
  await keepScreen(page);
});

test("CPT-06.7 AC4: the deletion of an article something uses is refused, and the page names every offer as its line says it and every recipe by its name", async ({
  page,
}) => {
  const inPieces = aShownOffer()
    .withId("00000000-0000-4000-8000-0000000007b5")
    .from("Primeur exemple")
    .inAPack("20 pièces", "20 pièces")
    .withoutAPrice()
    .notPreferred()
    .build();
  await openTheArticle(page, "article-in-use", { ...OF_THE_MOCKUP, offers: [DAIRY, inPieces] });
  failCommand(page, {
    command: "deleteArticle",
    arguments: [BUTTER.id],
    refusal: {
      kind: "article_in_use",
      message: MESSAGE,
      data: {
        // As the core names them: an offer by its supplier and its pack as Purchasing says it.
        uses: [
          { kind: "offer", id: DAIRY.id, name: "Laiterie exemple, plaque, 1 kg" },
          { kind: "offer", id: inPieces.id, name: "Primeur exemple, 20 pieces" },
          { kind: "recipe", id: "00000000-0000-4000-8000-0000000007c2", name: "Tarte exemple" },
        ],
        // As the core writes them: each offer as its line says it, joined as French joins them.
        usesShown:
          "l'offre «\u202fLaiterie exemple, plaque de 1 kg\u202f», l'offre «\u202fPrimeur exemple, 20 pièces\u202f» et la recette «\u202fTarte exemple\u202f»",
      },
    },
  });

  await page.getByRole("button", { name: "Supprimer l'article" }).click();
  await expect(dialog(page)).toHaveAccessibleDescription(
    "L'article « Beurre doux 82 % » sera supprimé.",
  );
  await dialog(page).getByRole("button", { name: "Supprimer l'article" }).click();

  await expect(page.getByRole("alert")).toHaveText(
    "Cet article ne peut pas être supprimé tant que quelque chose l'utilise : l'offre « Laiterie exemple, plaque de 1 kg », l'offre « Primeur exemple, 20 pièces » et la recette « Tarte exemple ».",
  );
  await expect(page).toHaveURL(new RegExp(`/achats/articles/${BUTTER.id}$`, "u"));
  await keepScreen(page);
});

test("CPT-06.7 AC4: an article nothing uses is deleted after a confirmation, and the list of the articles opens", async ({
  page,
}) => {
  await openTheArticle(page, "article-deletion", { article: BUTTER });
  const deleted = answerCommand(page, {
    command: "deleteArticle",
    arguments: [BUTTER.id],
    answer: null,
  });
  answerCommand(page, {
    command: "listArticles",
    arguments: [{ search: "", type: null }],
    answer: {
      articles: [],
      count: 0,
      countShown: "0 article",
      keptShown: "0 article",
      withoutPriceShown: null,
    },
  });

  await page.getByRole("button", { name: "Supprimer l'article" }).click();
  await expect(dialog(page).getByRole("button", { name: "Annuler" })).toBeFocused();
  await dialog(page).getByRole("button", { name: "Supprimer l'article" }).click();

  await expect(page).toHaveURL(/\/achats$/u);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Achats");
  expect(deleted).toHaveLength(1);
});
