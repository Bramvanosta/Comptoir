import { BadgeColour, iconOf, type RowBadge } from "@comptoir/ui";
import type { FinancingRowOf } from "../api/bindings.ts";

/**
 * The badge of a category of investments, as `Previsionnel-investissements` draws the first
 * investment of each (gap G-27.13-1): a house for "Aménagement", a cup for "Matériel", cutlery for
 * "Vaisselle", a printer for "Informatique". A category is named by the person: any other takes a
 * package on the slate of a charge.
 */
const BADGE_OF_A_CATEGORY: ReadonlyMap<string, RowBadge> = new Map([
  ["aménagement", { colour: BadgeColour.Slate, icon: iconOf("house") }],
  ["matériel", { colour: BadgeColour.Copper, icon: iconOf("coffee") }],
  ["vaisselle", { colour: BadgeColour.Rose, icon: iconOf("utensils") }],
  ["informatique", { colour: BadgeColour.Blue, icon: iconOf("printer") }],
]);

const ANY_OTHER_CATEGORY: RowBadge = { colour: BadgeColour.Slate, icon: iconOf("package") };

/** The badge of a category, whatever the case of its letters, as the core joins them. */
export function badgeOfACategory(category: string): RowBadge {
  return BADGE_OF_A_CATEGORY.get(category.toLocaleLowerCase("fr")) ?? ANY_OTHER_CATEGORY;
}

const OWN_CONTRIBUTION: RowBadge = { colour: BadgeColour.Green, icon: iconOf("user") };
const LOAN_WITH_INTEREST: RowBadge = { colour: BadgeColour.Blue, icon: iconOf("coins") };
const LOAN_WITHOUT_INTEREST: RowBadge = { colour: BadgeColour.Blue, icon: iconOf("hand") };
const AID: RowBadge = { colour: BadgeColour.Lavender, icon: iconOf("gift") };

/**
 * The badge of a row of the financing, as `Previsionnel-financement` draws them (gap G-27.13-1):
 * the own contribution a person on green; a loan on blue, coins with interest, a hand without, as
 * the bank loan and the honour loan; an aid a gift on lavender.
 */
export function badgeOfAFinancing(of: FinancingRowOf, isInterestFree: boolean): RowBadge {
  switch (of) {
    case "own_contribution":
      return OWN_CONTRIBUTION;
    case "loan":
      return isInterestFree ? LOAN_WITHOUT_INTEREST : LOAN_WITH_INTEREST;
    case "aid":
      return AID;
    default:
      return of satisfies never;
  }
}
