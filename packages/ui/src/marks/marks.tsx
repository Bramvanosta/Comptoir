import { type ReactElement, type ReactNode, useId } from "react";

/** What a rate says by its colour: above the target, near it, below it; none says nothing more. */
export const RateTone = { Plain: "plain", Good: "good", Warn: "warn", Bad: "bad" } as const;
export type RateTone = (typeof RateTone)[keyof typeof RateTone];

export type RateProps = {
  readonly tone?: RateTone;
  /** The rate as the core writes it: "72 %". */
  readonly children: ReactNode;
  /**
   * What the pill says whole, for a pill that shows it shortened or that its place may cut: shown
   * under the pointer, and read by assistive technology in place of what the pill shows when the
   * two differ.
   */
  readonly whole?: string;
};

/**
 * Prune A's `Rate`: a rate in a pill, its figures aligned. What it says is cut with an ellipsis
 * in a bounded column of a table (`ColumnWidth.Bounded`).
 */
export function Rate({ tone = RateTone.Plain, children, whole }: RateProps): ReactElement {
  return whole === undefined || children === whole ? (
    <span className="ui-rate" data-tone={tone} title={whole}>
      <span className="ui-rate-text">{children}</span>
    </span>
  ) : (
    <span className="ui-rate" data-tone={tone} title={whole}>
      <span className="ui-rate-text" aria-hidden>
        {children}
      </span>
      <span className="ui-rate-whole">{whole}</span>
    </span>
  );
}

/** What a bar says by its colour: a margin above its target, near it, below it, or a share of use. */
export const MarginBarTone = {
  Plain: "plain",
  Good: "good",
  Warn: "warn",
  Bad: "bad",
  Signal: "signal",
} as const;
export type MarginBarTone = (typeof MarginBarTone)[keyof typeof MarginBarTone];

/**
 * What a bar is drawn on: a hundred, a share of use; sixty, a margin rate on the card of a
 * channel, where a rate of 60 % fills it, as Prune A's `ChannelCard` draws it; or seventy, a margin
 * rate on the tile of a recipe, where a rate of 70 % fills it, as Prune A's `RecipeCard` draws it.
 */
export const MarginBarScale = { Hundred: "100", Seventy: "70", Sixty: "60" } as const;
export type MarginBarScale = (typeof MarginBarScale)[keyof typeof MarginBarScale];

/** How far the mark of a target reaches above and below the bar, in points. */
const TARGET_OVERHANG = 4;
const BAR_HEIGHT = 6;

export type MarginBarProps = {
  /** Where the bar is filled to on a bar of 100, as the core draws it, a number of SVG: "62.5". */
  readonly drawn: string;
  readonly tone?: MarginBarTone;
  /** What the bar says to assistive technology, as the core writes its figure: "Utilisation 60 %". */
  readonly label: string;
  /** Where the target is marked on a bar of 100, as the core draws it: "40". */
  readonly target?: string;
  readonly scale?: MarginBarScale;
  /** Whether hovering the bar shows what it says, in the tooltip of the system. */
  readonly isToldOnHover?: boolean;
};

/**
 * Prune A's `MarginBar`: a thin bar filled in its tone to where the core draws it, on a track as
 * wide as what holds it, and the target marked across it when there is one. Drawn as SVG, whose
 * widths are attributes: the policy of the page refuses a style. Told on hover, it says on its
 * holder what it says to assistive technology, which the system shows as a tooltip.
 */
export function MarginBar({
  drawn,
  tone = MarginBarTone.Plain,
  label,
  target,
  scale = MarginBarScale.Hundred,
  isToldOnHover = false,
}: MarginBarProps): ReactElement {
  const bar = (
    <svg
      className="ui-margin-bar"
      data-tone={tone}
      role="img"
      aria-label={label}
      viewBox={`0 0 ${scale} ${BAR_HEIGHT}`}
      preserveAspectRatio="none"
    >
      <rect x={0} y={0} width={drawn} height={BAR_HEIGHT} rx={3} ry={3} />
    </svg>
  );
  if (target === undefined && !isToldOnHover) {
    return bar;
  }
  const height = BAR_HEIGHT + 2 * TARGET_OVERHANG;
  return (
    <span className="ui-margin-bar-holder" {...(isToldOnHover ? { title: label } : {})}>
      {bar}
      {target === undefined ? null : (
        <svg
          className="ui-margin-bar-target"
          aria-hidden="true"
          viewBox={`0 0 ${scale} ${height}`}
          preserveAspectRatio="none"
        >
          <line x1={target} x2={target} y1={0} y2={height} vectorEffect="non-scaling-stroke" />
        </svg>
      )}
    </span>
  );
}

/**
 * The colour of a part of a full cost, on its `CostStack` and on the swatch of its `Line`: the
 * material, the labour, the energy, the share of the workshop, or what a cost misses.
 */
export const Swatch = {
  Material: "seg-1",
  Labour: "seg-2",
  Energy: "seg-3",
  Workshop: "seg-4",
  Warn: "warn",
} as const;
export type Swatch = (typeof Swatch)[keyof typeof Swatch];

/** A part of a `CostStack`, where the core draws it on a bar of 100, numbers of SVG: "21.36". */
export type StackedPart = {
  readonly drawnStart: string;
  readonly drawnWidth: string;
  readonly swatch: Swatch;
};

export type CostStackProps = {
  readonly parts: readonly StackedPart[];
  /** What the stack says to assistive technology, the shares as the core says them. */
  readonly label: string;
};

/** The gap between two parts of a stack, in points. */
const GAP_OF_A_STACK = 2;

/**
 * Prune A's `CostStack`: the parts of a full cost side by side, each in its colour, 2 points
 * between two, the ends round; always followed by `Lines` with the same swatches, which say the
 * figures. Drawn as SVG, whose widths are attributes: the policy of the page refuses a style. The
 * gaps are cut by a mask at the start of every part but the first.
 */
export function CostStack({ parts, label }: CostStackProps): ReactElement {
  const gaps = `ui-cost-stack-gaps-${useId().replaceAll(":", "")}`;
  return (
    <svg className="ui-cost-stack" role="img" aria-label={label}>
      <defs>
        <mask id={gaps}>
          <rect width="100%" height="100%" fill="white" />
          {parts.slice(1).map(({ drawnStart }) => (
            <rect
              key={drawnStart}
              x={`${drawnStart}%`}
              width={GAP_OF_A_STACK}
              height="100%"
              transform={`translate(${-GAP_OF_A_STACK / 2} 0)`}
              fill="black"
            />
          ))}
        </mask>
      </defs>
      <g mask={`url(#${gaps})`}>
        {parts.map(({ drawnStart, drawnWidth, swatch }) => (
          <rect
            key={`${swatch}-${drawnStart}`}
            x={`${drawnStart}%`}
            width={`${drawnWidth}%`}
            height="100%"
            data-swatch={swatch}
          />
        ))}
      </g>
    </svg>
  );
}

/** A figure at the head of a page, or a smaller one in a card. */
export const FigureSize = { Large: "large", Medium: "medium" } as const;
export type FigureSize = (typeof FigureSize)[keyof typeof FigureSize];

export type FigureProps = {
  /** The figure as the core writes it: "0,77 €". */
  readonly value: string;
  /** What it counts, after it: "par pièce". */
  readonly unit?: string;
  readonly size?: FigureSize;
};

/**
 * Prune A's `Figure`: a figure in Bricolage Grotesque, and its unit beside it. A space parts them
 * in its text, "0,77 € par pièce", which the box does not draw: its gap is a margin.
 */
export function Figure({ value, unit, size = FigureSize.Large }: FigureProps): ReactElement {
  return (
    <span className="ui-figure" data-size={size}>
      <b>{value}</b>
      {unit === undefined ? null : (
        <>
          {" "}
          <span>{unit}</span>
        </>
      )}
    </span>
  );
}

export type KbdProps = {
  /** The keys as the Mac writes them: "⌘K", "⇧⌘A". */
  readonly children: ReactNode;
};

/** Prune A's `Kbd`: the keys of a shortcut, beside what they do. */
export function Kbd({ children }: KbdProps): ReactElement {
  return <kbd className="ui-kbd">{children}</kbd>;
}
