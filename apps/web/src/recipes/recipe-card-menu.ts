import { type MouseEvent, useEffect, useEffectEvent, useRef } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { Path } from "../routes/paths.ts";
import { listenToTheMenus } from "../shell/menu-events.tsx";
import type { Category } from "./listed-recipes.ts";
import { PRINT_ASKED } from "./print-asked.ts";
import { type RecipeActedOn, useRecipeActions } from "./recipe-actions.ts";

/**
 * The items of the menu of a recipe card, by their ids in `src-tauri/src/menu.rs`; a category under
 * "Changer de catégorie" is `CATEGORY` and its identifier.
 */
export const RecipeCardItem = {
  Open: "recipe-card:open",
  Sheet: "recipe-card:sheet",
  Duplicate: "recipe-card:duplicate",
  Print: "recipe-card:print",
  Delete: "recipe-card:delete",
  Category: "recipe-card:category:",
} as const;

/** The card a right click was on: its recipe and the category it is in, if any. */
export type CardClicked = RecipeActedOn & { readonly categoryId: string | null };

/**
 * The right click on a recipe card (CPT-25.27): the native menu of the shell, with the categories
 * in their order, the one of the recipe checked. The item chosen comes back as the event of the
 * menus and does what its button does: Ouvrir opens the page of the recipe, Fiche technique its
 * sheet, Dupliquer opens its copy, Imprimer la fiche… opens its sheet, which prints, Changer de
 * catégorie moves it, the list read again with `onChanged`, and Supprimer hides it behind the
 * banner of its deletion. Why a write did not go through is said with `onSaid`.
 */
export function useRecipeCardMenu({
  categories,
  onSaid,
  onChanged,
}: {
  readonly categories: readonly Category[];
  readonly onSaid: (said: string | undefined) => void;
  readonly onChanged: () => void;
}): (card: CardClicked) => (event: MouseEvent) => void {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const actions = useRecipeActions(onSaid);
  const clicked = useRef<CardClicked | undefined>(undefined);

  async function move(card: CardClicked, categoryId: string): Promise<void> {
    if (categoryId === card.categoryId) {
      return;
    }
    onSaid(undefined);
    const changed = await sent(() =>
      answerOrError(desktopApi.changeRecipe(card.id, { categoryId })),
    );
    if ("data" in changed) {
      onChanged();
      return;
    }
    onSaid(t("recipes.list.notMoved", { name: card.name, why: actions.notDone(changed) }));
  }

  const choose = useEffectEvent((id: string) => {
    const card = clicked.current;
    if (card === undefined) {
      return;
    }
    const page = generatePath(Path.Recipe, { id: card.id });
    const sheet = generatePath(Path.RecipeSheet, { id: card.id });
    switch (id) {
      case RecipeCardItem.Open:
        void navigate(page);
        return;
      case RecipeCardItem.Sheet:
        void navigate(sheet);
        return;
      case RecipeCardItem.Duplicate:
        void actions.duplicate(card);
        return;
      case RecipeCardItem.Print:
        void navigate(sheet, { state: PRINT_ASKED });
        return;
      case RecipeCardItem.Delete:
        void actions.remove(card);
        return;
      default:
        if (id.startsWith(RecipeCardItem.Category)) {
          void move(card, id.slice(RecipeCardItem.Category.length));
        }
    }
  });
  useEffect(() => listenToTheMenus((id) => choose(id)), []);

  return (card) => (event) => {
    event.preventDefault();
    clicked.current = card;
    // A menu the shell could not show leaves the card as it is.
    desktopApi
      .openRecipeCardMenu({
        categories: categories.map(({ id, name }) => ({ id, name })),
        categoryId: card.categoryId,
      })
      .catch(() => undefined);
  };
}
