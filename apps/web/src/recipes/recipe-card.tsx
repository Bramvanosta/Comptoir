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
import { useTranslation } from "react-i18next";
import { generatePath, Link } from "react-router";
import type { MarginStateShown, ShownRateOfATile } from "../api/bindings.ts";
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
 * scale of Prune A's tile; none for a rate it did not draw.
 */
function useBarOf(
  rate: ShownRateOfATile | null | undefined,
  targetSaid: string | null,
): ReactElement | undefined {
  const { t } = useTranslation();
  if (rate === null || rate === undefined || rate.rateDrawn === null) {
    return undefined;
  }
  const label =
    targetSaid === null
      ? t("recipes.list.bar", { rate: rate.rateShown })
      : t("recipes.list.barWithTarget", { rate: rate.rateShown, target: targetSaid });
  return (
    <MarginBar
      drawn={rate.rateDrawn}
      tone={BAR_TONE[rate.state]}
      label={label}
      scale={MarginBarScale.Seventy}
      {...(rate.targetDrawn === null ? {} : { target: rate.targetDrawn })}
    />
  );
}

/**
 * The card of a recipe, which opens its page: its own icon in the hue of its category, its name,
 * its batch and its tile on the channel shown, as the core writes it (CPT-14.4): its cost per unit,
 * its rate in the tone of its state and its bar against the target, or "incomplet" and what the
 * cost misses, "Pas vendue ici", "Sur aucun canal", a base its cost per kilogram or litre alone.
 * A right click opens its menu (`onContextMenu`).
 */
export function RecipeCardLink({
  onContextMenu,
  targetSaid,
  ...card
}: ShownCard & {
  readonly onContextMenu: (event: MouseEvent) => void;
  /** The target of the channel shown, as the bar says it: "objectif 40 %". */
  readonly targetSaid: string | null;
}): ReactElement {
  const { recipe, colour } = card;
  const { tile } = recipe;
  const rate = tile?.rate;
  const bar = useBarOf(rate, targetSaid);
  return (
    <RecipeCard
      colour={colour}
      icon={iconOfKey(recipe.icon, ChefHatIcon)}
      name={recipe.name}
      batch={recipe.batchShown}
      cost={tile?.amountShown ?? ""}
      per={tile?.perShown ?? ""}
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
