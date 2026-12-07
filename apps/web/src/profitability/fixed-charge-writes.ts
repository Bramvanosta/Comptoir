import type { TFunction } from "i18next";
import { useEffect, useRef, useState } from "react";
import type { ChargePeriod, ErrorDto, ShownFixedCharges } from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";

/** The fields of a charge and of an amount, named as the core names them in a refusal. */
export type ChargeField = "name" | "amount" | "date";

/** Why the core refused a charge or an amount, said on the field it names, or for the form. */
export type ChargeRefusal = Partial<Record<ChargeField | "form", string>>;

/** A write of the charges that did not go through: refused, or not answered. */
export type NotDone = Exclude<Sent<ShownFixedCharges, ErrorDto>, { data: ShownFixedCharges }>;

/** An amount as typed in its fields: the amount, its period, and the day it counts from. */
export type TypedAmount = {
  readonly amount: string;
  readonly period: ChargePeriod;
  readonly date: string;
};

/** The order of the fields of a form, for the focus of the first one refused. */
export const CHARGE_FIELDS: readonly ChargeField[] = ["name", "amount", "date"];

/** Why a name, an amount or a day the core read was refused, on its field. */
function refusalOfAnInput(t: TFunction, field: string, reason: string | undefined): ChargeRefusal {
  if (field === "name") {
    return {
      name: t(
        reason === "empty"
          ? "profitability.venue.charges.nameMissing"
          : "profitability.venue.charges.nameRefused",
      ),
    };
  }
  if (field === "amount") {
    if (reason === "empty") {
      return { amount: t("profitability.venue.charges.amountMissing") };
    }
    return {
      amount: t(
        reason === "ambiguous"
          ? "profitability.venue.charges.amountAmbiguous"
          : "profitability.venue.charges.amountRefused",
      ),
    };
  }
  if (field === "date") {
    return {
      date: t(
        reason === "empty"
          ? "profitability.venue.charges.dateMissing"
          : "profitability.venue.charges.dateUnread",
      ),
    };
  }
  return { form: t("profitability.venue.changeFailed") };
}

/** Why the core refused a write of a charge or an amount, on the field it names, or for the form. */
export function refusalOf(t: TFunction, failed: NotDone): ChargeRefusal {
  if ("isUnreachable" in failed) {
    return { form: t("profitability.venue.unreachable") };
  }
  const { failure } = failed;
  switch (failure.kind) {
    case "invalid_input":
      return refusalOfAnInput(t, refusedArgument(failure.data), failure.data.reason);
    case "fixed_charge_name_already_used":
      return { name: t("profitability.venue.charges.nameTaken") };
    case "date_already_has_an_amount":
      return { date: t("profitability.venue.charges.dateTaken", { day: failure.data.day }) };
    case "charge_without_amount":
      return { form: t("profitability.venue.charges.withoutAmount") };
    case "unknown_fixed_charge":
    case "unknown_fixed_charge_amount":
      return { form: t("profitability.venue.charges.gone") };
    default:
      return { form: t("profitability.venue.changeFailed") };
  }
}

/** The first field a refusal names, in the order of the form, for the focus. */
export function firstRefused(refusal: ChargeRefusal): ChargeField | undefined {
  return CHARGE_FIELDS.find((field) => refusal[field] !== undefined);
}

/**
 * Sends a write of the charges once at a time: what the core answered, or why not. A second
 * submission while the first is under way sends nothing.
 */
export function useChargeWrite(): {
  readonly isSending: boolean;
  readonly send: (
    write: () => Promise<ShownFixedCharges>,
  ) => Promise<Sent<ShownFixedCharges, ErrorDto> | undefined>;
} {
  const [isSending, setIsSending] = useState(false);
  // Read at once by a second submission: the state above is only known at the next render.
  const isUnderWay = useRef(false);
  async function send(
    write: () => Promise<ShownFixedCharges>,
  ): Promise<Sent<ShownFixedCharges, ErrorDto> | undefined> {
    if (isUnderWay.current) {
      return undefined;
    }
    isUnderWay.current = true;
    setIsSending(true);
    const done = await sent(() => answerOrError(write()));
    isUnderWay.current = false;
    setIsSending(false);
    return done;
  }
  return { isSending, send };
}

/**
 * What the core writes of an amount being typed, its amount per month said (`35,00 € par mois`),
 * asked again each time the amount or its period changes, the last answer alone kept; nothing while
 * the amount is empty or one the core does not read. Nothing is written.
 */
export function useCheckedAmount(amount: string, period: ChargePeriod): string | undefined {
  const [said, setSaid] = useState<string | undefined>(undefined);
  const asked = useRef(0);
  useEffect(() => {
    asked.current += 1;
    const thisAsk = asked.current;
    if (amount.trim() === "") {
      setSaid(undefined);
      return;
    }
    void sent(() => answerOrError(desktopApi.checkFixedChargeAmount({ amount, period }))).then(
      (checked) => {
        if (thisAsk === asked.current) {
          setSaid("data" in checked ? checked.data.said : undefined);
        }
      },
    );
  }, [amount, period]);
  return said;
}

/**
 * Brings a form opened in the last rows of the inspector into view whole, then gives the focus to
 * its first field without scrolling again.
 */
export function showAndFocus(form: HTMLElement | null, first: HTMLElement | null): void {
  form?.scrollIntoView({ block: "nearest" });
  first?.focus({ preventScroll: true });
}
