import { describe, expect, it } from "vitest";
import type { PriceStanding, ShownPurchasePrice } from "../api/bindings.ts";
import {
  aShownPrice,
  SHOWN_PRICES_OF_THE_MOCKUP,
  thePricesOfAnOffer,
} from "../testing/offer-prices-builder.ts";
import { chartOf } from "./price-curve.ts";

// Examples: prices of a fictional offer as the core answers them, from the earliest, each with
// its standing and the numbers its point is drawn with: its days since 1 January 1970 and its
// amount in cents. The chart reads nothing else of a price, so the texts are left empty here.
const idOf = (place: number) => `00000000-0000-4000-8000-00000000070${place}`;

/** A price of an example as the chart reads it: its standing, its drawn day and amount. */
const drawn = (
  place: number,
  standing: PriceStanding,
  drawnDay: number,
  drawnAmount: number,
): ShownPurchasePrice =>
  aShownPrice(idOf(place), standing, ["", ""], ["", ""], [drawnDay, drawnAmount]);

/** The points of a chart: the standing of each price, its day and its amount. */
const pointsOf = (chart: ReturnType<typeof chartOf>) =>
  chart?.points.map(({ price, day, value }) => [price.standing, day, value]);

describe("the chart of the prices of an offer", () => {
  it("CPT-25.20: places the prices of the mockup from the first one to today, the amounts spanned with a margin", () => {
    const chart = chartOf(thePricesOfAnOffer().build());

    // 4 September, 2 October and 12 November 2026, read on 30 November.
    expect(pointsOf(chart)).toEqual([
      ["past", 0, 895],
      ["past", 28, 910],
      ["current", 69, 940],
    ]);
    expect([chart?.days, chart?.min, chart?.max]).toEqual([87, 886, 949]);
  });

  it("CPT-25.20: runs the width on to a price that waits past today", () => {
    const { ofSeptember, ofNovember } = SHOWN_PRICES_OF_THE_MOCKUP;
    // 9,60 € from 2 December 2026, two days after the one the prices are read on.
    const chart = chartOf(
      thePricesOfAnOffer()
        .listing([ofSeptember, ofNovember, drawn(4, "waiting", 20_789, 960)])
        .build(),
    );

    expect(chart?.days).toBe(89);
    expect(pointsOf(chart)?.at(-1)).toEqual(["waiting", 89, 960]);
  });

  it("CPT-25.20: draws one price alone in the middle of the height, and nothing without a price", () => {
    const one = chartOf(
      thePricesOfAnOffer().listing([SHOWN_PRICES_OF_THE_MOCKUP.ofNovember]).build(),
    );
    expect([one?.min, one?.max, one?.days]).toEqual([930, 950, 18]);

    // A price dated today, read today: the width is never nothing.
    const today = chartOf(
      thePricesOfAnOffer()
        .listing([drawn(1, "current", 20_787, 940)])
        .build(),
    );
    expect(today?.days).toBe(1);

    expect(chartOf(thePricesOfAnOffer().none().build())).toBeUndefined();
  });
});
