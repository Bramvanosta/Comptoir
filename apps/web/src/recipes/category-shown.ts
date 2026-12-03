import {
  BadgeColour,
  CakeSliceIcon,
  CandyIcon,
  CitrusIcon,
  CookieIcon,
  CroissantIcon,
  EggIcon,
  type Icon,
  LayersIcon,
  MilkIcon,
} from "@comptoir/ui";
import type { Category } from "./listed-recipes.ts";

/** A colour a category takes, one of the set the API describes. */
export type CategoryColour = Category["colour"];
/** An icon a category takes, one of the set the API describes. */
export type CategoryIcon = Category["icon"];

/**
 * The colour of a category on a badge: the token of the same name (`--cat-gold` for `gold`). Keyed
 * by the set of the contract, so a colour the API adds or removes fails the type check here.
 */
export const CATEGORY_COLOUR: Readonly<Record<CategoryColour, BadgeColour>> = {
  amber: BadgeColour.CatAmber,
  gold: BadgeColour.CatGold,
  copper: BadgeColour.CatCopper,
  rose: BadgeColour.CatRose,
  lavender: BadgeColour.CatLavender,
};

/** The icon of a category, by its name in Lucide, in the order the mockup offers them. */
export const CATEGORY_ICON: Readonly<Record<CategoryIcon, Icon>> = {
  "cake-slice": CakeSliceIcon,
  cookie: CookieIcon,
  citrus: CitrusIcon,
  croissant: CroissantIcon,
  layers: LayersIcon,
  candy: CandyIcon,
  egg: EggIcon,
  milk: MilkIcon,
};

const isColour = (key: string): key is CategoryColour => key in CATEGORY_COLOUR;
const isIcon = (key: string): key is CategoryIcon => key in CATEGORY_ICON;

/** The colours a new category is offered, every one of the API's set, in the order of the domain. */
export const CATEGORY_COLOURS: readonly CategoryColour[] =
  Object.keys(CATEGORY_COLOUR).filter(isColour);
/** The icons a new category is offered, every one of the API's set, in the order of the mockup. */
export const CATEGORY_ICONS: readonly CategoryIcon[] = Object.keys(CATEGORY_ICON).filter(isIcon);
