import type * as Bindings from "../api/bindings.ts";
import type { OfferPrices, PurchasePrice } from "./offer-prices.ts";

// The geometry of the chart of the prices of an offer, Prune A's `PriceChart`. The numbers the
// core draws each price with, its day and its amount, are placed here for drawing only: no number
// of it is ever shown.

/** The width of the chart in the inspector, and its height: Prune A's 304 by 132. */
export const CHART_WIDTH = 304;
export const CHART_HEIGHT = 132;
// The share of the span of the amounts left above the highest and under the lowest, so that no
// step touches the labels of the values or of the days.
const MARGIN_OF_THE_AMOUNTS = 0.2;
// The margin around one amount alone, or amounts all equal: a step in the middle of the height.
const MARGIN_OF_ONE_AMOUNT = 10;

/** Where a price stands in time, as the core says it: past, the current one, or one that waits. */
export const PriceStanding = {
  Past: "past",
  Current: "current",
  Waiting: "waiting",
} as const satisfies Record<string, Bindings.PriceStanding>;

/** A price as the chart places it: its day from the first price, and its amount drawn. */
export type ChartPoint = {
  readonly price: PurchasePrice;
  readonly day: number;
  readonly value: number;
};

/** The chart: its points from the earliest, the amounts its height spans and the days its width. */
export type Chart = {
  readonly points: readonly [ChartPoint, ...ChartPoint[]];
  readonly min: number;
  readonly max: number;
  readonly days: number;
};

/**
 * The chart of the prices of an offer, listed from the earliest as the core answers them: a point
 * per price, placed by the numbers the core draws its day and its amount with; the width runs from
 * the first price to today, or to a price that waits past it; the height spans the amounts with a
 * margin. Nothing for an offer without a price.
 */
export function chartOf(read: OfferPrices): Chart | undefined {
  const [first, ...others] = read.prices;
  if (first === undefined) {
    return undefined;
  }
  const pointOf = (price: PurchasePrice): ChartPoint => ({
    price,
    day: price.drawnDay - first.drawnDay,
    value: price.drawnAmount,
  });
  const points: [ChartPoint, ...ChartPoint[]] = [pointOf(first), ...others.map(pointOf)];
  const amounts = points.map(({ value }) => value);
  const [lowest, highest] = [Math.min(...amounts), Math.max(...amounts)];
  const margin =
    highest === lowest ? MARGIN_OF_ONE_AMOUNT : (highest - lowest) * MARGIN_OF_THE_AMOUNTS;
  const lastDay = Math.max(...points.map(({ day }) => day), read.drawnToday - first.drawnDay);
  return {
    points,
    min: lowest - margin,
    max: highest + margin,
    days: Math.max(lastDay, 1),
  };
}
