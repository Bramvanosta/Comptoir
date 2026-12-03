import type { ReactElement } from "react";

/**
 * Whether a field must be filled or may stay empty. A required field is announced and shows
 * nothing; an optional one shows the word given, as "facultatif", after its label (Q-904). A field
 * is never both.
 */
export type Requirement =
  | {
      /** Announced by assistive technology; nothing shows it. */
      readonly required?: boolean;
      readonly optional?: undefined;
    }
  | {
      readonly required?: false;
      /** The word said after the label of a field that may stay empty: its presence shows it. */
      readonly optional: string;
    };

type LabelTextProps = { readonly label: string; readonly optional: string | undefined };

/** The name of the field: its label, then the word of an optional field, between parentheses. */
export function nameOf({ label, optional }: LabelTextProps): string {
  return optional === undefined ? label : `${label} (${optional})`;
}

/**
 * What the label of a field shows: its text, and the word of an optional field after it, in the
 * case it is written. Both are the text of the label, so the name says each once.
 */
export function LabelText({ label, optional }: LabelTextProps): ReactElement {
  if (optional === undefined) {
    return <>{label}</>;
  }
  return (
    <>
      {label} <span className="ui-label-optional">({optional})</span>
    </>
  );
}
