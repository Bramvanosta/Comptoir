import { Badge, BadgeColour, BadgeSize, TriangleAlertIcon } from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, Link } from "react-router";
import type { ShownCostPerUnit, ShownRecipe } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";

/** The material cost per unit of the yield, after the at least the core writes when it misses something. */
function CostPerUnit({ cost }: { readonly cost: ShownCostPerUnit }): ReactElement {
  return (
    <span className="recipe-tile-cost">
      {cost.atLeastShown === null ? null : <small>{cost.atLeastShown} </small>}
      <b>{cost.amountShown}</b> <small>{cost.perShown}</small>
    </span>
  );
}

/**
 * The tile of a recipe, which opens its page: its name, its batch and its material cost per unit,
 * on the colour of its category, as the core writes them; and, when the cost is incomplete, a
 * badge in the corner and a line under the cost that say what it misses, the cost then an at
 * least. The badge says it to assistive technology and the line to the eye, which assistive
 * technology does not read again.
 */
export function RecipeTile({
  recipe,
  colour,
}: {
  readonly recipe: ShownRecipe;
  /** The colour of the category of the recipe, none for a recipe in no category. */
  readonly colour: BadgeColour | undefined;
}): ReactElement {
  const { t } = useTranslation();
  const { cost } = recipe;
  const missing = cost?.missingShown ?? null;
  return (
    <Link
      to={generatePath(Path.Recipe, { id: recipe.id })}
      className="recipe-tile"
      data-colour={colour}
      data-incomplete={missing === null ? undefined : ""}
    >
      <strong className="recipe-tile-name">{recipe.name}</strong>
      {missing === null ? null : (
        <span className="recipe-tile-incomplete">
          <Badge
            colour={BadgeColour.Incomplete}
            icon={TriangleAlertIcon}
            size={BadgeSize.Small}
            label={t("recipes.list.incomplete", { missing })}
          />
        </span>
      )}
      <span className="recipe-tile-bottom">
        <span className="recipe-tile-batch">{recipe.batchShown}</span>
        {cost === null ? null : <CostPerUnit cost={cost} />}
      </span>
      {missing === null ? null : (
        <span className="recipe-tile-missing" aria-hidden="true">
          {missing}
        </span>
      )}
    </Link>
  );
}
