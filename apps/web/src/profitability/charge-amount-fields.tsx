import {
  Field,
  FieldGrid,
  FieldGridColumns,
  FieldType,
  Segmented,
  SegmentedSize,
} from "@comptoir/ui";
import type { ReactElement, Ref } from "react";
import { useTranslation } from "react-i18next";
import type { ChargePeriod } from "../api/bindings.ts";
import { type ChargeRefusal, useCheckedAmount } from "./fixed-charge-writes.ts";

const PERIODS: readonly ChargePeriod[] = ["month", "year"];

const isPeriod = (value: string): value is ChargePeriod =>
  PERIODS.some((period) => period === value);

/**
 * The amount of a charge and its period side by side (`Rentabilite-charge-nouvelle`): the amount
 * typed at the end of its field, as the core writes it ("420,00 €"), and "par mois" or "par an".
 */
export function AmountAndPeriod({
  amount,
  period,
  onAmount,
  onPeriod,
  refusal,
  amountRef,
  isLabelHidden = false,
}: {
  readonly amount: string;
  readonly period: ChargePeriod;
  readonly onAmount: (amount: string) => void;
  readonly onPeriod: (period: ChargePeriod) => void;
  readonly refusal: ChargeRefusal;
  readonly amountRef?: Ref<HTMLElement>;
  readonly isLabelHidden?: boolean;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <FieldGrid columns={FieldGridColumns.WithAction}>
      <div className="charge-amount">
        <Field
          label={t("profitability.venue.charges.amount")}
          isLabelHidden={isLabelHidden}
          type={FieldType.Decimal}
          value={amount}
          onValueChange={onAmount}
          {...(amountRef === undefined ? {} : { ref: amountRef })}
          {...(refusal.amount === undefined ? {} : { error: refusal.amount })}
        />
      </div>
      <Segmented
        label={t("profitability.venue.charges.period")}
        size={SegmentedSize.Small}
        options={[
          { value: "month", label: t("profitability.venue.charges.perMonth") },
          { value: "year", label: t("profitability.venue.charges.perYear") },
        ]}
        value={period}
        onValueChange={(chosen) => {
          if (isPeriod(chosen)) {
            onPeriod(chosen);
          }
        }}
      />
    </FieldGrid>
  );
}

/**
 * The day an amount counts from, as typed ("1er déc. 2026"), with what the core writes of the
 * amount being typed beneath it: its amount per month ("35,00 € par mois").
 */
export function DateWithTheMonth({
  date,
  onDate,
  amount,
  period,
  refusal,
  dateRef,
  said,
}: {
  /** What is said under the day until an amount is typed: what the days before keep. */
  readonly said?: string;
  readonly date: string;
  readonly onDate: (date: string) => void;
  readonly amount: string;
  readonly period: ChargePeriod;
  readonly refusal: ChargeRefusal;
  readonly dateRef?: Ref<HTMLElement>;
}): ReactElement {
  const { t } = useTranslation();
  const perMonth = useCheckedAmount(amount, period);
  const hint = perMonth ?? said;
  return (
    <Field
      label={t("profitability.venue.charges.from")}
      value={date}
      onValueChange={onDate}
      {...(hint === undefined ? {} : { hint })}
      {...(dateRef === undefined ? {} : { ref: dateRef })}
      {...(refusal.date === undefined ? {} : { error: refusal.date })}
    />
  );
}
