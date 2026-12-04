import { BadgeColour, type Icon, iconOfKey, LayersIcon } from "@comptoir/ui";
import type { Category } from "./listed-recipes.ts";

/** A colour a category takes, one of the set the API describes. */
export type CategoryColour = Category["colour"];
/** The icon of a category: a key of the catalogue of the icons, or `layers`. */
export type CategoryIcon = Category["icon"];

/**
 * The colour of a category on a badge: the token of the same name (`--hue-gold` for `gold`). Keyed
 * by the set of the contract, so a colour the API adds or removes fails the type check here.
 */
export const CATEGORY_COLOUR: Readonly<Record<CategoryColour, BadgeColour>> = {
  amber: BadgeColour.Amber,
  gold: BadgeColour.Gold,
  copper: BadgeColour.Copper,
  rose: BadgeColour.Rose,
  lavender: BadgeColour.Lavender,
  green: BadgeColour.Green,
  blue: BadgeColour.Blue,
  slate: BadgeColour.Slate,
};

/** The icon of a category drawn: its key's, or the layers for a key this version does not draw. */
export function categoryIcon(icon: CategoryIcon): Icon {
  return iconOfKey(icon, LayersIcon);
}

/**
 * The icons a new category is offered until it takes one of the catalogue by hand (CPT-25.18):
 * those of before the catalogue, in the order of the mockup, each a key of the catalogue but the
 * layers.
 */
export const CATEGORY_ICONS = [
  "cake-slice",
  "cookie",
  "citrus",
  "croissant",
  "layers",
  "candy",
  "egg",
  "milk",
] as const satisfies readonly CategoryIcon[];

/** An icon a new category is offered. */
export type OfferedCategoryIcon = (typeof CATEGORY_ICONS)[number];

const isColour = (key: string): key is CategoryColour => key in CATEGORY_COLOUR;

/** The colours a new category is offered, every one of the API's set, in the order of the domain. */
export const CATEGORY_COLOURS: readonly CategoryColour[] =
  Object.keys(CATEGORY_COLOUR).filter(isColour);
