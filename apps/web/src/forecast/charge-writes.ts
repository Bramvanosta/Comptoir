import type { TFunction } from "i18next";
import { useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto } from "../api/bindings.ts";
import { answerOrError, refusedArgument } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";

/** The fields of the value a change of a scenario sets, as the core names them (CPT-27.24). */
const SCENARIO_VALUES: readonly string[] = ["percentage", "number", "months", "amount"];

/** Why the core refused a write of Charges: said on the field it names, or for the whole. */
export type ChargeRefusal = { readonly field?: string; readonly said: string };

/** A write that did not go through: refused, or not answered. */
type NotDone<Written> = Exclude<Sent<Written, ErrorDto>, { data: Written }>;

/**
 * The field a refusal of the core names, as the screen names it: `kept`, `hourlyCost`. A range
 * upside down is said on the low amount, as the core names it.
 */
function fieldOf(failure: ErrorDto): string | undefined {
  if (!("data" in failure) || failure.data === null || typeof failure.data !== "object") {
    return undefined;
  }
  if (failure.kind === "invalid_input") {
    return refusedArgument(failure.data);
  }
  return "field" in failure.data && typeof failure.data.field === "string"
    ? failure.data.field
    : undefined;
}

/**
 * What the screen says of a refusal of the core, by its kind: an amount below zero, a range upside
 * down, a rate out of its bounds, a month changed twice, a name taken or not a name, nothing or no
 * number typed, a depreciation, the months of a loan or the month of an aid out of their bounds,
 * a charge, a person, a sale, a change, an investment, a loan or an aid gone.
 */
function saidOf(t: TFunction, failure: ErrorDto): string {
  switch (failure.kind) {
    case "invalid_amount":
      return t("forecast.charges.refused.belowZero");
    case "invalid_range":
      return t("forecast.charges.refused.range");
    case "invalid_rate":
    case "invalid_vat_rate":
      return t("forecast.charges.refused.rate");
    case "month_already_changed":
      return t("forecast.charges.refused.monthChanged");
    case "invalid_description":
      return t("forecast.charges.refused.description");
    case "invalid_input": {
      const field = refusedArgument(failure.data);
      if (field === "name") {
        return t(
          failure.data.reason === "empty"
            ? "forecast.charges.refused.nameMissing"
            : "forecast.charges.refused.nameRefused",
        );
      }
      if (field === "note") {
        return t("forecast.charges.refused.noteRefused");
      }
      return t(
        failure.data.reason === "empty"
          ? "forecast.charges.refused.valueMissing"
          : "forecast.charges.refused.notANumber",
      );
    }
    case "name_taken":
      return t("forecast.charges.refused.nameTaken");
    case "sale_listed_twice":
      return t("forecast.charges.refused.listedTwice");
    case "unknown_sale":
      return t("forecast.charges.refused.saleGone");
    case "unknown_change":
      return t("forecast.charges.refused.changeGone");
    case "unknown_charge":
      return t("forecast.charges.refused.chargeGone");
    case "unknown_staff_member":
      return t("forecast.charges.refused.memberGone");
    case "invalid_depreciation":
      return t("forecast.charges.refused.depreciation");
    case "invalid_loan":
      return t(
        failure.data.field === "months"
          ? "forecast.charges.refused.months"
          : failure.data.field === "deferral"
            ? "forecast.charges.refused.deferral"
            : "forecast.charges.refused.yearlyRate",
      );
    case "invalid_month":
      return t("forecast.charges.refused.month");
    case "invalid_change":
      // A change of a scenario names its value, a change of the years of Sur 3 ans its year.
      return SCENARIO_VALUES.includes(failure.data.field)
        ? t("forecast.charges.refused.belowZero")
        : t("forecast.charges.refused.change");
    case "already_changed":
      return t("forecast.charges.refused.alreadyChanged");
    case "nothing_to_change":
      return t("forecast.charges.refused.nothingToChange");
    case "unknown_scenario":
      return t("forecast.charges.refused.scenarioGone");
    case "invalid_days":
      return t("forecast.charges.refused.firstMonthDays");
    case "unknown_investment":
      return t("forecast.charges.refused.investmentGone");
    case "unknown_financing":
      return t("forecast.charges.refused.financingGone");
    default:
      return t("forecast.charges.refused.failed");
  }
}

/** Why a write did not go through, on the field the core names when it names one. */
export function chargeRefusalOf<Written>(t: TFunction, notDone: NotDone<Written>): ChargeRefusal {
  if ("isUnreachable" in notDone) {
    return { said: t("forecast.charges.refused.unreachable") };
  }
  const field = fieldOf(notDone.failure);
  return {
    ...(field === undefined ? {} : { field }),
    said: saidOf(t, notDone.failure),
  };
}

/** The refusal said on a field, when it names that field. */
export function refusedOn(refusal: ChargeRefusal | undefined, field: string): { error?: string } {
  return refusal?.field === field ? { error: refusal.said } : {};
}

/**
 * Sends a write once at a time, and keeps the refusal of the core until the next one: what the
 * core answered goes to `onAnswered`. A second write asked while the first is under way sends
 * nothing.
 */
export function useChargeWrite<Written>(onAnswered: (written: Written) => void): {
  readonly isSending: boolean;
  readonly refusal: ChargeRefusal | undefined;
  readonly write: (asked: () => Promise<Written>) => Promise<boolean>;
  /**
   * Says what the screen refuses before it sends anything: a number of years or months not whole;
   * nothing, once what was refused is changed.
   */
  readonly refuse: (refusal: ChargeRefusal | undefined) => void;
} {
  const { t } = useTranslation();
  const [isSending, setIsSending] = useState(false);
  const [refusal, setRefusal] = useState<ChargeRefusal | undefined>(undefined);
  // Read at once by a second write: the state above is only known at the next render.
  const isUnderWay = useRef(false);
  async function write(asked: () => Promise<Written>): Promise<boolean> {
    if (isUnderWay.current) {
      return false;
    }
    isUnderWay.current = true;
    setIsSending(true);
    const done = await sent(() => answerOrError(asked()));
    isUnderWay.current = false;
    setIsSending(false);
    if ("data" in done) {
      setRefusal(undefined);
      onAnswered(done.data);
      return true;
    }
    setRefusal(chargeRefusalOf(t, done));
    return false;
  }
  return { isSending, refusal, write, refuse: setRefusal };
}
