import type { ReactElement } from "react";
import type { Icon } from "../icons.tsx";

/**
 * The hues of Prune A a badge is drawn in, its square in the soft tone of the hue and its icon in
 * its ink: a category of recipes, a kind of article or an actor is given one by the screen that
 * shows it. The names of before (`CatAmber`, `TypeIngredient`…) stay until the screens move to
 * Prune A (CPT-25.16 to CPT-25.22).
 */
export const BadgeColour = {
  Amber: "amber",
  Gold: "gold",
  Copper: "copper",
  Rose: "rose",
  Lavender: "lavender",
  Green: "green",
  Blue: "blue",
  Slate: "slate",
  Grey: "grey",
  Signal: "signal",
  Red: "red",
  CatAmber: "amber",
  CatGold: "gold",
  CatCopper: "copper",
  CatRose: "rose",
  CatLavender: "lavender",
  TypeIngredient: "green",
  TypeEmballage: "blue",
  TypeRevendu: "copper",
  TypeFournisseur: "slate",
  TypeAssistant: "blue",
  Incomplete: "signal",
} as const;
export type BadgeColour = (typeof BadgeColour)[keyof typeof BadgeColour];

/** The hues of a badge, each once, in the order of Prune A. */
export const BADGE_HUES: readonly BadgeColour[] = [...new Set(Object.values(BadgeColour))];

/**
 * The side of a badge in points: in a row of a menu (18), a chip (22), a line (24, 28), a card or
 * a row (32), the head of a page (44), a tile (48). `Small`, `Medium` and `Large` are 24, 32 and 48.
 */
export const BadgeSize = {
  Menu: "18",
  Chip: "22",
  Small: "24",
  Line: "28",
  Medium: "32",
  Head: "44",
  Large: "48",
} as const;
export type BadgeSize = (typeof BadgeSize)[keyof typeof BadgeSize];

export type BadgeProps = {
  readonly colour: BadgeColour;
  readonly icon: Icon;
  readonly size?: BadgeSize;
  /**
   * What the badge means, for a badge that says something the text beside it does not: without
   * it, the badge is hidden from assistive technology.
   */
  readonly label?: string;
};

/**
 * An icon on a square of its colour, which tells a category or a type at a glance. It holds its
 * icon: hovered, the icon plays its motion once.
 */
export function Badge({
  colour,
  icon: BadgeIcon,
  size = BadgeSize.Medium,
  label,
}: BadgeProps): ReactElement {
  const meaning =
    label === undefined ? { "aria-hidden": true } : { role: "img", "aria-label": label };
  return (
    <span {...meaning} className="ui-badge" data-colour={colour} data-size={size} data-icon-holder>
      <BadgeIcon />
    </span>
  );
}
