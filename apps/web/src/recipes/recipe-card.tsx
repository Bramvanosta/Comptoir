import {
  CardFootTone,
  ChefHatIcon,
  iconOfKey,
  MarginBar,
  MarginBarScale,
  MarginBarTone,
  RateTone,
  RecipeCard,
} from "@comptoir/ui";
import type { MouseEvent, ReactElement } from "react";
import { generatePath, Link } from "react-router";
import type { MarginStateShown, ShownRecipeTile } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import type { ShownCard } from "./recipes-groups.ts";

/** The tone of a rate by where it stands against the target (Q-1009). */
export const RATE_TONE: Readonly<Record<MarginStateShown, RateTone>> = {
  reached: RateTone.Good,
  under: RateTone.Bad,
  incomplete: RateTone.Warn,
  no_target: RateTone.Plain,
  no_vat_rate: RateTone.Warn,
};

const BAR_TONE: Readonly<Record<MarginStateShown, MarginBarTone>> = {
  reached: MarginBarTone.Good,
  under: MarginBarTone.Bad,
  incomplete: MarginBarTone.Warn,
  no_target: MarginBarTone.Plain,
  no_vat_rate: MarginBarTone.Warn,
};

/**
 * The bar of a rate the core drew, with the tick of the target when the channel has one, on the
 * scale of Prune A's tile, saying on hover and to assistive technology what the core says of the
 * margin; none for a rate it did not draw.
 */
function barOf(tile: ShownRecipeTile | null): ReactElement | undefined {
  const rate = tile?.rate;
  const said = tile?.marginSaid;
  if (
    rate === null ||
    rate === undefined ||
    rate.rateDrawn === null ||
    said === null ||
    said === undefined
  ) {
    return undefined;
  }
  return (
    <MarginBar
      drawn={rate.rateDrawn}
      tone={BAR_TONE[rate.state]}
      label={said}
      scale={MarginBarScale.Seventy}
      isToldOnHover
      {...(rate.targetDrawn === null ? {} : { target: rate.targetDrawn })}
    />
  );
}

/**
 * The card of a recipe, which opens its page: its own icon in the hue of its category, its name,
 * its batch and its tile on the channel shown, as the core writes it (CPT-14.4): its cost per unit,
 * its selling price when it is sold there, its rate in the tone of its state and its bar against
 * the target, told on hover, or "incomplet" and what the cost misses, "Pas vendue ici", "Sur aucun
 * canal", a base its cost per kilogram or litre alone. A right click opens its menu
 * (`onContextMenu`).
 */
export function RecipeCardLink({
  onContextMenu,
  ...card
}: ShownCard & {
  readonly onContextMenu: (event: MouseEvent) => void;
}): ReactElement {
  const { recipe, colour } = card;
  const { tile } = recipe;
  const rate = tile?.rate;
  const bar = barOf(tile);
  return (
    <RecipeCard
      colour={colour}
      icon={iconOfKey(recipe.icon, ChefHatIcon)}
      name={recipe.name}
      batch={recipe.batchShown}
      cost={tile?.amountShown ?? ""}
      per={tile?.perShown ?? ""}
      {...(tile?.soldAtShown === null || tile?.soldAtShown === undefined
        ? {}
        : { sold: tile.soldAtShown })}
      {...(rate === null || rate === undefined
        ? {}
        : { rate: rate.rateShown, rateTone: RATE_TONE[rate.state] })}
      {...(tile?.footShown === null || tile?.footShown === undefined
        ? {}
        : {
            foot: tile.footShown,
            footTone: tile.isFootAWarning ? CardFootTone.Warn : CardFootTone.Plain,
          })}
      {...(bar === undefined ? {} : { bar })}
    >
      {(content) => (
        <Link
          to={generatePath(Path.Recipe, { id: recipe.id })}
          className="recipes-card"
          onContextMenu={onContextMenu}
        >
          {content}
        </Link>
      )}
    </RecipeCard>
  );
}
