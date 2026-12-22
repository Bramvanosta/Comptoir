import { BadgeColour, iconOf, type RowBadge, TrendingUpIcon } from "@comptoir/ui";
import type { SaleWayKey, ScenarioChangeOf } from "../api/bindings.ts";
import { BADGE_OF_THE_WAY } from "./sale-badge.ts";

const EVERY_SALE: RowBadge = { colour: BadgeColour.Copper, icon: TrendingUpIcon };
const CHARGE: RowBadge = { colour: BadgeColour.Slate, icon: iconOf("house") };
const PACKAGE: RowBadge = { colour: BadgeColour.Slate, icon: iconOf("package") };
const LOAN: RowBadge = { colour: BadgeColour.Blue, icon: iconOf("coins") };
const PAY: RowBadge = { colour: BadgeColour.Rose, icon: iconOf("euro") };

/**
 * The badge of a change of a scenario by what it is about (gap G-27.14-2): every sale the rising
 * line of `Previsionnel-scenario` on the copper of the first sale; a sale the badge of its way, as
 * on Ventes; a charge the house of Charges, an investment the package of a category of its own, a
 * loan the coins of Financement, the pay aimed for the euro of "Toi". A sale deleted since takes
 * the package on the slate of a charge.
 */
export function badgeOfAChange(of: ScenarioChangeOf, way: SaleWayKey | null): RowBadge {
  switch (of) {
    case "every_sale":
      return EVERY_SALE;
    case "sale":
      return way === null ? PACKAGE : BADGE_OF_THE_WAY[way];
    case "charge":
      return CHARGE;
    case "investment":
      return PACKAGE;
    case "loan":
      return LOAN;
    case "net_pay_aimed_for":
      return PAY;
    default:
      return of satisfies never;
  }
}
