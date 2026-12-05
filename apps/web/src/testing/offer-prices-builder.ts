import type {
  PriceStanding,
  PurchasePrice,
  ShownPurchasePrice,
  ShownPurchasePrices,
} from "../api/bindings.ts";

// The offer of the example: the preferred offer of the butter of the mockup (shown-offer-builder.ts).
const OFFER_ID = "00000000-0000-4000-8000-0000000007b1";

/**
 * An example price of the offer as the core holds it and answers its addition or its correction:
 * its identifier, its day and the amount of its pack in cents.
 */
export function aPrice(id: string, date: string, cents: number): PurchasePrice {
  return {
    id,
    offerId: OFFER_ID,
    date,
    amount: { numerator: `${cents}`, denominator: "100" },
  };
}

/**
 * An example price as the core writes it for the panel, each value given as the core answers it:
 * its amount and its value in a field (`9,40 €`, `9,40`), its day and its day of the year
 * (`12 nov. 2026`, `12 nov.`), and the numbers its point is drawn with, its days since 1 January
 * 1970 and its amount in cents.
 */
export function aShownPrice(
  id: string,
  standing: PriceStanding,
  [amount, value]: readonly [string, string],
  [day, dayOfTheYear]: readonly [string, string],
  [drawnDay, drawnAmount]: readonly [number, number],
): ShownPurchasePrice {
  return { id, standing, amount, value, day, dayOfTheYear, drawnDay, drawnAmount };
}

/** A price of an example standing otherwise, as the core says it after a change. */
export function standing(price: ShownPurchasePrice, as: PriceStanding): ShownPurchasePrice {
  return { ...price, standing: as };
}

const ID_OF = {
  ofNovember: "00000000-0000-4000-8000-0000000007c3",
  ofOctober: "00000000-0000-4000-8000-0000000007c2",
  ofSeptember: "00000000-0000-4000-8000-0000000007c1",
} as const;

/** The three prices of the mockup as the core holds them: 9,40 €, 9,10 € and 8,95 € a plaque. */
export const PRICES_OF_THE_MOCKUP = {
  ofNovember: aPrice(ID_OF.ofNovember, "2026-11-12", 940),
  ofOctober: aPrice(ID_OF.ofOctober, "2026-10-02", 910),
  ofSeptember: aPrice(ID_OF.ofSeptember, "2026-09-04", 895),
} as const;

/** The three prices of the mockup as the core writes them, the latest current, on 30 November. */
export const SHOWN_PRICES_OF_THE_MOCKUP = {
  ofSeptember: aShownPrice(
    ID_OF.ofSeptember,
    "past",
    ["8,95 €", "8,95"],
    ["4 sept. 2026", "4 sept."],
    [20_700, 895],
  ),
  ofOctober: aShownPrice(
    ID_OF.ofOctober,
    "past",
    ["9,10 €", "9,10"],
    ["2 oct. 2026", "2 oct."],
    [20_728, 910],
  ),
  ofNovember: aShownPrice(
    ID_OF.ofNovember,
    "current",
    ["9,40 €", "9,40"],
    ["12 nov. 2026", "12 nov."],
    [20_769, 940],
  ),
} as const;

/**
 * The prices of an offer as the command `listPurchasePricesOfOffer` answers them, valid as it is:
 * the three prices of the mockup from the earliest, the latest current, on 30 November 2026 at
 * the venue. Every value is given as the core writes it.
 * `thePricesOfAnOffer().listing([ofOctober, standing(ofNovember, "past"), ofToday]).build()`.
 */
export function thePricesOfAnOffer(): OfferPricesBuilder {
  return new OfferPricesBuilder();
}

class OfferPricesBuilder {
  #prices: ShownPurchasePrices = {
    prices: [
      SHOWN_PRICES_OF_THE_MOCKUP.ofSeptember,
      SHOWN_PRICES_OF_THE_MOCKUP.ofOctober,
      SHOWN_PRICES_OF_THE_MOCKUP.ofNovember,
    ],
    today: "2026-11-30",
    todayShown: "30 nov. 2026",
    drawnToday: 20_787,
  };

  /** The prices, from the earliest, each with its standing, as the core answers them. */
  listing(prices: readonly ShownPurchasePrice[]): this {
    this.#prices = { ...this.#prices, prices: [...prices] };
    return this;
  }

  /** No price at all. */
  none(): this {
    this.#prices = { ...this.#prices, prices: [] };
    return this;
  }

  /** Today at the venue, and the number the core draws it at. */
  on(today: string, drawnToday: number, todayShown: string): this {
    this.#prices = { ...this.#prices, today, drawnToday, todayShown };
    return this;
  }

  build(): ShownPurchasePrices {
    return this.#prices;
  }
}
