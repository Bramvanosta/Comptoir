import type { TFunction } from "i18next";
import type { ErrorDto, InvalidInput, TypedQuantity, Unit } from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { ARTICLE_UNITS, type ArticleType } from "../purchasing/article-types.ts";
import type { IngredientProposal, RecipeProposal } from "./component-proposals.ts";
import type { Component } from "./recipe-page.ts";

/**
 * What is about to be added: an article, a recipe, or an ingredient to create by its name. An
 * article and a recipe carry the key of their icon and the units a quantity of them may be typed
 * in, as the core answers them, the first the one they are dosed in.
 */
export type Chosen =
  | {
      readonly kind: "ingredient";
      readonly id: string;
      readonly name: string;
      readonly type: ArticleType;
      readonly icon: string;
      readonly units: readonly Unit[];
    }
  | {
      readonly kind: "recipe";
      readonly id: string;
      readonly name: string;
      readonly categoryId: string | null;
      readonly icon: string;
      readonly units: readonly Unit[];
    }
  | { readonly kind: "creation"; readonly name: string };

/** Why an addition was refused: said on the quantity, or under the form. */
type Refused = { readonly quantity?: string; readonly form?: string };

/** What became of an addition: the line added, or why not, said on the quantity or the form. */
export type Addition =
  | { readonly added: Component }
  | {
      readonly refused: Refused;
      /** What is chosen from now on: the ingredient created, when the line could not be added. */
      readonly chosen: Chosen;
    };

// What a new ingredient is dosed in unless the person chooses another unit (Q-408).
const UNIT_OF_A_NEW_INGREDIENT: Unit = "gram";
// The argument of an addition a refusal of the quantity names.
const QUANTITY_ARGUMENT = "quantity";

export function chosenOf(proposal: IngredientProposal | RecipeProposal): Chosen {
  return proposal.kind === "ingredient"
    ? {
        kind: "ingredient",
        id: proposal.id,
        name: proposal.name,
        type: proposal.type,
        icon: proposal.icon,
        units: proposal.units,
      }
    : {
        kind: "recipe",
        id: proposal.id,
        name: proposal.name,
        categoryId: proposal.categoryId,
        icon: proposal.icon,
        units: proposal.units,
      };
}

/**
 * The units a quantity of what is chosen may be typed in, the first the one it is dosed in: those
 * the core answered with an article or a recipe, any unit for an ingredient to create.
 */
export function unitsOf(chosen: Chosen): readonly Unit[] {
  return chosen.kind === "creation" ? ARTICLE_UNITS : chosen.units;
}

/** The unit a quantity of what is chosen is typed in until the person chooses another. */
export function firstUnitOf(chosen: Chosen): Unit {
  return chosen.kind === "creation"
    ? UNIT_OF_A_NEW_INGREDIENT
    : (chosen.units[0] ?? UNIT_OF_A_NEW_INGREDIENT);
}

type Failed = { readonly failure: ErrorDto } | { readonly isUnreachable: true };

/** What is said on the quantity the core refused: nothing typed, or no quantity it takes. */
function quantityRefusalOf(t: TFunction, refused: InvalidInput): string {
  return t(
    refused.reason === "empty"
      ? "recipes.page.adding.quantityMissing"
      : "recipes.page.quantityRefused",
  );
}

/**
 * Why an addition was not made: a quantity the core refuses said beside it, any other refusal
 * under the form, as a call not answered.
 */
function refusalOfAnAddition(t: TFunction, failed: Failed): Refused {
  if ("isUnreachable" in failed) {
    return { form: t("recipes.page.unreachable") };
  }
  const { failure } = failed;
  return failure.kind === "invalid_input" && refusedArgument(failure.data) === QUANTITY_ARGUMENT
    ? { quantity: quantityRefusalOf(t, failure.data) }
    : { form: t("recipes.page.changeFailed") };
}

/**
 * Creates the ingredient of the name typed, dosed in the unit of the quantity, once the core has
 * judged that quantity as an addition takes it: it, or why not, nothing created for a quantity no
 * component takes.
 */
async function created(
  t: TFunction,
  name: string,
  quantity: TypedQuantity,
): Promise<Extract<Chosen, { kind: "ingredient" }> | Refused> {
  const checked = await sent(() => answerOrError(desktopApi.checkComponentQuantity(quantity)));
  if (!("data" in checked)) {
    return refusalOfAnAddition(t, checked);
  }
  const answered = await sent(() =>
    answerOrError(desktopApi.createArticle({ name, type: "ingredient", unit: quantity.unit })),
  );
  if ("data" in answered) {
    const { id, type, unit, icon } = answered.data;
    // Its own unit first, as the core answers the units of an ingredient it proposes.
    const units = [unit, ...ARTICLE_UNITS.filter((other) => other !== unit)];
    return { kind: "ingredient", id, name: answered.data.name, type, icon, units };
  }
  if ("isUnreachable" in answered) {
    return { form: t("recipes.page.unreachable") };
  }
  switch (answered.failure.kind) {
    case "article_name_already_used":
      return { form: t("recipes.page.adding.nameUsed") };
    case "invalid_input":
      return { form: t("recipes.page.adding.nameRefused") };
    default:
      return { form: t("recipes.page.changeFailed") };
  }
}

/**
 * Adds what is chosen to the recipe, the quantity as typed in the unit chosen, after the
 * components it has; an ingredient to create is created first, dosed in that unit, once the core
 * has judged the quantity, then added. The calls are sent one after the other. When the
 * ingredient is created but its line is not added, it is what is chosen from then on, so that
 * trying again does not create it twice.
 */
export async function addition(
  t: TFunction,
  asked: {
    readonly recipeId: string;
    readonly chosen: Chosen;
    readonly quantity: TypedQuantity;
  },
): Promise<Addition> {
  const { recipeId, quantity } = asked;
  const chosen =
    asked.chosen.kind === "creation" ? await created(t, asked.chosen.name, quantity) : asked.chosen;
  if (!("kind" in chosen)) {
    return { refused: chosen, chosen: asked.chosen };
  }
  const of = chosen.kind === "ingredient" ? { articleId: chosen.id } : { recipeId: chosen.id };
  const added = await sent(() =>
    answerOrError(desktopApi.addComponent(recipeId, { ...of, quantity })),
  );
  return "data" in added
    ? { added: added.data }
    : { refused: refusalOfAnAddition(t, added), chosen };
}
