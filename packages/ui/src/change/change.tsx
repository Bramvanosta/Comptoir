import type { ReactElement, ReactNode } from "react";
import { ArrowRightIcon } from "../icons.tsx";

/** What the new value says by its colour: nothing more, a good outcome, or a bad one (a rise). */
export const ChangeTone = { Plain: "plain", Good: "good", Bad: "bad" } as const;
export type ChangeTone = (typeof ChangeTone)[keyof typeof ChangeTone];

export type ChangeProps = {
  /** The value before the change, struck through: none for something created. */
  readonly before?: ReactNode;
  /** The value after the change, bold: none for something removed, which keeps its value struck. */
  readonly after?: ReactNode;
  /** The tone of the new value: a price that rises in the bad tone. */
  readonly tone?: ChangeTone;
};

/**
 * Prune A's `Change`: a value that changed, the old one struck through in the muted colour, an
 * arrow, the new one in bold, in tabular figures, on one line: `550 g → 600 g`. A value created
 * has no old one and no arrow; a value removed keeps its old one struck, alone. The new value takes
 * the tone given, as Prune A's `Change` colours a price that rises.
 */
export function Change({ before, after, tone = ChangeTone.Plain }: ChangeProps): ReactElement {
  return (
    <span className="ui-change" data-tone={tone === ChangeTone.Plain ? undefined : tone}>
      {before === undefined ? null : <s className="ui-change-before">{before}</s>}
      {before === undefined || after === undefined ? null : <ArrowRightIcon />}
      {after === undefined ? null : <b className="ui-change-after">{after}</b>}
    </span>
  );
}
