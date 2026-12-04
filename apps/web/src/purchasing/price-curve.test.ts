import { describe, expect, it } from "vitest";
import type { PriceStanding, ShownPurchasePrice } from "../api/bindings.ts";
import {
  aShownPrice,
  SHOWN_PRICES_OF_THE_MOCKUP,
  thePricesOfAnOffer,
} from "../testing/offer-prices-builder.ts";
import { CURVE_WIDTH, curveOf, LEAST_GAP, SIDE } from "./price-curve.ts";

// Examples: prices of a fictional offer as the core answers them, from the earliest, each with
// its standing and the numbers its point is drawn with: its days since 1 January 1970 and its
// amount in cents. The curve reads nothing else of a price, so the texts are left empty here.
const idOf = (place: number) => `00000000-0000-4000-8000-00000000070${place}`;

/** A price of an example as the curve reads it: its standing, its drawn day and amount. */
const drawn = (
  place: number,
  standing: PriceStanding,
  drawnDay: number,
  drawnAmount: number,
): ShownPurchasePrice =>
  aShownPrice(idOf(place), standing, ["", ""], ["", ""], [drawnDay, drawnAmount]);

/** The points of a curve: the standing of each price, its place along the width and its height. */
const pointsOf = (curve: ReturnType<typeof curveOf>) =>
  curve.points.map(({ price, x, y }) => [price.standing, x, y]);

// 30 November 2026, the day the examples are read on.
const NOVEMBER_30 = 20_787;

describe("the curve of the prices of an offer", () => {
  it("keeps two points a day apart at the least gap, so that their targets and labels never overlap", () => {
    // 12 and 13 November 2026, at 9,40 € and 9,60 €.
    const prices = thePricesOfAnOffer()
      .listing([drawn(1, "past", 20_769, 940), drawn(2, "current", 20_770, 960)])
      .build();

    const [first, second] = curveOf(prices).points;

    expect((second?.x ?? 0) - (first?.x ?? 0)).toBeGreaterThanOrEqual(LEAST_GAP);
    expect([first?.x, first?.y, second?.x, second?.y]).toEqual([26, 76, 72, 40]);
  });

  it("widens the drawing when its points do not fit in its width at the least gap", () => {
    // The first of each month from January to September 2026, at 9,08 € down to 9,00 €.
    const firsts = [20_454, 20_485, 20_513, 20_544, 20_574, 20_605, 20_635, 20_666, 20_697];
    const many = firsts.map((day, place) =>
      drawn(place, place === firsts.length - 1 ? "current" : "past", day, 908 - place),
    );

    const curve = curveOf(thePricesOfAnOffer().listing(many).build());

    expect(curve.width).toBeGreaterThan(CURVE_WIDTH);
    const places = curve.points.map(({ x }) => x);
    const gaps = places.slice(1).map((x, place) => x - (places[place] ?? 0));
    expect(Math.min(...gaps)).toBeGreaterThanOrEqual(LEAST_GAP);
    expect(Math.max(...places)).toBeLessThanOrEqual(curve.width - SIDE);
    expect(curve.width).toBe(420);
    expect(curve.points.map(({ x, y }) => [x, y])).toEqual(
      firsts.map((_, place) => [26 + place * 46, 40 + place * 4.5]),
    );
  });

  it("keeps the latest points inside the drawing when the days crowd them at its right edge", () => {
    // 5 January 2026, then each of the last four days to 30 November, from 9,20 € to 9,60 €.
    const crowded = [
      drawn(4, "past", 20_458, 920),
      drawn(3, "past", 20_784, 930),
      drawn(2, "past", 20_785, 940),
      drawn(1, "past", 20_786, 950),
      drawn(0, "current", NOVEMBER_30, 960),
    ];

    const curve = curveOf(thePricesOfAnOffer().listing(crowded).build());

    const places = curve.points.map(({ x }) => x);
    expect(curve.width).toBe(CURVE_WIDTH);
    expect(places[places.length - 1]).toBeLessThanOrEqual(curve.width - SIDE);
    expect(places[0]).toBeGreaterThanOrEqual(SIDE);
    const gaps = places.slice(1).map((x, place) => x - (places[place] ?? 0));
    expect(Math.min(...gaps)).toBeGreaterThanOrEqual(LEAST_GAP);
    expect(curve.points.map(({ x, y }) => [x, y])).toEqual([
      [26, 76],
      [136, 67],
      [182, 58],
      [228, 49],
      [274, 40],
    ]);
  });

  it("CPT-23.5 AC5: places and heights the points as the numbers the core draws them with", () => {
    const { ofSeptember, ofOctober, ofNovember } = SHOWN_PRICES_OF_THE_MOCKUP;

    const mockup = curveOf(thePricesOfAnOffer().build());
    expect(pointsOf(mockup)).toEqual([
      ["past", 26, 76],
      ["past", 105.8, 64],
      ["current", 222.7, 40],
    ]);
    expect([mockup.width, mockup.counted, mockup.waiting]).toEqual([
      300,
      "M26 76 H105.8 V64 H222.7 V40 H274",
      undefined,
    ]);

    // 9,60 € from 1 December 2026, the day after the one the prices are read on.
    const waiting = curveOf(
      thePricesOfAnOffer()
        .listing([ofSeptember, ofOctober, ofNovember, drawn(4, "waiting", 20_788, 960)])
        .build(),
    );
    expect(pointsOf(waiting)).toEqual([
      ["past", 26, 76],
      ["past", 104.9, 67.7],
      ["current", 220.5, 51.1],
      ["waiting", 274, 40],
    ]);
    expect([waiting.counted, waiting.waiting]).toEqual([
      "M26 76 H104.9 V67.7 H220.5 V51.1 H247.3",
      "M247.3 51.1 H274 V40",
    ]);

    const one = curveOf(thePricesOfAnOffer().listing([ofNovember]).build());
    expect(one.points.map(({ x, y }) => [x, y])).toEqual([[26, 58]]);
    expect([one.counted, one.waiting]).toEqual([undefined, undefined]);
  });

  it("CPT-23.5 AC5: lays out the very numbers the core answers in the test of its prices", () => {
    // The numbers `cpt_23_5_ac2_answers_each_price_from_the_earliest_…` of
    // src-tauri/tests/prices_operations.rs asserts: 2 October and 12 November 2025, and 3 March
    // 2026, which waits, read on 2 March 2026.
    const ofTheCore = curveOf(
      thePricesOfAnOffer()
        .listing([
          drawn(1, "past", 20_363, 8450),
          drawn(2, "current", 20_404, 8900),
          drawn(3, "waiting", 20_515, 50_050),
        ])
        .on("2026-03-02", 20_514, "2 mars 2026")
        .build(),
    );

    expect(pointsOf(ofTheCore)).toEqual([
      ["past", 26, 76],
      ["current", 92.9, 75.6],
      ["waiting", 274, 40],
    ]);
    expect([ofTheCore.width, ofTheCore.counted, ofTheCore.waiting]).toEqual([
      300,
      "M26 76 H92.9 V75.6 H183.5",
      "M183.5 75.6 H274 V40",
    ]);
  });
});
