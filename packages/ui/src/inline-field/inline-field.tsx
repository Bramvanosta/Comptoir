import { type KeyboardEvent, type ReactElement, useId, useRef, useState } from "react";
import { FieldType } from "../field/field.tsx";

/** How large an inline field writes: as the text of a line, or as the title of a page. */
export const InlineFieldSize = { Body: "body", Title: "title", Inspector: "inspector" } as const;
export type InlineFieldSize = (typeof InlineFieldSize)[keyof typeof InlineFieldSize];

export type InlineFieldProps = {
  /** What the field holds, for assistive technology: the text beside it says it to the eye. */
  readonly label: string;
  /** The value kept, which the field shows until the person types, and again after Escape. */
  readonly value: string;
  /**
   * Called with what was typed when Enter is pressed or the focus leaves the field, if it differs
   * from the value kept and from what was last committed: the owner reads it, sends it, and gives
   * the value kept or a refusal back. It says whether the value was kept: one that was not
   * (refused, or not sent) is committed again by Enter, never by leaving the field.
   */
  readonly onCommit: (typed: string) => Promise<boolean>;
  /** Called when Escape puts the value kept back, or when the value kept is committed again. */
  readonly onRevert?: () => void;
  /** Why what was typed is refused, said beside the field: its presence makes the field invalid. */
  readonly error?: string;
  /** Text, or a decimal written with the comma, which the kernel reads: never a number input. */
  readonly type?: typeof FieldType.Text | typeof FieldType.Decimal;
  /** A title wraps on as many lines as it needs, where a line of text stays on one. */
  readonly size?: InlineFieldSize;
  /**
   * A text of several lines, as a note: a text area as wide as its place, which grows with what it
   * holds, where Enter writes a line break and Control or Command with Enter commits.
   */
  readonly isMultiline?: boolean;
  /** A text that follows the input as part of the value, before a refusal: a unit, "% de perte". */
  readonly after?: string;
  /** What the empty field shows, as "note". */
  readonly placeholder?: string;
  readonly maxLength?: number;
};

/**
 * What the hidden copy of an inline field shows: what the field holds, or its placeholder when it
 * is empty, as `field-sizing: content` reads them. A text area draws a line after a last line
 * break and a line when it is empty, which the copy draws only with a character there: a space of
 * no width.
 */
function copyOf(typed: string, placeholder: string | undefined, isTextArea: boolean): string {
  const shown = typed === "" ? (placeholder ?? "") : typed;
  return isTextArea && (shown === "" || shown.endsWith("\n")) ? `${shown}\u200b` : shown;
}

/**
 * A value edited where it is shown: its text alone, as Prune A draws it, a ground under the pointer,
 * that is an input. Enter or leaving the field commits what was typed, Escape puts the value kept
 * back. A refusal is said beside it, tied to the input as its description, in a region that is
 * always there and announces it politely when it appears. A title is a text area of one line that
 * grows with what it holds, so that a long name wraps; Enter commits it too. A field of
 * several lines is a text area where Enter writes a line break: Control or Command with Enter, or
 * leaving the field, commits it. The input or the text area grows and shrinks with what it holds,
 * sized by a hidden copy of it in the same place (`copyOf`).
 */
export function InlineField({
  label,
  value,
  onCommit,
  onRevert,
  error,
  type = FieldType.Text,
  size = InlineFieldSize.Body,
  isMultiline = false,
  after,
  placeholder,
  maxLength,
}: InlineFieldProps): ReactElement {
  const errorId = useId();
  const [typed, setTyped] = useState(value);
  const [kept, setKept] = useState(value);
  // What was last committed, and whether it was not kept: leaving the field after Enter does not
  // commit it a second time, and Enter does once it failed.
  const committed = useRef<{ readonly typed: string; readonly hasFailed: boolean } | undefined>(
    undefined,
  );
  const isTextArea = size !== InlineFieldSize.Body || isMultiline;
  // A new value kept, once sent and read again, replaces what was typed; not what the person typed
  // since, when it arrives as they type again: it would be lost, and leaving the field would send
  // nothing.
  if (kept !== value) {
    setKept(value);
    const isTypedSince = committed.current === undefined && typed !== kept;
    if (!isTypedSince) {
      setTyped(value);
    }
  }

  async function commit(isAskedAgain: boolean): Promise<void> {
    if (typed === value) {
      onRevert?.();
      return;
    }
    const last = committed.current;
    if (last?.typed === typed && !(isAskedAgain && last.hasFailed)) {
      return;
    }
    const sent = { typed, hasFailed: false };
    committed.current = sent;
    const isKept = await onCommit(typed);
    if (isKept === false && committed.current === sent) {
      committed.current = { typed, hasFailed: true };
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLElement>): void {
    const writesALine = isMultiline && !event.ctrlKey && !event.metaKey;
    if (event.key === "Enter" && !writesALine) {
      event.preventDefault();
      commit(true);
    } else if (event.key === "Escape") {
      // Taken only when it reverts what was typed: otherwise it goes on to close what holds the
      // field (a popover of the layer leaves a key that was taken).
      if (typed !== value) {
        event.preventDefault();
      }
      committed.current = undefined;
      setTyped(value);
      onRevert?.();
    }
  }

  const control = {
    className: "ui-inline-input",
    "aria-label": label,
    "aria-invalid": error === undefined ? undefined : true,
    "aria-describedby": error === undefined ? undefined : errorId,
    value: typed,
    placeholder,
    maxLength,
    onChange: (event: { readonly target: { readonly value: string } }) => {
      committed.current = undefined;
      setTyped(event.target.value);
    },
    onKeyDown,
    onBlur: () => commit(false),
  };
  return (
    <span
      className="ui-inline-field"
      data-size={size}
      data-multiline={isMultiline ? "" : undefined}
      data-figure={type === FieldType.Decimal && after !== undefined ? "" : undefined}
    >
      <span className="ui-inline-lines">
        {isTextArea ? (
          <textarea {...control} rows={1} />
        ) : (
          <input
            {...control}
            type="text"
            inputMode={type === FieldType.Decimal ? "decimal" : undefined}
          />
        )}
        <span
          className="ui-inline-copy"
          aria-hidden="true"
          data-lines={isTextArea ? "" : undefined}
          data-copy={copyOf(typed, placeholder, isTextArea)}
        />
      </span>
      {after === undefined ? null : <span className="ui-inline-after">{after}</span>}
      <span className="ui-inline-error-region" aria-live="polite">
        {error === undefined ? null : (
          <span id={errorId} className="ui-error">
            {error}
          </span>
        )}
      </span>
    </span>
  );
}
