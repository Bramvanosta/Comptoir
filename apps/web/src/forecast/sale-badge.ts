import { BadgeColour, iconOf, type RowBadge } from "@comptoir/ui";
import type { SaleWayKey } from "../api/bindings.ts";

/**
 * The badge of a sale by the way it is sold, as the mockups of Prévisionnel draw their four first
 * sales: a cup of tea for the visitors and their basket, a stall for a market, a gift for an
 * amount over the year, a fried egg for a gathering.
 */
export const BADGE_OF_THE_WAY: Readonly<Record<SaleWayKey, RowBadge>> = {
  visitors_and_basket: { colour: BadgeColour.Copper, icon: iconOf("tasse-the") },
  by_market: { colour: BadgeColour.Green, icon: iconOf("store") },
  amount_over_the_year: { colour: BadgeColour.Blue, icon: iconOf("gift") },
  gathering: { colour: BadgeColour.Lavender, icon: iconOf("egg-fried") },
};

/** The four ways in the order the empty Prévisionnel draws their badges (`Previsionnel-vide`). */
export const WAYS_OF_THE_EMPTY_STATE: readonly SaleWayKey[] = [
  "visitors_and_basket",
  "by_market",
  "amount_over_the_year",
  "gathering",
];
