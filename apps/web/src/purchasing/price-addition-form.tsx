import {
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  FieldGrid,
  FieldGridColumns,
  FieldType,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type SubmitEvent, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto, PurchasePriceAddition, TypedRefusal } from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import type { AddedPrice } from "./offer-prices.ts";

/**
 * What is said beside an amount the core refused: left empty, written with a point that could
 * separate thousands as well as decimals (`1.234`), or no amount of zero or more.
 */
export function amountRefusal(t: TFunction, reason: TypedRefusal | null | undefined): string {
  if (reason === "empty") {
    return t("purchasing.article.prices.amountMissing");
  }
  if (reason === "ambiguous") {
    return t("purchasing.article.prices.amountAmbiguous");
  }
  return t("purchasing.article.prices.amountRefused");
}

/** Why a field of the form, or the form, was refused: said beside the field, or under the form. */
type Refusal = { readonly date?: string; readonly amount?: string; readonly form?: string };

/** What is said beside the day the core refused: left empty, not read as a day, or out of range. */
export function dateRefusal(t: TFunction, reason: TypedRefusal | null | undefined): string {
  if (reason === "empty") {
    return t("purchasing.article.prices.dateMissing");
  }
  if (reason === "not_a_day") {
    return t("purchasing.article.prices.dateUnread");
  }
  return t("purchasing.article.prices.dateRefused");
}

/** Why the core refused a price, on its field, or for the form. */
function refusalOf(
  t: TFunction,
  added: Exclude<Sent<unknown, ErrorDto>, { data: unknown }>,
): Refusal {
  if ("isUnreachable" in added) {
    return { form: t("purchasing.article.unreachable") };
  }
  const { failure } = added;
  if (failure.kind === "date_already_priced") {
    return {
      date: t("purchasing.article.prices.dateAlreadyPriced", { day: failure.data.day }),
    };
  }
  if (failure.kind === "invalid_input") {
    const field = refusedArgument(failure.data);
    if (field === "date") {
      return { date: dateRefusal(t, failure.data.reason) };
    }
    if (field === "amount") {
      return { amount: amountRefusal(t, failure.data.reason) };
    }
  }
  return { form: t("purchasing.article.changeFailed") };
}

/**
 * The form that saves a dated price of an offer, in its card, opened by "Changer le prix" of its
 * menu "…" (CPT-8 of the acceptance of 0.3.0-rc.1): its day, typed as text (the WebKit of
 * Safari 13.1 has no field of a date on the Mac), today at the venue as the core writes it
 * (`30 nov. 2026`) until the person types another, and again once a price is saved; and its amount
 * in euros as French writes it. Both are sent as they were typed: an amount the core
 * does not read is said beside its field, a day it refuses, or that already has a price, beside
 * the day. Once the core has the price, the amount is emptied. A current price grown old adds "Le
 * prix n'a pas changé", which saves its amount again from today. "Annuler" closes it. Opened, and
 * each time `focusAsked` grows, the amount takes the focus.
 */
export function PriceAdditionForm({
  offerId,
  label,
  today,
  unchanged,
  focusAsked,
  send,
  onCancel,
}: {
  readonly offerId: string;
  /** What the form is named by, the offer it changes the price of. */
  readonly label: string;
  /** Today at the venue, written as the core answered it with the prices: `30 nov. 2026`. */
  readonly today: string;
  /**
   * The amount of the current price, as a field holds it (`74,00`), when it grew old: "Le prix
   * n'a pas changé" saves it again from today.
   */
  readonly unchanged?: string;
  /** How many times the amount was asked for, by "Saisir un nouveau prix…" (⌥⌘P). */
  readonly focusAsked: number;
  /** Sends a change once those before it are answered, and tells the panel what it added. */
  readonly send: (change: () => Promise<AddedPrice | undefined>) => Promise<void>;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  // The day the person chose; until then, and once a price is saved, today as the core says it.
  const [chosenDate, setChosenDate] = useState<string | undefined>(undefined);
  const date = chosenDate ?? today;
  const [amount, setAmount] = useState("");
  const [refusal, setRefusal] = useState<Refusal>({});
  const [isSending, setIsSending] = useState(false);
  // Read at once by a second submission: the state above is only known at the next render.
  const isUnderWay = useRef(false);
  const dateInput = useRef<HTMLElement>(null);
  const amountInput = useRef<HTMLElement>(null);

  // Opened, and asked again from the menu Article, the form gives the focus to the amount, a frame
  // after the menu that opened it gave it back to its button.
  // biome-ignore lint/correctness/useExhaustiveDependencies: each request focuses once.
  useEffect(() => {
    const frame = requestAnimationFrame(() => amountInput.current?.focus());
    return () => cancelAnimationFrame(frame);
  }, [focusAsked]);

  function refuse(refused: Refusal): void {
    setRefusal(refused);
    (refused.date === undefined ? amountInput : dateInput).current?.focus();
  }

  async function add(addition: PurchasePriceAddition) {
    const added = await sent(() => answerOrError(desktopApi.addPurchasePrice(offerId, addition)));
    if ("data" in added) {
      setChosenDate(undefined);
      setAmount("");
      setRefusal({});
      return added.data;
    }
    refuse(refusalOf(t, added));
    return undefined;
  }

  async function sendOnce(addition: PurchasePriceAddition): Promise<void> {
    if (isUnderWay.current) {
      return;
    }
    isUnderWay.current = true;
    setIsSending(true);
    await send(() => add(addition));
    isUnderWay.current = false;
    setIsSending(false);
  }

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    await sendOnce({ date, amount });
  }

  return (
    <form className="article-prices-form" aria-label={label} noValidate onSubmit={submit}>
      <FieldGrid columns={FieldGridColumns.Two}>
        <Field
          label={t("purchasing.article.prices.date")}
          type={FieldType.Text}
          value={date}
          onValueChange={setChosenDate}
          required
          ref={dateInput}
          {...(refusal.date === undefined ? {} : { error: refusal.date })}
        />
        <Field
          label={t("purchasing.article.prices.amount")}
          type={FieldType.Decimal}
          value={amount}
          onValueChange={setAmount}
          placeholder={t("purchasing.article.prices.amountPlaceholder")}
          required
          ref={amountInput}
          {...(refusal.amount === undefined ? {} : { error: refusal.amount })}
        />
      </FieldGrid>
      <div className="article-inspector-actions">
        <Button onClick={onCancel}>{t("purchasing.article.cancel")}</Button>
        {unchanged === undefined ? null : (
          <Button onClick={() => void sendOnce({ date: today, amount: unchanged })}>
            {t("purchasing.article.prices.unchanged")}
          </Button>
        )}
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("purchasing.article.prices.saving") : undefined}
        >
          {t("purchasing.article.prices.save")}
        </Button>
      </div>
      {refusal.form === undefined ? null : (
        <p className="article-page-refusal" role="alert">
          {refusal.form}
        </p>
      )}
    </form>
  );
}
