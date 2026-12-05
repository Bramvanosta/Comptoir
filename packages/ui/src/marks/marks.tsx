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
