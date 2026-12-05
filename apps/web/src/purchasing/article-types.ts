import {
  BadgeColour,
  hueOfIcon,
  type Icon,
  iconOfKey,
  LeafIcon,
  PackageIcon,
  WheatIcon,
} from "@comptoir/ui";
import type { ArticleType, Unit } from "../api/bindings.ts";

/** The type of an article, as the core answers it. */
export type { ArticleType } from "../api/bindings.ts";

/** The types of article, in the order the screens list them. */
export const ARTICLE_TYPES: readonly ArticleType[] = ["ingredient", "packaging", "resold_as_it_is"];

/** The units an article is dosed in, in the order the screens list them. */
export const ARTICLE_UNITS: readonly Unit[] = ["gram", "kilogram", "millilitre", "litre", "piece"];

/** How a type of article shows: its colour and its icon on a badge, and its name in the catalog. */
export type TypeShown = {
  readonly colour: BadgeColour;
  readonly icon: Icon;
  readonly label: `articleType.${ArticleType}`;
};

/** Each type of article as the screens show it, in the order of the mockup. */
export const TYPE_SHOWN: Readonly<Record<ArticleType, TypeShown>> = {
  ingredient: {
    colour: BadgeColour.TypeIngredient,
    icon: WheatIcon,
    label: "articleType.ingredient",
  },
  packaging: {
    colour: BadgeColour.TypeEmballage,
    icon: PackageIcon,
    label: "articleType.packaging",
  },
  resold_as_it_is: {
    colour: BadgeColour.TypeRevendu,
    icon: LeafIcon,
    label: "articleType.resold_as_it_is",
  },
};

/**
 * The badge of an article: its own icon in the hue the catalogue gives it, or its type's. Articles,
 * the lines of a recipe and its sheet draw it alike.
 */
export function badgeOfArticle(article: { readonly type: ArticleType; readonly icon: string }): {
  readonly colour: BadgeColour;
  readonly icon: Icon;
} {
  const { colour, icon } = TYPE_SHOWN[article.type];
  return { colour: hueOfIcon(article.icon, colour), icon: iconOfKey(article.icon, icon) };
}
