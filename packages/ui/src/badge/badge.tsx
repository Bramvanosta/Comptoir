import type { ReactElement } from "react";
import type { Icon } from "../icons.tsx";

/**
 * The colours of the palette a badge is drawn in: each is a token of `tokens.css`, by its name. A
 * category of recipes or a type of article is given one of them by the screen that shows it.
 */
export const BadgeColour = {
  CatAmber: "cat-amber",
  CatGold: "cat-gold",
  CatCopper: "cat-copper",
  CatRose: "cat-rose",
  CatLavender: "cat-lavender",
  TypeIngredient: "type-ingredient",
  TypeEmballage: "type-emballage",
  TypeRevendu: "type-revendu",
  TypeFournisseur: "type-fournisseur",
  TypeAssistant: "type-assistant",
  Incomplete: "incomplete",
} as const;
export type BadgeColour = (typeof BadgeColour)[keyof typeof BadgeColour];

/** In a chip or a line, at the head of a tile, at the head of a page. */
export const BadgeSize = { Small: "small", Medium: "medium", Large: "large" } as const;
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
