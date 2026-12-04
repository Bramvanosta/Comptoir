import { CardFootTone, ChefHatIcon, iconOfKey, RateTone, RecipeCard } from "@comptoir/ui";
import type { MouseEvent, ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, Link } from "react-router";
import { Path } from "../routes/paths.ts";
import type { ShownCard } from "./recipes-groups.ts";

/** What the card of an incomplete recipe adds: "incomplet" where the rate will be, and its foot. */
function useIncompleteness({ recipe }: ShownCard) {
  const { t } = useTranslation();
  const { cost } = recipe;
  if (cost === null || cost.missingShown === null || cost.atLeastShown === null) {
    return {};
  }
  return {
    rate: t("recipes.list.incomplete"),
    rateTone: RateTone.Warn,
    foot: (
      <span className="recipes-card-at-least">
        {t("recipes.list.atLeast", { atLeast: cost.atLeastShown, missing: cost.missingShown })}
      </span>
    ),
    footTone: CardFootTone.Warn,
  };
}

/**
 * The card of a recipe, which opens its page: its own icon in the hue of its category, its name,
 * its batch and its material cost per unit, as the core writes them; when the cost is incomplete,
 * "incomplet" where M2 puts the rate, and at its foot what the cost is at least and what it misses.
 * A right click opens its menu (`onContextMenu`).
 */
export function RecipeCardLink({
  onContextMenu,
  ...card
}: ShownCard & { readonly onContextMenu: (event: MouseEvent) => void }): ReactElement {
  const { recipe, colour } = card;
  return (
    <RecipeCard
      colour={colour}
      icon={iconOfKey(recipe.icon, ChefHatIcon)}
      name={recipe.name}
      batch={recipe.batchShown}
      cost={recipe.cost?.amountShown ?? ""}
      per={recipe.cost?.perShown ?? ""}
      {...useIncompleteness(card)}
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
