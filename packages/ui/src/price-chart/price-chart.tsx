import { type ReactElement, type ReactNode, useState } from "react";

/** A price of the history: when it took effect and its value, for the geometry, and its texts. */
export type PricePoint = {
  /** The day it took effect, counted from the first day of the chart. */
  readonly day: number;
  /** Its value, which places it; never shown. */
  readonly value: number;
  /** The value as the core writes it, which labels it when it is the current, lowest or highest: "8,90 €". */
  readonly text: string;
  /**
   * The price in effect on the first day of the chart, which took effect before it: its step
   * starts at the left edge, without the point of a change.
   */
  readonly isCarried?: boolean;
  /** What the tooltip says of it under the pointer or with the focus: its day and its value. */
  readonly tip?: ReactNode;
  /**
   * What the point opens, drawn over it in a round target of 40 points: a trigger whose look is
   * `TriggerLook.Point`, whose mark the chart leaves to its own small point.
   */
  readonly action?: ReactNode;
};

/** A day the axis marks, under its tick: "mai", "févr. 2026", "15 mars". */
export type PriceTick = {
  /** The day, counted from the first day of the chart. */
  readonly day: number;
  readonly text: string;
};

export type PriceChartProps = {
  /** What the chart shows, its accessible name: "Prix du beurre doux depuis septembre". */
  readonly label: string;
  /** What the actions of the points are, named for assistive technology when there are some. */
  readonly actionsLabel?: string;
  /** The prices from the earliest, each starting its step. */
  readonly points: readonly [PricePoint, ...PricePoint[]];
  /** The place of the current price among the points, the last when not given. */
  readonly current?: number;
  /** The days the width spans, the last price running to its end. */
  readonly days: number;
  /** Today, counted from the first day of the chart, where the dot of the current price stands. */
  readonly today?: number;
  /** The days the axis marks, four at most. */
  readonly ticks?: readonly PriceTick[];
  /** The words before the amounts of the lowest and the highest price: "min", "max". */
  readonly lowestWord?: string;
  readonly highestWord?: string;
  /** What the tooltip says under the day and the value of a point that opens something. */
  readonly tipHint?: string;
  readonly width?: number;
  readonly height?: number;
};

// The margins of the drawing (mockup of the price history, acceptance of 0.1.0-rc.5): the start
// and the end of the steps, the band the steps span, the axis, its ticks and their texts.
const START = 2;
const END = 8;
const STEPS_TOP = 22;
const STEPS_BOTTOM = 74;
const AXIS_ABOVE_BOTTOM = 28;
const TICK_LENGTH = 4;
const TICK_TEXT_UNDER_AXIS = 17;
const GUIDE_ABOVE_STEPS = 8;
// The labels: the highest above its step, the lowest under it, the current one at the end, above
// its dot or under it when it is the lowest; a label of a step is held this far from the edges.
const HIGHEST_ABOVE = 8;
const LOWEST_UNDER = 14;
const CURRENT_ABOVE = 9;
const CURRENT_UNDER = 16;
const LABEL_FROM_THE_START = 40;
const LABEL_FROM_THE_END = 110;
const CURRENT_FROM_THE_END = 2;
// The marks: a small point at each change, the dot of today, and the point under the pointer.
const POINT_RADIUS = 2.6;
const DOT_RADIUS = 4.5;
const HOVERED_RADIUS = 5;
// The side of the round target of a point's action, which a finger finds.
const TARGET = 40;
// Above the point, the tooltip's foot; within this share of an edge, it leans away from it.
const TIP_ABOVE = 12;
const TIP_LEANS = 0.25;

/** Where the tooltip of a point stands: centred over it, or leaning away from an edge it nears. */
const TipLean = { Centre: "centre", Right: "right", Left: "left" } as const;
type TipLean = (typeof TipLean)[keyof typeof TipLean];

/** What brings a point to show its tooltip: the pointer over it, or the focus. */
const HoverBy = { Pointer: "pointer", Focus: "focus" } as const;
type HoverBy = (typeof HoverBy)[keyof typeof HoverBy];

/**
 * Prune A's `PriceChart`, as Bram validated it at the acceptance of 0.1.0-rc.5: the history of a
 * price as steps, compact, which labels only the current price, the lowest and the highest; each
 * other change a small point, under its tick the days the axis marks. A point with an action
 * carries it over the drawing, at the start of its step; under the pointer or with the focus, a
 * tooltip says its day and its value. Only the geometry is computed here; every text is given.
 */
export function PriceChart({
  label,
  actionsLabel = label,
  points,
  current = points.length - 1,
  days,
  today = days,
  ticks = [],
  lowestWord = "min",
  highestWord = "max",
  tipHint,
  width = 304,
  height = 124,
}: PriceChartProps): ReactElement {
  // The point under the pointer, or with the focus, whose tooltip shows: a focus shows it only
  // while the focus rings show, after a key, not when a popover closed gives it back to a click.
  const [hover, setHover] = useState<{ place: number; by: HoverBy } | undefined>(undefined);
  const hovered = hover?.place;
  const by = hover?.by;
  const axis = height - AXIS_ABOVE_BOTTOM;
  const values = points.map(({ value }) => value);
  const [lowest, highest] = [Math.min(...values), Math.max(...values)];
  const isFlat = lowest === highest;
  const x = (day: number): number => START + (day / days) * (width - START - END);
  const y = (value: number): number =>
    isFlat
      ? (STEPS_TOP + STEPS_BOTTOM) / 2
      : STEPS_BOTTOM - ((value - lowest) / (highest - lowest)) * (STEPS_BOTTOM - STEPS_TOP);
  const [first, ...rest] = points;
  const path = [
    `M${x(first.day)} ${y(first.value)}`,
    ...rest.map((point) => `H${x(point.day)} V${y(point.value)}`),
    `H${x(days)}`,
  ].join(" ");
  // The middle of the first step at a value, held away from the edges, where its label stands.
  const middleOf = (value: number): number => {
    const place = points.findIndex((point) => point.value === value);
    const end = points[place + 1]?.day ?? days;
    const middle = (x(points[place]?.day ?? 0) + x(end)) / 2;
    return Math.max(Math.min(middle, width - LABEL_FROM_THE_END), LABEL_FROM_THE_START);
  };
  const currentPoint = points[current] ?? first;
  const currentY = y(currentPoint.value);
  const isCurrentLowest = !isFlat && currentPoint.value === lowest;
  const isCurrentHighest = !isFlat && currentPoint.value === highest;
  const hoveredPoint = hovered === undefined ? undefined : points[hovered];
  const drawing = (
    <svg className="ui-price-chart" width={width} height={height} role="img" aria-label={label}>
      <line className="ui-price-chart-axis" x1={0} x2={width} y1={axis} y2={axis} />
      {hoveredPoint === undefined ? null : (
        <line
          className="ui-price-chart-guide"
          data-by={by}
          x1={x(hoveredPoint.day)}
          x2={x(hoveredPoint.day)}
          y1={STEPS_TOP - GUIDE_ABOVE_STEPS}
          y2={axis}
        />
      )}
      {ticks.map((tick) => (
        <g key={tick.day}>
          <line
            className="ui-price-chart-tick"
            x1={x(tick.day)}
            x2={x(tick.day)}
            y1={axis}
            y2={axis + TICK_LENGTH}
          />
          <text className="ui-price-chart-day" x={x(tick.day)} y={axis + TICK_TEXT_UNDER_AXIS}>
            {tick.text}
          </text>
        </g>
      ))}
      <path className="ui-price-chart-steps" d={path} />
      {points.map((point) =>
        point.isCarried === true ? null : (
          <circle
            key={point.day}
            className="ui-price-chart-point"
            cx={x(point.day)}
            cy={y(point.value)}
            r={POINT_RADIUS}
          />
        ),
      )}
      {isFlat || isCurrentHighest ? null : (
        <text
          className="ui-price-chart-extreme"
          x={middleOf(highest)}
          y={y(highest) - HIGHEST_ABOVE}
        >
          {`${highestWord} ${points[values.indexOf(highest)]?.text ?? ""}`}
        </text>
      )}
      {isFlat || isCurrentLowest ? null : (
        <text className="ui-price-chart-extreme" x={middleOf(lowest)} y={y(lowest) + LOWEST_UNDER}>
          {`${lowestWord} ${points[values.indexOf(lowest)]?.text ?? ""}`}
        </text>
      )}
      <text
        className="ui-price-chart-current"
        x={width - CURRENT_FROM_THE_END}
        y={isCurrentLowest ? currentY + CURRENT_UNDER : currentY - CURRENT_ABOVE}
      >
        {currentPoint.text}
        {isCurrentLowest || isCurrentHighest ? (
          <tspan className="ui-price-chart-current-word">
            {` ${isCurrentLowest ? lowestWord : highestWord}`}
          </tspan>
        ) : null}
      </text>
      <circle className="ui-price-chart-dot" cx={x(today)} cy={currentY} r={DOT_RADIUS} />
      {hoveredPoint === undefined ? null : (
        <circle
          className="ui-price-chart-hovered"
          data-by={by}
          cx={x(hoveredPoint.day)}
          cy={y(hoveredPoint.value)}
          r={HOVERED_RADIUS}
        />
      )}
    </svg>
  );
  if (!points.some((point) => point.action !== undefined)) {
    return drawing;
  }
  const tipX = hoveredPoint === undefined ? 0 : x(hoveredPoint.day);
  const lean: TipLean =
    tipX < width * TIP_LEANS
      ? TipLean.Right
      : tipX > width * (1 - TIP_LEANS)
        ? TipLean.Left
        : TipLean.Centre;
  // The actions lie over the drawing, apart from it: an image holds no control.
  return (
    <div className="ui-price-chart-frame">
      {drawing}
      <svg className="ui-price-chart-actions" width={width} height={height}>
        <title>{actionsLabel}</title>
        {points.map((point, place) =>
          point.action === undefined ? null : (
            // biome-ignore lint/a11y/noStaticElementInteractions: it only follows the pointer and the focus of the control it holds, for the tooltip, which says nothing the control's name does not.
            <foreignObject
              key={point.day}
              x={x(point.day) - TARGET / 2}
              y={y(point.value) - TARGET / 2}
              width={TARGET}
              height={TARGET}
              onMouseEnter={() => setHover({ place, by: HoverBy.Pointer })}
              onMouseLeave={() => setHover(undefined)}
              onFocus={() => setHover({ place, by: HoverBy.Focus })}
              onBlur={() => setHover(undefined)}
            >
              {point.action}
            </foreignObject>
          ),
        )}
      </svg>
      {hoveredPoint?.tip === undefined ? null : (
        <div
          className="ui-price-chart-tip"
          data-lean={lean}
          data-by={by}
          aria-hidden="true"
          style={{ left: `${tipX}px`, top: `${y(hoveredPoint.value) - TIP_ABOVE}px` }}
        >
          <span>{hoveredPoint.tip}</span>
          {tipHint === undefined ? null : <small>{tipHint}</small>}
        </div>
      )}
    </div>
  );
}
