import type {
  ShownSpending,
  ShownSpendingOfSupplier,
  SpendingPeriodGiven,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";

/** The period of the spending chosen in "Période": the month it ends with, none for the default. */
export type SpendingChoice = {
  /** The month the person chose (`2026-11`); none for the last month that has invoices. */
  readonly month: string | null;
  readonly period: SpendingPeriodGiven;
};

/** The spending first shown: the month of the last invoices, by default. */
export const SPENDING_BY_DEFAULT: SpendingChoice = { month: null, period: "month" };

/** What the core answered, none when the station has no invoice recorded. */
export type SpendingRead = { readonly spending: ShownSpending | null };

/** The key a choice is asked again for, at once. */
const keyOf = ({ month, period }: SpendingChoice): string => `${month ?? ""} ${period}`;

/**
 * The spending of the period chosen, asked again when the choice changes and once the database
 * changed (CPT-29.15): every supplier, its share and its amount, every word the core's.
 */
export function useSpending(choice: SpendingChoice) {
  return useAskedListing(
    (): Promise<SpendingRead> =>
      desktopApi.readSpending(choice.month, choice.period).then((spending) => ({ spending })),
    { atOnce: keyOf(choice) },
  );
}

/** The spending of one supplier over the period chosen, as its inspector shows it. */
export function useSpendingOfSupplier(supplierId: string, choice: SpendingChoice) {
  return useAskedListing(
    (): Promise<{ readonly spending: ShownSpendingOfSupplier | null }> =>
      desktopApi
        .readSpendingOfSupplier(supplierId, choice.month, choice.period)
        .then((spending) => ({ spending })),
    { atOnce: `${supplierId} ${keyOf(choice)}` },
  );
}
