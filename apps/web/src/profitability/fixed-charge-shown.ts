import type { TFunction } from "i18next";
import type { ShownFixedCharge, ShownFixedChargeAmount } from "../api/bindings.ts";

/**
 * The amount of the charge that holds today, or else its latest, which waits for its day: the
 * amounts come from the latest, and a charge always has one.
 */
export function currentAmountOf(charge: ShownFixedCharge): ShownFixedChargeAmount | undefined {
  return charge.amounts.find(({ standing }) => standing === "current") ?? charge.amounts[0];
}

/** The amount of today and its days, under the name of the charge selected. */
export function chargeHeld(t: TFunction, charge: ShownFixedCharge): string {
  const current = currentAmountOf(charge);
  return current === undefined
    ? ""
    : t("profitability.venue.charges.held", { line: current.label, held: current.held });
}

/**
 * What a row says under the name of its charge: the nearest amount to come and its day, or else
 * the amount before the one of today (`90,00 € par mois avant`); nothing for a charge of one
 * amount.
 */
export function chargeSaid(t: TFunction, charge: ShownFixedCharge): string | undefined {
  const waiting = charge.amounts.filter(({ standing }) => standing === "waiting");
  const nearest = waiting[waiting.length - 1];
  if (nearest !== undefined && nearest !== currentAmountOf(charge)) {
    return t("profitability.venue.charges.held", { line: nearest.label, held: nearest.held });
  }
  const current = currentAmountOf(charge);
  const before =
    current === undefined ? undefined : charge.amounts[charge.amounts.indexOf(current) + 1];
  return before === undefined
    ? undefined
    : t("profitability.venue.charges.before", { line: before.label });
}
