import type { ArticleUses } from "../api/bindings.ts";
import { anArticle } from "./article-builder.ts";
import type { ArticleHeld } from "./article-page-answered.ts";
import { CHOCOLATE, FLOUR } from "./articles-of-the-mockup.ts";
import { aShownPrice, thePricesOfAnOffer } from "./offer-prices-builder.ts";
import { aShownOffer, more } from "./shown-offer-builder.ts";
import { aShownVariant } from "./shown-variant-builder.ts";

// The fictional articles of the mockups of the variants (J of the acceptance of 0.1.0-rc.5), as
// the core answers them: the dark chocolate and its three variants, 64 % for the article with two
// offers, 50 % without offer and 70 % with one; the flour and its one offer, before its variants.

export const SIXTY_FOUR = aShownVariant().build();
export const FIFTY = aShownVariant()
  .withId("00000000-0000-4000-8000-0000000009a2")
  .named("50 %")
  .notForTheArticle()
  .offering(0)
  .build();
export const SEVENTY = aShownVariant()
  .withId("00000000-0000-4000-8000-0000000009a3")
  .named("70 %")
  .notForTheArticle()
  .offering(1)
  .pricedAt("19,40 € / kg")
  .build();

export const SUPERMARKET_64 = aShownOffer()
  .withId("00000000-0000-4000-8000-0000000007d1")
  .from("Supermarché exemple")
  .inAPack("sachet de 1 kg", "Sachet de 1 kg")
  .heldAs("1", "kilogram", "sachet")
  .pricedAt("13,95 €")
  .unitPricedAt("13,95 € / kg", "20 nov. 2026")
  .detailed({ brand: "Marque exemple", range: "Dessert 64 %" })
  .ofVariant(SIXTY_FOUR.id, true)
  .build();
export const WHOLESALER_64 = aShownOffer()
  .withId("00000000-0000-4000-8000-0000000007d2")
  .from("Grossiste exemple")
  .inAPack("carton de 5 kg", "Carton de 5 kg")
  .heldAs("5", "kilogram", "carton")
  .pricedAt("74,00 €")
  .unitPricedAt("14,80 € / kg", "3 nov. 2026")
  .differing(more("6,1", "0,85 €"))
  .notPreferred()
  .ofVariant(SIXTY_FOUR.id)
  .build();
export const DELICATESSEN_70 = aShownOffer()
  .withId("00000000-0000-4000-8000-0000000007d3")
  .from("Épicerie fine exemple")
  .inAPack("seau de 3 kg", "Seau de 3 kg")
  .heldAs("3", "kilogram", "seau")
  .pricedAt("58,20 €")
  .unitPricedAt("19,40 € / kg", "20 nov. 2026")
  .differing(more("39,1", "5,45 €"))
  .detailed({ range: "Guanaja 70 %", label: "pistoles" })
  .notPreferred()
  .ofVariant(SEVENTY.id, true)
  .build();

/** The recipes an article is used in, as the core names them and counts them, after its offers. */
const usesOf = (
  offers: readonly { readonly id: string; readonly supplier: { readonly name: string } }[],
  recipes: readonly string[],
): ArticleUses => ({
  uses: [
    ...offers.map(({ id, supplier }) => ({ kind: "offer" as const, id, name: supplier.name })),
    ...recipes.map((name, index) => ({
      kind: "recipe" as const,
      id: `00000000-0000-4000-8000-00000000c0${index}0`,
      name,
    })),
  ],
  recipesShown: `${recipes.length} recettes`,
  offersShown: `${offers.length} ${offers.length < 2 ? "offre" : "offres"}`,
});

/** The price of a preferred offer, its one price, current, as the core writes it on 30 November. */
const itsPriceAlone = (
  written: readonly [string, string],
  day: readonly [string, string],
  drawn: readonly [number, number],
) =>
  thePricesOfAnOffer()
    .listing([aShownPrice("00000000-0000-4000-8000-0000000007c8", "current", written, day, drawn)])
    .build();

// The dark chocolate, in the place of the chocolate of the list of the mockup.
export const DARK_CHOCOLATE = {
  ...anArticle()
    .withId(CHOCOLATE.id)
    .named("Chocolat noir")
    .withVariants([SIXTY_FOUR, FIFTY, SEVENTY])
    .build(),
  icon: "chocolat",
};
export const THE_DARK_CHOCOLATE: ArticleHeld = {
  article: DARK_CHOCOLATE,
  offers: [SUPERMARKET_64, DELICATESSEN_70, WHOLESALER_64],
  prices: itsPriceAlone(["13,95 €", "13,95"], ["20 nov. 2026", "20 nov."], [20_777, 139_500]),
  uses: usesOf(
    [SUPERMARKET_64, DELICATESSEN_70, WHOLESALER_64],
    [
      "Tartelette citron meringuée",
      "Cookie chocolat noisette",
      "Entremets trois chocolats",
      "Mousse au chocolat",
      "Ganache montée",
    ],
  ),
};

// The flour, in the place of the flour of the list of the mockup, its one offer from the mill.
export const MILL = aShownOffer()
  .withId("00000000-0000-4000-8000-0000000007d4")
  .from("Minoterie exemple")
  .inAPack("sac de 25 kg", "Sac de 25 kg")
  .heldAs("25", "kilogram", "sac")
  .pricedAt("23,00 €")
  .unitPricedAt("0,92 € / kg", "3 nov. 2026")
  .detailed({ label: "T55" })
  .build();
export const PLAIN_FLOUR = {
  ...anArticle().withId(FLOUR.id).named("Farine").build(),
  icon: "farine",
};
export const THE_FLOUR: ArticleHeld = {
  article: PLAIN_FLOUR,
  offers: [MILL],
  prices: itsPriceAlone(["23,00 €", "23,00"], ["3 nov. 2026", "3 nov."], [20_760, 230_000]),
  uses: usesOf(
    [MILL],
    [
      "Pâte sucrée",
      "Pâte brisée",
      "Financier noisette",
      "Cookie chocolat noisette",
      "Madeleine",
      "Sablé breton",
      "Pâte à choux",
      "Cake citron",
      "Brioche",
    ],
  ),
};
// Its two variants once created: T55, which its offer went into, and T45, without offer.
export const T55 = aShownVariant()
  .withId("00000000-0000-4000-8000-0000000009b1")
  .named("T55")
  .offering(1)
  .pricedAt("0,92 € / kg")
  .build();
export const T45 = aShownVariant()
  .withId("00000000-0000-4000-8000-0000000009b2")
  .named("T45")
  .notForTheArticle()
  .offering(0)
  .build();
