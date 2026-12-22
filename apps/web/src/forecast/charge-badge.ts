import { BadgeColour, iconOf, type RowBadge } from "@comptoir/ui";
import type { ChargeRowOf } from "../api/bindings.ts";
import { BADGE_OF_THE_WAY } from "./sale-badge.ts";

/**
 * The sections of Charges, in the order of the mockups: what a row of each is, and what "Ajouter"
 * adds to it.
 */
export const ChargesPart = {
  EachMonth: "eachMonth",
  EachYear: "eachYear",
  You: "you",
  Staff: "staff",
  SharesOfSales: "sharesOfSales",
  Start: "start",
} as const;
export type ChargesPart = (typeof ChargesPart)[keyof typeof ChargesPart];

/** The sections in the order the screen draws them. */
export const CHARGES_PARTS: readonly ChargesPart[] = [
  ChargesPart.EachMonth,
  ChargesPart.EachYear,
  ChargesPart.You,
  ChargesPart.Staff,
  ChargesPart.SharesOfSales,
  ChargesPart.Start,
];

/**
 * The badge of a charge by its section (gap G-27.28-1): a charge has no icon of its own, as on
 * Établissement, so those of each month take the house of the venue, those of each year the
 * calendar of `Previsionnel-charges`, a share of sales the receipt of the card, the start the
 * package of the deposit.
 */
const BADGE_OF_A_CHARGE: Readonly<Record<ChargesPart, RowBadge>> = {
  eachMonth: { colour: BadgeColour.Slate, icon: iconOf("house") },
  eachYear: { colour: BadgeColour.Slate, icon: iconOf("calendar") },
  you: { colour: BadgeColour.Rose, icon: iconOf("receipt") },
  staff: { colour: BadgeColour.Copper, icon: iconOf("user") },
  sharesOfSales: { colour: BadgeColour.Blue, icon: iconOf("receipt-euro") },
  start: { colour: BadgeColour.Amber, icon: iconOf("package") },
};

/**
 * The badge of a row of "Toi", of the staff and of a helper, as `Previsionnel-charges-personnel`
 * draws them: the contributions, the pay and the time in rose, a person in copper, the helper of a
 * gathering with the badge of its sale.
 */
const BADGE_OF_A_ROW: Readonly<Partial<Record<ChargeRowOf, RowBadge>>> = {
  contributions: { colour: BadgeColour.Rose, icon: iconOf("receipt") },
  net_pay_aimed_for: { colour: BadgeColour.Rose, icon: iconOf("euro") },
  hours: { colour: BadgeColour.Rose, icon: iconOf("clock") },
  purchases_vat_rate: { colour: BadgeColour.Rose, icon: iconOf("receipt-euro") },
  vat_period: { colour: BadgeColour.Rose, icon: iconOf("calendar") },
  staff_member: { colour: BadgeColour.Copper, icon: iconOf("user") },
  helper: BADGE_OF_THE_WAY.gathering,
};

/** The badge of a row of a section: its own when it is not a charge, else its section's. */
export function badgeOf(part: ChargesPart, of: ChargeRowOf): RowBadge {
  return BADGE_OF_A_ROW[of] ?? BADGE_OF_A_CHARGE[part];
}
