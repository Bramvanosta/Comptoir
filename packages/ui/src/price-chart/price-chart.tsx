import type { ReactElement, ReactNode } from "react";

/** A price of the history: when it took effect and its value, for the geometry, and their texts. */
export type PricePoint = {
  /** The day it took effect, counted from the first day of the chart. */
  readonly day: number;
  /** Its value, which places it; never shown. */
  readonly value: number;
  /** The value as the core writes it: "8,90 €". */
  readonly text: string;
  /** The date as the core writes it: "12 sept.". */
  readonly date: string;
  /**
   * What the point opens, drawn over it in a round target of 40 points: a trigger whose look is
   * `TriggerLook.Point`, which shows its mark only under the pointer, with the focus and while open.
   */
  readonly action?: ReactNode;
};

export type PriceChartProps = {
  /** What the chart shows, its accessible name: "Prix du beurre doux depuis septembre". */
  readonly label: string;
  /** What the actions of the points are, named for assistive technology when there are some. */
  readonly actionsLabel?: string;
  readonly points: readonly [PricePoint, ...PricePoint[]];
  /** The lowest and the highest value the height spans. */
  readonly min: number;
  readonly max: number;
  /** The days the width spans, the last price running to its end. */
  readonly days: number;
  readonly width?: number;
  readonly height?: number;
};

// The margins of the drawing: the start, the end where the last price ends in its dot, and the
// rows of the values above the steps and of the dates under them.
const START = 4;
const END = 40;
const AXIS_PAST_END = 24;
const AXIS_ABOVE_BOTTOM = 24;
const DATE_ABOVE_BOTTOM = 8;
const STEPS_ABOVE_BOTTOM = 30;
const STEPS_SPARED_HEIGHT = 64;
const VALUE_ABOVE_STEP = 9;
const DOT_RADIUS = 4.5;
// The side of the round target of a point's action, which a finger finds.
const TARGET = 40;

/**
 * Prune A's `PriceChart`: the history of a price as steps, its values above and its dates under.
 * Only the geometry is computed here; every text is the core's. A point with an action carries
 * it over the drawing, at the start of its step.
 */
export function PriceChart({
  label,
  actionsLabel = label,
  points,
  min,
  max,
  days,
  width = 300,
  height = 132,
}: PriceChartProps): ReactElement {
  const x = (day: number): number => START + (day / days) * (width - START - END);
  const y = (value: number): number =>
    height - STEPS_ABOVE_BOTTOM - ((value - min) / (max - min)) * (height - STEPS_SPARED_HEIGHT);
  const [first, ...rest] = points;
  const last = rest[rest.length - 1] ?? first;
  const path = [
    `M${x(0)} ${y(first.value)}`,
    ...rest.map((point) => `H${x(point.day)} V${y(point.value)}`),
    `H${x(days)}`,
  ].join(" ");
  const drawing = (
    <svg className="ui-price-chart" width={width} height={height} role="img" aria-label={label}>
      <line
        x1={START}
        x2={width - END + AXIS_PAST_END}
        y1={height - AXIS_ABOVE_BOTTOM}
        y2={height - AXIS_ABOVE_BOTTOM}
      />
      <path d={path} />
      {points.map((point) => (
        <g key={point.day}>
          <text
            className="ui-price-chart-value"
            x={x(point.day)}
            y={y(point.value) - VALUE_ABOVE_STEP}
          >
            {point.text}
          </text>
          <text x={x(point.day)} y={height - DATE_ABOVE_BOTTOM}>
            {point.date}
          </text>
        </g>
      ))}
      <circle cx={x(days)} cy={y(last.value)} r={DOT_RADIUS} />
    </svg>
  );
  if (!points.some((point) => point.action !== undefined)) {
    return drawing;
  }
  // The actions lie over the drawing, apart from it: an image holds no control.
  return (
    <div className="ui-price-chart-frame">
      {drawing}
      <svg className="ui-price-chart-actions" width={width} height={height}>
        <title>{actionsLabel}</title>
        {points.map((point) =>
          point.action === undefined ? null : (
            <foreignObject
              key={point.day}
              x={x(point.day) - TARGET / 2}
              y={y(point.value) - TARGET / 2}
              width={TARGET}
              height={TARGET}
            >
              {point.action}
            </foreignObject>
          ),
        )}
      </svg>
    </div>
  );
}
