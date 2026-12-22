import type { ReactElement } from "react";
import { ButtonSize, ButtonVariant, IconButton } from "../button/button.tsx";
import { ChevronLeftIcon, ChevronRightIcon } from "../icons.tsx";

/**
 * Where a pager stands: at the end of a title line, where it stands then its two framed arrows, as
 * the cards of a carousel; or under what it pages, centred, where it stands between its two plain
 * arrows, as the pages of a file.
 */
export const PagerKind = { Carousel: "carousel", Pages: "pages" } as const;
export type PagerKind = (typeof PagerKind)[keyof typeof PagerKind];

export type PagerProps = {
  readonly kind: PagerKind;
  /** Where it stands, as the eye reads it: "1 et 2 sur 3", "1/3". */
  readonly at: string;
  /** Where it stands, as assistive technology says it when it differs: "Page 1 sur 3". */
  readonly atSaid?: string;
  /** The names of the arrows: "Canaux précédents", "Page suivante". */
  readonly previousLabel: string;
  readonly nextLabel: string;
  readonly hasPrevious: boolean;
  readonly hasNext: boolean;
  readonly onPrevious: () => void;
  readonly onNext: () => void;
};

/**
 * Prune A's pager (CPT-43 of the acceptance of 0.3.0-rc.3): where it stands, said politely when it
 * moves, and its two arrows. An arrow with nothing beyond it is dimmed and says it is disabled,
 * keeping the focus, and its press does nothing.
 */
export function Pager({
  kind,
  at,
  atSaid,
  previousLabel,
  nextLabel,
  hasPrevious,
  hasNext,
  onPrevious,
  onNext,
}: PagerProps): ReactElement {
  const variant = kind === PagerKind.Carousel ? ButtonVariant.Secondary : ButtonVariant.Quiet;
  const arrow = (isPrevious: boolean) => {
    const isThere = isPrevious ? hasPrevious : hasNext;
    return (
      <IconButton
        icon={isPrevious ? ChevronLeftIcon : ChevronRightIcon}
        label={isPrevious ? previousLabel : nextLabel}
        variant={variant}
        size={ButtonSize.Small}
        aria-disabled={!isThere}
        onClick={() => {
          if (isThere) {
            (isPrevious ? onPrevious : onNext)();
          }
        }}
      />
    );
  };
  const where = (
    <span className="ui-pager-at" aria-live="polite">
      {atSaid === undefined ? (
        at
      ) : (
        <>
          <span aria-hidden="true">{at}</span>
          <span className="ui-pager-said">{atSaid}</span>
        </>
      )}
    </span>
  );
  return (
    <div className="ui-pager" data-kind={kind}>
      {kind === PagerKind.Carousel ? where : null}
      {arrow(true)}
      {kind === PagerKind.Pages ? where : null}
      {arrow(false)}
    </div>
  );
}
