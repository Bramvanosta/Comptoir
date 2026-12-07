import type { TFunction } from "i18next";
import { useRef, useState } from "react";
import type { ErrorDto } from "../api/bindings.ts";
import { answerOrError, refusedArgument } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";

/** The fields of an appliance, named as the core names them in a refusal. */
export type ApplianceField = "name" | "power" | "utilisation";

/** The fields of a new price of the kWh, named as the core names them in a refusal. */
export type KwhPriceField = "date" | "amount";

/** Why the core refused a write, said on the field it names, or for the form. */
export type Refusal<Field extends string> = Partial<Record<Field | "form", string>>;

/** A write that did not go through: refused, or not answered. */
export type NotDone = { readonly failure: ErrorDto } | { readonly isUnreachable: true };

/** The order of the fields of an appliance's form, for the focus of the first one refused. */
export const APPLIANCE_FIELDS: readonly ApplianceField[] = ["name", "power", "utilisation"];

/** The order of the fields of a new price, for the focus of the first one refused. */
export const KWH_PRICE_FIELDS: readonly KwhPriceField[] = ["date", "amount"];

/** Why a name, a power or a utilisation typed was refused, on its field. */
function refusalOfAnApplianceInput(
  t: TFunction,
  field: string,
  reason: string | undefined,
): Refusal<ApplianceField> {
  if (field === "name") {
    return {
      name: t(
        reason === "empty"
          ? "profitability.appliances.nameMissing"
          : "profitability.appliances.nameRefused",
      ),
    };
  }
  if (field === "power") {
    if (reason === "empty") {
      return { power: t("profitability.appliances.powerMissing") };
    }
    return {
      power: t(
        reason === "ambiguous"
          ? "profitability.appliances.powerAmbiguous"
          : "profitability.appliances.powerRefused",
      ),
    };
  }
  if (field === "utilisation") {
    return {
      utilisation: t(
        reason === "ambiguous"
          ? "profitability.appliances.utilisationAmbiguous"
          : "profitability.appliances.utilisationRefused",
      ),
    };
  }
  return { form: t("profitability.appliances.changeFailed") };
}

/** Why the core refused a write of an appliance, on the field it names, or for the form. */
export function applianceRefusalOf(t: TFunction, failed: NotDone): Refusal<ApplianceField> {
  if ("isUnreachable" in failed) {
    return { form: t("profitability.appliances.unreachable") };
  }
  const { failure } = failed;
  switch (failure.kind) {
    case "invalid_input":
      return refusalOfAnApplianceInput(t, refusedArgument(failure.data), failure.data.reason);
    case "appliance_name_already_used":
      return { name: t("profitability.appliances.nameTaken") };
    case "unknown_appliance":
      return { form: t("profitability.appliances.gone") };
    default:
      return { form: t("profitability.appliances.changeFailed") };
  }
}

/** Why the core refused a new price of the kWh, on the field it names, or for the form. */
export function kwhPriceRefusalOf(t: TFunction, failed: NotDone): Refusal<KwhPriceField> {
  if ("isUnreachable" in failed) {
    return { form: t("profitability.appliances.unreachable") };
  }
  const { failure } = failed;
  if (failure.kind === "date_already_has_a_value") {
    return { date: t("profitability.appliances.dateTaken", { day: failure.data.day }) };
  }
  if (failure.kind !== "invalid_input") {
    return { form: t("profitability.appliances.changeFailed") };
  }
  const field = refusedArgument(failure.data);
  const { reason } = failure.data;
  if (field === "date") {
    return {
      date: t(
        reason === "empty"
          ? "profitability.appliances.dateMissing"
          : "profitability.appliances.dateUnread",
      ),
    };
  }
  if (field === "amount") {
    if (reason === "empty") {
      return { amount: t("profitability.appliances.priceMissing") };
    }
    return {
      amount: t(
        reason === "ambiguous"
          ? "profitability.appliances.priceAmbiguous"
          : "profitability.appliances.priceRefused",
      ),
    };
  }
  return { form: t("profitability.appliances.changeFailed") };
}

/** The first field a refusal names, in the order of its form, for the focus. */
export function firstRefused<Field extends string>(
  refusal: Refusal<Field>,
  fields: readonly Field[],
): Field | undefined {
  return fields.find((field) => refusal[field] !== undefined);
}

/**
 * Sends writes one at a time: what the core answered, or why not. A second submission while the
 * first is under way sends nothing. `send` takes one write or several in turn, the next sent only
 * once the one before went through, so that a form whose fields take two commands says the first
 * refusal alone.
 */
export function useWrite(): {
  readonly isSending: boolean;
  readonly send: (
    ...writes: readonly (() => Promise<unknown>)[]
  ) => Promise<Sent<unknown, ErrorDto> | undefined>;
} {
  const [isSending, setIsSending] = useState(false);
  // Read at once by a second submission: the state above is only known at the next render.
  const isUnderWay = useRef(false);
  async function send(
    ...writes: readonly (() => Promise<unknown>)[]
  ): Promise<Sent<unknown, ErrorDto> | undefined> {
    if (isUnderWay.current) {
      return undefined;
    }
    isUnderWay.current = true;
    setIsSending(true);
    let done: Sent<unknown, ErrorDto> = { data: undefined };
    for (const write of writes) {
      done = await sent(() => answerOrError(write()));
      if (!("data" in done)) {
        break;
      }
    }
    isUnderWay.current = false;
    setIsSending(false);
    return done;
  }
  return { isSending, send };
}
