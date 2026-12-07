import type { ReactElement, ReactNode } from "react";

/** What a rate says by its colour: above the target, near it, below it; none says nothing more. */
export const RateTone = { Plain: "plain", Good: "good", Warn: "warn", Bad: "bad" } as const;
export type RateTone = (typeof RateTone)[keyof typeof RateTone];

export type RateProps = {
  readonly tone?: RateTone;
  /** The rate as the core writes it: "72 %". */
  readonly children: ReactNode;
};

/** Prune A's `Rate`: a rate in a pill, its figures aligned. */
export function Rate({ tone = RateTone.Plain, children }: RateProps): ReactElement {
  return (
    <span className="ui-rate" data-tone={tone}>
      {children}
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

export type MarginBarProps = {
  /** Where the bar is filled to on a bar of 100, as the core draws it, a number of SVG: "62.5". */
  readonly drawn: string;
  readonly tone?: MarginBarTone;
  /** What the bar says to assistive technology, as the core writes its figure: "Utilisation 60 %". */
  readonly label: string;
};

/**
 * Prune A's `MarginBar`: a thin bar filled in its tone to where the core draws it, on a track as
 * wide as what holds it. Drawn as SVG, whose widths are attributes: the policy of the page refuses
 * a style.
 */
export function MarginBar({
  drawn,
  tone = MarginBarTone.Plain,
  label,
}: MarginBarProps): ReactElement {
  return (
    <svg
      className="ui-margin-bar"
      data-tone={tone}
      role="img"
      aria-label={label}
      viewBox="0 0 100 6"
      preserveAspectRatio="none"
    >
      <rect x={0} y={0} width={drawn} height={6} rx={3} ry={3} />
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
