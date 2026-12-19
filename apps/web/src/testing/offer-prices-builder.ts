import type {
  MarkOfTheAxis,
  PriceChange,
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
 * 1970 and its amount in the unit of the figure in hundredths of a cent; then, when they are not
 * those of a pack of 1 kg the first of its offer, its amount in the unit of the figure, its day
 * beside a figure and its change from the price before.
 */
export function aShownPrice(
  id: string,
  standing: PriceStanding,
  [amount, value]: readonly [string, string],
  [day, dayOfTheYear]: readonly [string, string],
  [drawnDay, drawnShown]: readonly [number, number],
  {
    shown = amount,
    dayBeside = dayOfTheYear,
    change = null,
  }: { shown?: string; dayBeside?: string; change?: PriceChange | null } = {},
): ShownPurchasePrice {
  return {
    id,
    standing,
    amount,
    value,
    day,
    dayOfTheYear,
    dayBeside,
    shown,
    change,
    drawnDay,
    drawnShown,
    source: null,
  };
}

/** A change of a price as the core writes it: its way, its amount and its percentage. */
export function aChange(
  way: PriceChange["way"],
  amount: string,
  percent: string | null,
): PriceChange {
  return { way, amount, percent };
}

/** A day the axis may mark, as the core writes it. */
export function aMark(
  drawnDay: number,
  [day, month, monthOfTheYear]: readonly [string, string, string],
  [isFirstOfAMonth, drawnYear]: readonly [boolean, number],
): MarkOfTheAxis {
  return { drawnDay, day, month, monthOfTheYear, isFirstOfAMonth, drawnYear };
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
    [20_700, 89_500],
  ),
  ofOctober: aShownPrice(
    ID_OF.ofOctober,
    "past",
    ["9,10 €", "9,10"],
    ["2 oct. 2026", "2 oct."],
    [20_728, 91_000],
    { change: aChange("more", "+0,15\u00a0€", "+1,7\u00a0%") },
  ),
  ofNovember: aShownPrice(
    ID_OF.ofNovember,
    "current",
    ["9,40 €", "9,40"],
    ["12 nov. 2026", "12 nov."],
    [20_769, 94_000],
    { change: aChange("more", "+0,30\u00a0€", "+3,3\u00a0%") },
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
    countShown: "3",
    per: "kg",
    today: "2026-11-30",
    todayShown: "30 nov. 2026",
    drawnToday: 20_787,
    marks: [
      aMark(20_711, ["15 sept.", "sept.", "sept. 2026"], [false, 2026]),
      aMark(20_727, ["1 oct.", "oct.", "oct. 2026"], [true, 2026]),
      aMark(20_741, ["15 oct.", "oct.", "oct. 2026"], [false, 2026]),
      aMark(20_758, ["1 nov.", "nov.", "nov. 2026"], [true, 2026]),
      aMark(20_772, ["15 nov.", "nov.", "nov. 2026"], [false, 2026]),
    ],
  };

  /**
   * The prices, from the earliest, each with its standing, as the core answers them, and how many
   * they are, written.
   */
  listing(prices: readonly ShownPurchasePrice[], countShown = `${prices.length}`): this {
    this.#prices = { ...this.#prices, prices: [...prices], countShown };
    return this;
  }

  /** The word of the unit of the figure, `null` for a pack that does not convert. */
  per(per: string | null): this {
    this.#prices = { ...this.#prices, per };
    return this;
  }

  /** The days the axis may mark, as the core writes them. */
  marking(marks: readonly MarkOfTheAxis[]): this {
    this.#prices = { ...this.#prices, marks: [...marks] };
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
