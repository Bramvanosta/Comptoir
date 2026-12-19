import { Field, FieldType } from "@comptoir/ui";
import {
  createContext,
  type ReactElement,
  type ReactNode,
  type SubmitEvent,
  useContext,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto } from "../api/bindings.ts";
import { answerOrError } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import { invoiceRefusalOf } from "./invoice-refusals.ts";

/** What became of a change of an invoice sent to the core: nothing to say, or why it was refused. */
export type Said = string | undefined;

/** A change of an invoice the core did not take: refused, or not answered. */
export type NotTaken = Exclude<Sent<null, ErrorDto>, { data: null }>;

/**
 * What a change of an invoice the core did not take says, in the interface's words: why the core
 * refused it (`invoiceRefusalOf`), or that the core did not answer.
 */
export function useRefusalSaid(): (failed: NotTaken) => string {
  const { t } = useTranslation();
  return (failed) =>
    "isUnreachable" in failed
      ? t("purchasing.invoice.unreachable")
      : invoiceRefusalOf(t, failed.failure).said;
}

/** Counts the changes of the invoice sent and not answered yet: what records waits for them. */
type Sending = <T>(send: () => Promise<T>) => Promise<T>;

const SendingContext = createContext<Sending>((send) => send());

/**
 * The changes of the screen of an invoice sent and not answered yet, counted: `count` above zero
 * while one is under way, so that the invoice is not recorded beside a correction the core has not
 * taken yet.
 */
export function InvoiceSends({
  children,
}: {
  readonly children: (count: number) => ReactNode;
}): ReactElement {
  const [count, setCount] = useState(0);
  const sending: Sending = async (send) => {
    setCount((under) => under + 1);
    try {
      return await send();
    } finally {
      setCount((under) => under - 1);
    }
  };
  return <SendingContext value={sending}>{children(count)}</SendingContext>;
}

/** Sends a change of the invoice, counted among those under way. */
export function useSending(): Sending {
  return useContext(SendingContext);
}

/** What `given` holds once a change was taken, until the invoice is read again: never a value. */
const SENT = Symbol("sent");

/**
 * A field of an invoice or of one of its lines, sent as typed once it is left or Return is
 * pressed, when it differs from what the core holds. A value the core refuses is said on the
 * field, the field keeping what was typed. A value taken waits for the invoice read again and then
 * shows what the core holds, as it writes it, whether it changed or not; nothing is sent while it
 * waits.
 */
export function InvoiceSentField({
  label,
  held,
  read,
  isFigure = false,
  after,
  send,
  onSent,
}: {
  readonly label: string;
  /** What the core holds, as it writes it. */
  readonly held: string;
  /** The invoice as the core read it last: a new one shows what the core holds. */
  readonly read: object;
  readonly isFigure?: boolean;
  /** What the value is counted in, after it: "€", "%". */
  readonly after?: string;
  readonly send: (typed: string) => Promise<null>;
  /** The change was taken: the invoice is read again. */
  readonly onSent: () => void;
}): ReactElement {
  const said = useRefusalSaid();
  const sending = useSending();
  const [typed, setTyped] = useState<{
    read: object;
    given: string | typeof SENT;
    text: string;
  }>({ read, given: held, text: held });
  const [error, setError] = useState<Said>(undefined);
  // The invoice read again takes the field once a change was taken, or when what the core holds
  // differs from what the field was given; otherwise what is typed stays.
  if (typed.read !== read) {
    setTyped(
      typed.given === SENT || typed.given !== held
        ? { read, given: held, text: held }
        : { ...typed, read },
    );
  }
  // The text under way: Return then leaving the field sends it once.
  const underWay = useRef<string | undefined>(undefined);

  async function change(): Promise<void> {
    const text = typed.text;
    if (typed.given === SENT || underWay.current === text) {
      return;
    }
    if (text === held) {
      setError(undefined);
      return;
    }
    underWay.current = text;
    const answer = await sending(() => sent(() => answerOrError(send(text))));
    underWay.current = undefined;
    if ("data" in answer) {
      setError(undefined);
      setTyped((now) => ({ ...now, given: SENT }));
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
        onValueChange={(text) => setTyped((now) => ({ ...now, text }))}
        onBlur={() => void change()}
        {...(after === undefined ? {} : { after })}
        {...(error === undefined ? {} : { error })}
      />
    </form>
  );
}
