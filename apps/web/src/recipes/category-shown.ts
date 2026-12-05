import {
  BadgeColour,
  type Icon,
  type IconChoice,
  iconOfKey,
  iconsOfTheGroup,
  LayersIcon,
} from "@comptoir/ui";
import type { Category } from "./listed-recipes.ts";

/** A colour a category takes, one of the set the API describes. */
export type CategoryColour = Category["colour"];
/** The icon of a category: a key of the catalogue of the icons, or `layers`. */
export type CategoryIcon = Category["icon"];

/**
 * The colour of a category on a badge: the token of the same name (`--hue-gold` for `gold`). Keyed
 * by the set of the contract, so a colour the API adds or removes fails the type check here; in
 * the order of the swatches of Prune A's popover of the category.
 */
export const CATEGORY_COLOUR: Readonly<Record<CategoryColour, BadgeColour>> = {
  gold: BadgeColour.Gold,
  amber: BadgeColour.Amber,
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

/** The group of the catalogue whose icons a new category is offered (CPT-25.18). */
const GROUP_OF_A_CATEGORY = "Pâtisseries et viennoiseries";

/**
 * The icons a new category is offered: those of the pastries and the viennoiseries of the
 * catalogue, in its order, each with its French name: the first eight while no name is typed,
 * then after the icons the core's search proposes for it (CPT-25.24).
 */
export const CATEGORY_ICONS: readonly IconChoice[] = iconsOfTheGroup(GROUP_OF_A_CATEGORY);

const isColour = (key: string): key is CategoryColour => key in CATEGORY_COLOUR;

/** The colours a new category is offered, every one of the API's set, in the order of Prune A. */
export const CATEGORY_COLOURS: readonly CategoryColour[] =
  Object.keys(CATEGORY_COLOUR).filter(isColour);
