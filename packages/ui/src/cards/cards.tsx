import type { ReactElement, ReactNode } from "react";
import { Badge, type BadgeColour, BadgeSize } from "../badge/badge.tsx";
import type { Icon } from "../icons.tsx";
import { Rate, RateTone } from "../marks/marks.tsx";

/** How many cards a row of the grid holds. */
export const CardColumns = { Two: "2", Three: "3", Four: "4" } as const;
export type CardColumns = (typeof CardColumns)[keyof typeof CardColumns];

export type CardGridProps = {
  readonly columns?: CardColumns;
  /** What the grid holds, for assistive technology: "Recettes de la catégorie Tartes". */
  readonly label?: string;
  readonly children: ReactNode;
};

/** Prune A's `CardGrid`: cards four to a row, 16 points apart. */
export function CardGrid({
  columns = CardColumns.Four,
  label,
  children,
}: CardGridProps): ReactElement {
  return (
    <ul className="ui-cards" aria-label={label} data-columns={columns}>
      {children}
    </ul>
  );
}

/** The tone of the foot of a card: as the rest, or what is missing (`warn`). */
export const CardFootTone = { Plain: "plain", Warn: "warn" } as const;
export type CardFootTone = (typeof CardFootTone)[keyof typeof CardFootTone];

export type RecipeCardProps = {
  /** The hue of the category, the stripe at the top. */
  readonly colour: BadgeColour;
  /** The recipe's own icon, in a badge before its name. */
  readonly icon?: Icon;
  readonly name: string;
  /** The batch as the core writes it: "12 pièces". */
  readonly batch: string;
  /** The rate of the recipe and its tone, against the target of the channel. */
  readonly rate?: string;
  readonly rateTone?: RateTone;
  /** The cost per unit, and the unit after it as the core writes it: "0,77 €", "/ pièce". */
  readonly cost: string;
  readonly per: string;
  /** The selling price of a recipe sold, under its cost, as the core writes it: "Vendue 6,50 € TTC". */
  readonly sold?: string;
  /** Where a base is used, or what an incomplete recipe misses. */
  readonly foot?: ReactNode;
  readonly footTone?: CardFootTone;
  /** The bar of the margin rate against the target (`MarginBar`), drawn in place of the foot. */
  readonly bar?: ReactNode;
  /**
   * What holds the card's content and fills the card: the link that opens the recipe. Without it,
   * a block.
   */
  readonly children?: (content: ReactElement) => ReactElement;
};

/**
 * Prune A's `RecipeCard`: a stripe of the category's hue, the name on two lines at most, the batch
 * and the rate, the cost per unit as a figure, the selling price under it when the recipe is sold,
 * and a foot, or the bar of the rate in its place.
 * Hovering the card moves its icon.
 */
export function RecipeCard({
  colour,
  icon,
  name,
  batch,
  rate,
  rateTone = RateTone.Plain,
  cost,
  per,
  sold,
  foot,
  footTone = CardFootTone.Plain,
  bar,
  children = (content) => <div>{content}</div>,
}: RecipeCardProps): ReactElement {
  const content = (
    <>
      <span className="ui-card-name">
        {icon === undefined ? null : <Badge colour={colour} icon={icon} size={BadgeSize.Line} />}
        <span className="ui-card-name-text">{name}</span>
      </span>
      <span className="ui-card-meta">
        <span>{batch}</span>
        {rate === undefined ? null : <Rate tone={rateTone}>{rate}</Rate>}
      </span>
      <span className="ui-card-cost">
        <b>{cost}</b>
        <span>{per}</span>
      </span>
      {sold === undefined ? null : <span className="ui-card-sold">{sold}</span>}
      {bar === undefined ? (
        <span
          className="ui-card-foot"
          data-tone={footTone === CardFootTone.Plain ? undefined : footTone}
        >
          {foot}
        </span>
      ) : (
        <span className="ui-card-bar">{bar}</span>
      )}
    </>
  );
  return (
    <li className="ui-card" data-colour={colour} data-icon-holder="">
      {children(content)}
    </li>
  );
}

export type EmptyStateProps = {
  /**
   * The badges of what the area will hold; each named by `id` when two may share a hue and an
   * icon, as two articles of one icon.
   */
  readonly marks: readonly {
    readonly id?: string;
    readonly colour: BadgeColour;
    readonly icon: Icon;
  }[];
  readonly title: string;
  /** One sentence on where to begin; none for a list that could not be loaded. */
  readonly text?: string;
  /** The actions, then the steps to follow. */
  readonly children?: ReactNode;
};

/** Prune A's `EmptyState`: the first launch of an area, its marks, a title and where to begin. */
export function EmptyState({ marks, title, text, children }: EmptyStateProps): ReactElement {
  return (
    <div className="ui-empty">
      <div className="ui-empty-marks">
        {marks.map((mark) => (
          <Badge
            key={mark.id ?? `${mark.colour}-${mark.icon.displayName ?? ""}`}
            colour={mark.colour}
            icon={mark.icon}
            size={BadgeSize.Head}
          />
        ))}
      </div>
      <h2 className="ui-empty-title">{title}</h2>
      {text === undefined ? null : <p className="ui-empty-text">{text}</p>}
      {children}
    </div>
  );
}
