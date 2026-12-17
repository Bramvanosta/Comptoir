import type { ReactElement, ReactNode } from "react";
import { ArrowRightIcon } from "../icons.tsx";

export type ChangeProps = {
  /** The value before the change, struck through: none for something created. */
  readonly before?: ReactNode;
  /** The value after the change, bold: none for something removed, which keeps its value struck. */
  readonly after?: ReactNode;
};

/**
 * Prune A's `Change`: a value that changed, the old one struck through in the muted colour, an
 * arrow, the new one in bold, in tabular figures, on one line: `550 g → 600 g`. A value created
 * has no old one and no arrow; a value removed keeps its old one struck, alone.
 */
export function Change({ before, after }: ChangeProps): ReactElement {
  return (
    <span className="ui-change">
      {before === undefined ? null : <s className="ui-change-before">{before}</s>}
      {before === undefined || after === undefined ? null : <ArrowRightIcon />}
      {after === undefined ? null : <b className="ui-change-after">{after}</b>}
    </span>
  );
}
