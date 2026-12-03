import type * as Bindings from "../api/bindings.ts";
import type { OfferPrices, PurchasePrice } from "./offer-prices.ts";

// The geometry of the curve of the prices of an offer, in the units of its drawing. The numbers
// the core draws each price with, its day and its amount, are scaled here for drawing only: no
// number of it is ever shown.

/** The width of the drawing when its points fit in it, and its height. */
export const CURVE_WIDTH = 300;
export const CURVE_HEIGHT = 118;
// The room left and right of the first and of the last point, for the labels centred on them.
export const SIDE = 26;
// The highest and the lowest a point is drawn at: above, the label of an amount, clear of the
// round target of the point; below, its target, then the label of a day.
const TOP = 40;
const BOTTOM = 76;
// The least distance between two points: the target of a point and its labels never overlap
// those of the next.
export const LEAST_GAP = 46;
// A tenth of a unit: finer than a pixel of the drawing, and an attribute short to read.
const drawn = (value: number): number => Math.round(value * 10) / 10;

/** Where a price stands in time, as the core says it: past, the current one, or one that waits. */
export const PriceStanding = {
  Past: "past",
  Current: "current",
  Waiting: "waiting",
} as const satisfies Record<string, Bindings.PriceStanding>;

/** A price as the curve draws it: its point. */
export type CurvePoint = {
  readonly price: PurchasePrice;
  readonly x: number;
  readonly y: number;
};

/** The curve: its points from the earliest to the latest, its lines, and its width. */
export type Curve = {
  readonly points: readonly CurvePoint[];
  /** The steps of the prices that counted, to today: a price holds until the next one. */
  readonly counted: string | undefined;
  /** The steps of the prices that wait, from today. */
  readonly waiting: string | undefined;
  readonly width: number;
};

/** The last of a list, or nothing when it is empty. */
function lastOf<Item>(items: readonly Item[]): Item | undefined {
  return items[items.length - 1];
}

/** The places of the points along the width, by their days, no two closer than the least gap. */
function placesAlong(days: readonly number[], today: number, width: number): number[] {
  const [first = 0] = days;
  const last = Math.max(today, lastOf(days) ?? first);
  const span = Math.max(last - first, 1);
  const right = width - SIDE;
  const places = days.map((day) => SIDE + ((day - first) / span) * (right - SIDE));
  for (let place = 1; place < places.length; place += 1) {
    places[place] = Math.max(places[place] ?? 0, (places[place - 1] ?? 0) + LEAST_GAP);
  }
  for (let place = places.length - 1; place >= 0; place -= 1) {
    const limit = place === places.length - 1 ? right : (places[place + 1] ?? right) - LEAST_GAP;
    places[place] = Math.min(places[place] ?? 0, limit);
  }
  return places;
}

/** The heights of the points by their amounts, the highest amount at the top. */
function heightsOf(amounts: readonly number[]): number[] {
  const [lowest, highest] = [Math.min(...amounts), Math.max(...amounts)];
  if (highest === lowest) {
    return amounts.map(() => (TOP + BOTTOM) / 2);
  }
  return amounts.map(
    (amount) => BOTTOM - ((amount - lowest) / (highest - lowest)) * (BOTTOM - TOP),
  );
}

/** The steps through points: each holds its height until the next, then rises or falls to it. */
function stepsThrough(points: readonly CurvePoint[], end: number | undefined): string | undefined {
  const [first, ...others] = points;
  if (first === undefined || (others.length === 0 && end === undefined)) {
    return undefined;
  }
  const last = lastOf(points) ?? first;
  const tail = end === undefined || end <= last.x ? [] : [`H${end}`];
  return [`M${first.x} ${first.y}`, ...others.map(({ x, y }) => `H${x} V${y}`), ...tail].join(" ");
}

/**
 * The curve of the prices of an offer, listed from the earliest as the core answers them: a point
 * per price, from the earliest on the left, placed by the numbers the core draws its day and its
 * amount with; the steps of the prices that counted, drawn on to today, and those of a price that
 * waits, from today. One price alone is a point and no line. More points than the width holds
 * widen the drawing.
 */
export function curveOf(read: OfferPrices): Curve {
  const { prices } = read;
  const width = Math.max(CURVE_WIDTH, 2 * SIDE + (prices.length - 1) * LEAST_GAP);
  const days = prices.map(({ drawnDay }) => drawnDay);
  const places = placesAlong(days, read.drawnToday, width);
  const heights = heightsOf(prices.map(({ drawnAmount }) => drawnAmount));
  const points = prices.map((price, place) => ({
    price,
    x: drawn(places[place] ?? SIDE),
    y: drawn(heights[place] ?? TOP),
  }));
  if (points.length === 1) {
    return { points, counted: undefined, waiting: undefined, width };
  }
  const counted = points.filter(({ price }) => price.standing !== PriceStanding.Waiting);
  const waiting = points.filter(({ price }) => price.standing === PriceStanding.Waiting);
  const current = lastOf(counted);
  const todayAt = waiting[0] === undefined ? width - SIDE : todayBefore(waiting[0], current);
  return {
    points,
    counted: stepsThrough(counted, todayAt),
    waiting:
      current === undefined
        ? stepsThrough(waiting, undefined)
        : stepsThrough([{ ...current, x: todayAt }, ...waiting], undefined),
    width,
  };
}

/** Where today is drawn when a price waits: half way between the current price and it. */
function todayBefore(waiting: CurvePoint, current: CurvePoint | undefined): number {
  return current === undefined ? waiting.x : drawn((current.x + waiting.x) / 2);
}
