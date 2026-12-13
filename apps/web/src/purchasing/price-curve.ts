import type * as Bindings from "../api/bindings.ts";
import type { OfferPrices, PurchasePrice } from "./offer-prices.ts";

// The geometry of the chart of the prices of an offer, Prune A's `PriceChart` as Bram validated it
// at the acceptance of 0.1.0-rc.5 (entry 32). The numbers the core draws each price with, its day
// and its amount in the unit of the figure, are placed here for drawing only: no number of it is
// ever shown, and every text is the core's.

/** The width of the chart in the inspector, its column, and its height (mockup: 124). */
export const CHART_WIDTH = 304;
export const CHART_HEIGHT = 124;
// The margins of the steps of `PriceChart`, which the marks of the axis are placed by.
const CHART_START = 2;
const CHART_END = 8;
// A mark of the axis this close to an edge is left out: its text would leave the chart.
const MARK_FROM_AN_EDGE = 22;
// The axis marks four days at most.
const MOST_MARKS = 4;
// Up to this span the axis marks the first and the fifteenth of each month, past it the months.
const DAYS_MARKED_BY_THE_DAY = 75;

/** Where a price stands in time, as the core says it: past, the current one, or one that waits. */
export const PriceStanding = {
  Past: "past",
  Current: "current",
  Waiting: "waiting",
} as const satisfies Record<string, Bindings.PriceStanding>;

/** How a price changed from the one before it, as the core says it. */
export const PriceWay = {
  Less: "less",
  More: "more",
  Same: "same",
} as const satisfies Record<string, Bindings.DifferenceWay>;

/** The span of the prices the chart shows: the last six months, the last year, or every price. */
export const Period = { SixMonths: "six-months", OneYear: "one-year", All: "all" } as const;
export type Period = (typeof Period)[keyof typeof Period];

// The days of each period back from today.
const DAYS_OF = { [Period.SixMonths]: 183, [Period.OneYear]: 365 } as const;

/** From this many prices the section draws them on a chart; below, a line says the change. */
export const PRICES_DRAWN = 3;
/** Past this many prices the section lists the last ones under the chart. */
export const PRICES_LISTED = 3;
/** The period the chart opens on when the history is long enough to be chosen from. */
export const FIRST_PERIOD = Period.OneYear;

/** A price as the chart places it: its day from the first day of the chart, its amount drawn. */
export type ChartPoint = {
  readonly price: PurchasePrice;
  readonly day: number;
  readonly value: number;
  /** The price in effect on the first day of a period, which took effect before it. */
  readonly isCarried: boolean;
};

/** A day the axis marks: its day from the first day of the chart, and its text. */
export type ChartTick = { readonly day: number; readonly text: string };

/** The chart: its points from the earliest, the current one among them, its days and its marks. */
export type Chart = {
  readonly points: readonly [ChartPoint, ...ChartPoint[]];
  readonly current: number;
  readonly days: number;
  readonly today: number;
  readonly ticks: readonly ChartTick[];
};

/**
 * Whether the history is long enough to choose its period: more prices than the list under the
 * chart shows, the first of them more than six months before today.
 */
export function hasPeriods(read: OfferPrices): boolean {
  const [first] = read.prices;
  return (
    first !== undefined &&
    read.prices.length > PRICES_LISTED &&
    read.drawnToday - first.drawnDay > DAYS_OF[Period.SixMonths]
  );
}

/**
 * The chart of the prices of an offer over a period, listed from the earliest as the core answers
 * them: the price in effect on the first day of the period, carried in, then a point per price
 * after it; the width runs to today, or to a price that waits past it. Nothing for an offer
 * without a price. The marks of the axis are chosen for the width it is drawn at, the
 * inspector's by default.
 */
export function chartOf(
  read: OfferPrices,
  period: Period = Period.All,
  width: number = CHART_WIDTH,
): Chart | undefined {
  const [first] = read.prices;
  if (first === undefined) {
    return undefined;
  }
  const start =
    period === Period.All
      ? first.drawnDay
      : Math.max(first.drawnDay, read.drawnToday - DAYS_OF[period]);
  // The last price on or before the first day, then those after it.
  const before = read.prices.filter((price) => price.drawnDay <= start);
  const carried = before[before.length - 1] ?? first;
  const after = read.prices.filter((price) => price.drawnDay > start);
  const pointOf = (price: PurchasePrice): ChartPoint => ({
    price,
    day: price.drawnDay - start,
    value: price.drawnShown,
    isCarried: false,
  });
  const points: [ChartPoint, ...ChartPoint[]] = [
    { ...pointOf(carried), day: 0, isCarried: carried.drawnDay < start },
    ...after.map(pointOf),
  ];
  const isCurrent = ({ price }: ChartPoint): boolean => price.standing === PriceStanding.Current;
  const current = points.findIndex(isCurrent);
  const lastDay = Math.max(...points.map(({ day }) => day), read.drawnToday - start);
  const days = Math.max(lastDay, 1);
  return {
    points,
    current: current === -1 ? points.length - 1 : current,
    days,
    today: read.drawnToday - start,
    ticks: ticksOf(read.marks, start, read.drawnToday, days, width),
  };
}

/**
 * The days the axis marks between the first day and today, four at most and the latest kept: the
 * first and the fifteenth of the months of a short span, by their day; the months of a longer one,
 * the first with its year and each that starts another year.
 */
function ticksOf(
  marks: readonly Bindings.MarkOfTheAxis[],
  start: number,
  today: number,
  days: number,
  width: number,
): ChartTick[] {
  const isByTheDay = today - start <= DAYS_MARKED_BY_THE_DAY;
  const x = (day: number): number => CHART_START + (day / days) * (width - CHART_START - CHART_END);
  const candidates = marks.filter(
    (mark) =>
      mark.drawnDay > start &&
      mark.drawnDay <= today &&
      (isByTheDay || mark.isFirstOfAMonth) &&
      x(mark.drawnDay - start) >= MARK_FROM_AN_EDGE &&
      x(mark.drawnDay - start) <= width - MARK_FROM_AN_EDGE,
  );
  const step = Math.max(1, Math.ceil(candidates.length / MOST_MARKS));
  const chosen = candidates.filter((_, place) => (candidates.length - 1 - place) % step === 0);
  return chosen.map((mark, place) => {
    const yearBefore = chosen[place - 1]?.drawnYear;
    const text = isByTheDay
      ? mark.day
      : yearBefore === mark.drawnYear
        ? mark.month
        : mark.monthOfTheYear;
    return { day: mark.drawnDay - start, text };
  });
}
