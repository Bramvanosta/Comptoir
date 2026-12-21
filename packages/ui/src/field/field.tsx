import {
  type FocusEventHandler,
  type ReactElement,
  type ReactNode,
  type Ref,
  useId,
  useState,
} from "react";
import { useElementRef } from "../element-ref/element-ref.ts";
import { LabelText, nameOf, type Requirement } from "./label-text.tsx";
import { useMessages } from "./messages.tsx";

/**
 * What a field takes. A decimal is an amount or a quantity written as a text, with the comma: the
 * kernel reads it, so the browser is never asked for a number. A date is a day of the calendar,
 * chosen with the browser's own control, whose value is written `YYYY-MM-DD` whatever it shows.
 */
export const FieldType = {
  Text: "text",
  Email: "email",
  Password: "password",
  Decimal: "decimal",
  Date: "date",
} as const;
export type FieldType = (typeof FieldType)[keyof typeof FieldType];

export type FieldProps = Requirement & {
  readonly label: string;
  /** A field named for assistive technology alone, where the screen shows what it is for. */
  readonly isLabelHidden?: boolean;
  /**
   * What follows the label on its line, outside its name: the mark of a value a reading by AI
   * proposed. The label keeps its gap to the input.
   */
  readonly labelAfter?: ReactNode;
  readonly type?: FieldType;
  /** What is said under the input: a text, or a text with a mark before it. */
  readonly hint?: ReactNode;
  /** Why the value is refused: its presence makes the field invalid. */
  readonly error?: string;
  readonly name?: string;
  readonly value?: string;
  readonly defaultValue?: string;
  readonly onValueChange?: (value: string) => void;
  readonly placeholder?: string;
  /**
   * What the value is counted in, written after it at the end of the field, which a figure is
   * aligned on: "€" after an amount. Not part of the value.
   */
  readonly after?: string;
  /** A figure, an amount or a quantity: written on the end of the field, its digits aligned. */
  readonly isFigure?: boolean;
  readonly autoComplete?: string;
  readonly disabled?: boolean;
  /** A value that is shown and sent, and that the person cannot change. */
  readonly readOnly?: boolean;
  /** The most characters the input takes. */
  readonly maxLength?: number;
  /**
   * A text of several lines, a note: three lines high, its line breaks kept. Not for a figure, a
   * date or a password.
   */
  readonly isMultiline?: boolean;
  /**
   * A text of one line written on as many lines as it takes, the note of an offer: one line high,
   * the field grows with its text; Return writes no line break, and one pasted becomes a space.
   * Not for a figure, a date or a password.
   */
  readonly isWrapping?: boolean;
  readonly onBlur?: FocusEventHandler<HTMLElement>;
  /** The input, for a screen that brings the focus to its first refused field. */
  readonly ref?: Ref<HTMLElement>;
};

/**
 * A text input under its label, at the one gap of every field (CPT-19 of the acceptance of
 * 0.3.0-rc.2), with a hint and an error under it, both tied to the input for
 * assistive technology; the error is announced when it appears. A text of several lines is a text
 * area; a text of one line that wraps is a text area one line high that grows with it.
 */
export function Field({
  label,
  isLabelHidden = false,
  labelAfter,
  type = FieldType.Text,
  hint,
  error,
  disabled = false,
  optional,
  after,
  isFigure = false,
  isMultiline = false,
  isWrapping = false,
  onValueChange,
  ref,
  ...input
}: FieldProps): ReactElement {
  const id = useId();
  const element = useElementRef(ref);
  const { describedBy, messages } = useMessages({ hint, error });
  // What a field that wraps holds, which its copy draws: the value given, else what was typed.
  const [typed, setTyped] = useState(input.defaultValue ?? "");
  const isDecimal = type === FieldType.Decimal;
  const isInvalid = error !== undefined;
  const wrapping = isWrapping ? (
    <div className="ui-input-lines">
      <textarea
        {...input}
        ref={element}
        id={id}
        className="ui-input"
        rows={1}
        disabled={disabled}
        onKeyDown={(event) => {
          if (event.key === "Enter") {
            event.preventDefault();
          }
        }}
        onChange={(event) => {
          const line = event.target.value.replace(/\r\n|\r|\n/g, " ");
          setTyped(line);
          onValueChange?.(line);
        }}
        aria-label={isLabelHidden ? nameOf({ label, optional }) : undefined}
        aria-describedby={describedBy}
        aria-invalid={isInvalid ? true : undefined}
        data-invalid={isInvalid ? "" : undefined}
        data-disabled={disabled ? "" : undefined}
      />
      <span
        className="ui-input ui-input-copy"
        aria-hidden="true"
        data-copy={`${input.value ?? typed}​`}
      />
    </div>
  ) : null;
  const control =
    wrapping ??
    (isMultiline ? (
      <textarea
        {...input}
        ref={element}
        id={id}
        className="ui-input"
        rows={3}
        disabled={disabled}
        onChange={(event) => onValueChange?.(event.target.value)}
        aria-label={isLabelHidden ? nameOf({ label, optional }) : undefined}
        aria-describedby={describedBy}
        aria-invalid={isInvalid ? true : undefined}
        data-invalid={isInvalid ? "" : undefined}
        data-disabled={disabled ? "" : undefined}
      />
    ) : (
      <input
        {...input}
        ref={element}
        id={id}
        className="ui-input"
        type={isDecimal ? FieldType.Text : type}
        inputMode={isDecimal ? "decimal" : undefined}
        disabled={disabled}
        onChange={(event) => onValueChange?.(event.target.value)}
        aria-label={isLabelHidden ? nameOf({ label, optional }) : undefined}
        aria-describedby={describedBy}
        aria-invalid={isInvalid ? true : undefined}
        data-invalid={isInvalid ? "" : undefined}
        data-disabled={disabled ? "" : undefined}
        data-after={after === undefined ? undefined : ""}
        data-figure={isFigure ? "" : undefined}
      />
    ));
  return (
    <div className="ui-field">
      {isLabelHidden ? null : labelAfter === undefined ? (
        <label htmlFor={id} className="ui-label">
          <LabelText label={label} optional={optional} />
        </label>
      ) : (
        <span className="ui-label ui-label-with-after">
          <label htmlFor={id}>
            <LabelText label={label} optional={optional} />
          </label>
          {labelAfter}
        </span>
      )}
      {after === undefined ? (
        control
      ) : (
        <div className="ui-input-with-after">
          {control}
          <span className="ui-input-after" aria-hidden="true">
            {after}
          </span>
        </div>
      )}
      {messages}
    </div>
  );
}
