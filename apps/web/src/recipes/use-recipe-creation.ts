import { useTranslation } from "react-i18next";
import { generatePath } from "react-router";
import type { ErrorDto, RecipeCreation } from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { type CreationRefusal, useCreation } from "../creation/use-creation.ts";
import { Path } from "../routes/paths.ts";
import { type TypedYield, yieldOf, yieldRefusalOf } from "./typed-yield.ts";

/** The fields of the form a refusal is said on. */
export type RecipeField = "name" | "quantity" | "noun";

/** What a person typed and chose in the form of a new recipe. */
export type TypedRecipe = TypedYield & { readonly name: string };

/** The creation of a recipe as it was typed: the core reads it and says what it refuses. */
export function creationOf(typed: TypedRecipe): RecipeCreation {
  return { name: typed.name, ...yieldOf(typed) };
}

/**
 * Creates a recipe through the core and opens its page once it is created; otherwise keeps why,
 * said on the field refused (another recipe has the name, or the core refuses what was typed, by
 * the field it names and why), for the form otherwise.
 */
export function useRecipeCreation() {
  const { t } = useTranslation();

  function refusalOf(error: ErrorDto): CreationRefusal<RecipeField> {
    if (error.kind === "recipe_name_already_used") {
      return {
        name:
          error.data.recipe === undefined
            ? t("recipes.creation.nameUsedByAnother")
            : t("recipes.creation.nameUsed", { name: error.data.recipe.name }),
      };
    }
    if (error.kind !== "invalid_input") {
      return { form: t("recipes.creation.unexpected") };
    }
    if (refusedArgument(error.data) === "name") {
      return {
        name: t(
          error.data.reason === "empty"
            ? "recipes.creation.nameMissing"
            : "recipes.creation.nameRefused",
        ),
      };
    }
    return yieldRefusalOf(t, error.data) ?? { form: t("recipes.creation.unexpected") };
  }

  return useCreation({
    send: (creation: RecipeCreation) => answerOrError(desktopApi.createRecipe(creation)),
    refusalOf,
    pathOf: ({ id }) => generatePath(Path.Recipe, { id }),
    unreachable: { form: t("recipes.creation.unreachable") },
  });
}
