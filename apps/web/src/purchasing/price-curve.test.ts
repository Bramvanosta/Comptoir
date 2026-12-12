import { describe, expect, it } from "vitest";
import type { PriceStanding, ShownPurchasePrice } from "../api/bindings.ts";
import {
  aMark,
  aShownPrice,
  SHOWN_PRICES_OF_THE_MOCKUP,
  thePricesOfAnOffer,
} from "../testing/offer-prices-builder.ts";
import { chartOf, hasPeriods, Period } from "./price-curve.ts";

// Examples: prices of a fictional offer as the core answers them, from the earliest, each with
// its standing and the numbers its point is drawn with: its days since 1 January 1970 and its
// amount in hundredths of a cent. The chart reads nothing else of a price, so the texts are left
// empty here.
const idOf = (place: number) => `00000000-0000-4000-8000-0000000007${`${place}`.padStart(2, "0")}`;

/** A price of an example as the chart reads it: its standing, its drawn day and amount. */
const drawn = (
  place: number,
  standing: PriceStanding,
  drawnDay: number,
  drawnShown: number,
): ShownPurchasePrice =>
  aShownPrice(idOf(place), standing, ["", ""], ["", ""], [drawnDay, drawnShown]);

/** The points of a chart: the standing of each price, its day, its amount, and if carried in. */
const pointsOf = (chart: ReturnType<typeof chartOf>) =>
  chart?.points.map(({ price, day, value, isCarried }) => [price.standing, day, value, isCarried]);

describe("the chart of the prices of an offer", () => {
  it("CPT-25.20: places the prices of the mockup from the first one to today, the current one known", () => {
    const chart = chartOf(thePricesOfAnOffer().build());

    // 4 September, 2 October and 12 November 2026, read on 30 November.
    expect(pointsOf(chart)).toEqual([
      ["past", 0, 89_500, false],
      ["past", 28, 91_000, false],
      ["current", 69, 94_000, false],
    ]);
    expect([chart?.days, chart?.today, chart?.current]).toEqual([87, 87, 2]);
  });

  it("CPT-25.20: runs the width on to a price that waits past today, the current one still the core's", () => {
    const { ofSeptember, ofNovember } = SHOWN_PRICES_OF_THE_MOCKUP;
    // 9,60 € from 2 December 2026, two days after the one the prices are read on.
    const chart = chartOf(
      thePricesOfAnOffer()
        .listing([ofSeptember, ofNovember, drawn(4, "waiting", 20_789, 96_000)])
        .build(),
    );

    expect([chart?.days, chart?.today, chart?.current]).toEqual([89, 87, 1]);
    expect(pointsOf(chart)?.at(-1)).toEqual(["waiting", 89, 96_000, false]);
  });

  it("CPT-25.20: a price dated today, read today, spans a day, and there is no chart without a price", () => {
    const today = chartOf(
      thePricesOfAnOffer()
        .listing([drawn(1, "current", 20_787, 94_000)])
        .build(),
    );
    expect(today?.days).toBe(1);

    expect(chartOf(thePricesOfAnOffer().none().build())).toBeUndefined();
  });

  it("Recette rc.5, entry 32: the axis of a short span marks the months after the first price, the first with its year", () => {
    const chart = chartOf(thePricesOfAnOffer().build());

    // 87 days: the months, oct. the first with its year; 15 Sept. would be too near the edge.
    expect(chart?.ticks).toEqual([
      { day: 27, text: "oct. 2026" },
      { day: 58, text: "nov." },
    ]);
  });

  it("Recette rc.5, entry 32: the axis of a span of 75 days or less marks the first and the fifteenth of the months, by their day", () => {
    const { ofOctober, ofNovember } = SHOWN_PRICES_OF_THE_MOCKUP;
    const chart = chartOf(thePricesOfAnOffer().listing([ofOctober, ofNovember]).build());

    // 2 October to 30 November: 59 days, 15 Oct., 1 Nov. and 15 Nov. (1 Oct. is before the first).
    expect(chart?.ticks.map(({ text }) => text)).toEqual(["15 oct.", "1 nov.", "15 nov."]);
  });

  it("Recette rc.5, entry 32: a long history is chosen by period, which carries in the price in effect on its first day", () => {
    // Every 60 days from 30 November 2024, read on 30 November 2026: thirteen prices.
    const prices = Array.from({ length: 13 }, (_, place) =>
      drawn(place, place === 12 ? "current" : "past", 20_057 + place * 60, 90_000 + place * 100),
    );
    const marks = Array.from({ length: 23 }, (_, place) =>
      aMark(
        20_088 + place * 30,
        [`1 m${place}`, `m${place}`, `m${place} y`],
        [true, place < 13 ? 2025 : 2026],
      ),
    );
    const read = thePricesOfAnOffer().listing(prices).marking(marks).build();

    expect(hasPeriods(read)).toBe(true);
    const year = chartOf(read, Period.OneYear);
    // From 30 November 2025: the price of 27 November 2025 carried in, then the six after it.
    expect(pointsOf(year)?.slice(0, 2)).toEqual([
      ["past", 0, 90_600, true],
      ["past", 55, 90_700, false],
    ]);
    expect(year?.points).toHaveLength(7);
    expect(year?.days).toBe(365);
    // Four marks at most, the latest kept, the first with its year and each that starts another.
    const ticks = year?.ticks.map(({ text }) => text) ?? [];
    expect(ticks.length).toBeLessThanOrEqual(4);
    expect(ticks.at(-1)).toBe("m22");
    expect(ticks[0]).toMatch(/ y$/);
    expect(chartOf(read, Period.All)?.points).toHaveLength(13);
    expect(chartOf(read, Period.SixMonths)?.days).toBe(183);
  });

  it("CPT-15.12: the marks of the axis are kept from the edges at the width the chart is drawn at", () => {
    // 100 days to today, 30 November 2026: a price on the first day, the current one after it,
    // and the first of two months, 50 and 95 days after the first price.
    const read = thePricesOfAnOffer()
      .listing([drawn(1, "past", 20_687, 90_000), drawn(2, "current", 20_700, 94_000)])
      .marking([
        aMark(20_737, ["1 oct.", "oct.", "oct. 2026"], [true, 2026]),
        aMark(20_782, ["1 nov.", "nov.", "nov. 2026"], [true, 2026]),
      ])
      .build();

    // At the inspector's 304, the mark of day 95 stands 281 from the start, within 22 of the end
    // only past 282: kept. At the report's 280, it stands 258.5, past 258: left out.
    expect(chartOf(read)?.ticks).toEqual([
      { day: 50, text: "oct. 2026" },
      { day: 95, text: "nov." },
    ]);
    expect(chartOf(read, Period.All, 280)?.ticks).toEqual([{ day: 50, text: "oct. 2026" }]);
  });

  it("Recette rc.5, entry 32: a history of three prices, or over six months alone, has no period to choose", () => {
    expect(hasPeriods(thePricesOfAnOffer().build())).toBe(false);
  });
});
