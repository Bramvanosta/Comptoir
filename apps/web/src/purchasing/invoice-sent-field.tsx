import { Field, FieldType } from "@comptoir/ui";
import { type ReactElement, type SubmitEvent, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto } from "../api/bindings.ts";
import { answerOrError } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import { invoiceRefusalOf } from "./invoice-refusals.ts";

/** What became of a change of an invoice sent to the core: nothing to say, or why it was refused. */
export type Said = string | undefined;

/**
 * What a change of an invoice the core did not take says, in the interface's words: why the core
 * refused it (`invoiceRefusalOf`), or that the core did not answer.
 */
export function useRefusalSaid(): (
  failed: Exclude<Sent<null, ErrorDto>, { data: null }>,
) => string {
  const { t } = useTranslation();
  return (failed) =>
    "isUnreachable" in failed
      ? t("purchasing.invoice.unreachable")
      : invoiceRefusalOf(t, failed.failure).said;
}

/**
 * A field of an invoice or of one of its lines, sent as typed once it is left or Return is
 * pressed, when it differs from what the core holds. A value the core refuses is said on the
 * field, the field keeping what was typed; what the core holds is shown
 * again once it changes.
 */
export function InvoiceSentField({
  label,
  held,
  isFigure = false,
  after,
  send,
  onSent,
}: {
  readonly label: string;
  /** What the core holds, as it writes it. */
  readonly held: string;
  readonly isFigure?: boolean;
  /** What the value is counted in, after it: "€", "%". */
  readonly after?: string;
  readonly send: (typed: string) => Promise<null>;
  /** The change was taken: the invoice is read again. */
  readonly onSent: () => void;
}): ReactElement {
  const said = useRefusalSaid();
  const [typed, setTyped] = useState({ given: held, text: held });
  const [error, setError] = useState<Said>(undefined);
  // What the core holds read again takes the field only when it differs from what it was given.
  if (typed.given !== held) {
    setTyped({ given: held, text: held });
  }
  // The text under way: Return then leaving the field sends it once.
  const underWay = useRef<string | undefined>(undefined);

  async function change(): Promise<void> {
    const text = typed.text;
    if (text === held) {
      setError(undefined);
      return;
    }
    if (underWay.current === text) {
      return;
    }
    underWay.current = text;
    const answer = await sent(() => answerOrError(send(text)));
    underWay.current = undefined;
    if ("data" in answer) {
      setError(undefined);
      onSent();
      return;
    }
    setError(said(answer));
  }

  return (
    <form
      noValidate
      onSubmit={(event: SubmitEvent<HTMLFormElement>) => {
        event.preventDefault();
        void change();
      }}
    >
      <Field
        label={label}
        type={isFigure ? FieldType.Decimal : FieldType.Text}
        isFigure={isFigure}
        value={typed.text}
        onValueChange={(text) => setTyped({ given: typed.given, text })}
        onBlur={() => void change()}
        {...(after === undefined ? {} : { after })}
        {...(error === undefined ? {} : { error })}
      />
    </form>
  );
}
