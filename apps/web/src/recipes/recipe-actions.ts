import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type { ErrorDto } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { Path } from "../routes/paths.ts";

/** A write that did not go through: refused, or not answered. */
type Failed = { readonly failure: ErrorDto } | { readonly isUnreachable: true };

/** A recipe a menu acts on: its identifier and its name. */
export type RecipeActedOn = { readonly id: string; readonly name: string };

/** Says why a duplication or a deletion did not go through, or nothing when one is asked again. */
type Said = (said: string | undefined) => void;

/**
 * What the menus of a recipe do, its "…" on its page and the right click on its card: Dupliquer
 * makes a copy, which the core names, of the recipe without what a banner still holds, and opens
 * it; Supprimer first asks the core what holds the recipe. A recipe other recipes hold is kept and
 * they are said as the core joins their names; any other is hidden behind the banner of its
 * deletion, the deletion written at once and undone by "Annuler" (decisions.md, "A deletion
 * written at once, undone from the journal").
 */
export function useRecipeActions(onSaid: Said) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { removeLater, flush } = usePendingRemovals();

  const notDone = (failed: Failed) =>
    "isUnreachable" in failed ? t("recipes.page.unreachable") : t("recipes.page.changeFailed");

  async function duplicate(recipe: RecipeActedOn): Promise<void> {
    onSaid(undefined);
    // The core answers a line or a step just removed, or brought back, first, so that the copy is
    // made as the recipe is.
    await flush();
    const copy = await sent(() => answerOrError(desktopApi.duplicateRecipe(recipe.id)));
    if ("data" in copy) {
      void navigate(generatePath(Path.Recipe, { id: copy.data.id }));
      return;
    }
    onSaid(notDone(copy));
  }

  /** Sends the deletion, and says why when it did not go through. */
  async function sendTheDeletion(recipe: RecipeActedOn): Promise<string | undefined> {
    const deleted = await sent(() => answerOrError(desktopApi.deleteRecipe(recipe.id)));
    // A recipe the core no longer has is deleted all the same.
    if ("data" in deleted || ("failure" in deleted && deleted.failure.kind === "unknown_recipe")) {
      return undefined;
    }
    const why =
      "failure" in deleted && deleted.failure.kind === "recipe_in_use"
        ? t("recipes.page.usedNow", { uses: deleted.failure.data.usesShown })
        : notDone(deleted);
    return t("recipes.page.notDeleted", { name: recipe.name, why });
  }

  /** Deletes the recipe behind its banner, on the list of the recipes, and tells whether it is. */
  async function remove(recipe: RecipeActedOn): Promise<boolean> {
    onSaid(undefined);
    const uses = await sent(() => answerOrError(desktopApi.readRecipeUses(recipe.id)));
    if (!("data" in uses)) {
      onSaid(notDone(uses));
      return false;
    }
    if (uses.data.uses.length > 0) {
      onSaid(t("recipes.page.inUse", { uses: uses.data.usesShown }));
      return false;
    }
    const tile = generatePath(Path.Recipe, { id: recipe.id });
    removeLater({
      id: recipe.id,
      message: t("recipes.page.deleted", { name: recipe.name }),
      page: Path.Home,
      send: () => sendTheDeletion(recipe),
      undo: () => undoneOrSaid(t, { kind: "recipe", id: recipe.id }),
      focusWhenBack: () => document.querySelector<HTMLElement>(`a[href="${tile}"]`)?.focus(),
    });
    return true;
  }

  return { duplicate, remove, notDone };
}
