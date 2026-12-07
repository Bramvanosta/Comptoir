import { useCallback, useEffect, useRef, useState } from "react";
import { useDataChanged } from "../data/data-changed.ts";
import type * as Bindings from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import type { Category } from "./listed-recipes.ts";

/**
 * A recipe as its page shows it, as the core writes it: its name, its yield and its batch, its
 * category and its components.
 */
export type Recipe = Bindings.RecipeOnItsPage;
/**
 * A component of a recipe as its line shows it: an ingredient or a nested recipe, its quantity
 * written and whether minus can take a step from it, its note and the loss of an ingredient.
 */
export type Component = Bindings.ComponentOnItsPage;
/** The material cost of a recipe as its page shows it, every value written by the core. */
export type RecipeCost = Bindings.RecipeCostOnItsPage;
/** What changes a component: its quantity, its note or its loss. */
export type ComponentChange = Bindings.ComponentChange;
/** What changes a recipe: its name, its yield whole, or its category. */
export type RecipeChange = Bindings.RecipeChange;

/**
 * What the page of a recipe shows: the recipe and its material cost, and the categories, which
 * the picker lists and the badges of the recipe and of the recipes it nests are drawn from by the
 * category each carries.
 */
export type RecipeShown = {
  readonly recipe: Recipe;
  readonly cost: RecipeCost;
  /** Every category by its identifier, the map holding them in their order. */
  readonly categories: ReadonlyMap<string, Category>;
};

/** Where the page of a recipe is. */
export const PageStatus = {
  Loading: "loading",
  Failed: "failed",
  /** No recipe has the identifier of the path: it was deleted, or the address is wrong. */
  Unknown: "unknown",
  Shown: "shown",
} as const;
export type PageStatus = (typeof PageStatus)[keyof typeof PageStatus];

export type RecipePage =
  | { readonly status: typeof PageStatus.Loading }
  | { readonly status: typeof PageStatus.Failed }
  | { readonly status: typeof PageStatus.Unknown }
  | { readonly status: typeof PageStatus.Shown; readonly shown: RecipeShown };

/**
 * The three calls of the page, whatever the number of its components: the recipe, its cost and
 * the categories. Rejects when the core did not answer one of them, or refused the categories.
 * The cost is read through `answerOrError` too:
 * the core refuses it as `unknown_recipe` for a recipe no longer there, which must not reject
 * before the recipe's own refusal says the page is unknown.
 */
async function askForThePage(id: string): Promise<RecipePage> {
  const [recipe, cost, { categories }] = await Promise.all([
    answerOrError(desktopApi.readRecipe(id)),
    answerOrError(desktopApi.readRecipeCost(id)),
    desktopApi.listCategories(),
  ]);
  if (recipe.error?.kind === "unknown_recipe") {
    return { status: PageStatus.Unknown };
  }
  if (recipe.data === undefined || cost.data === undefined) {
    return { status: PageStatus.Failed };
  }
  const shown = {
    recipe: recipe.data,
    cost: cost.data,
    categories: new Map(categories.map((category) => [category.id, category])),
  };
  return { status: PageStatus.Shown, shown };
}

/**
 * The page of the recipe of the identifier given, once the core has answered, and what changes it.
 * A change sends what it changes, keeps what the core answers in place of what it held, then reads
 * the cost again: two calls, whatever the number of components. An addition or a removal also
 * reads the recipe again, beside the cost, so that what the page writes of the recipe, its count,
 * is the core's: three calls. A cost read for an earlier change that arrives after the cost of a
 * later one is dropped, and so is a recipe read for an earlier addition or removal that arrives
 * after the recipe read for a later one.
 */
export function useRecipePage(id: string) {
  const [page, setPage] = useState<RecipePage>({ status: PageStatus.Loading });
  const [isCostStale, setIsCostStale] = useState(false);
  const [isRecipeStale, setIsRecipeStale] = useState(false);
  const costReads = useRef(0);
  const recipeReads = useRef(0);
  const recipeKeeps = useRef(0);

  useEffect(() => {
    let isCurrent = true;
    askForThePage(id).then(
      (asked) => isCurrent && setPage(asked),
      () => isCurrent && setPage({ status: PageStatus.Failed }),
    );
    return () => {
      isCurrent = false;
    };
  }, [id]);

  const keep = useCallback((change: (shown: RecipeShown) => RecipeShown) => {
    setPage((current) =>
      current.status === PageStatus.Shown
        ? { status: PageStatus.Shown, shown: change(current.shown) }
        : current,
    );
  }, []);

  const readTheCostAgain = useCallback(async () => {
    costReads.current += 1;
    const read = costReads.current;
    let cost: RecipeCost | undefined;
    try {
      cost = await desktopApi.readRecipeCost(id);
    } catch {
      cost = undefined;
    }
    if (read !== costReads.current) {
      return;
    }
    setIsCostStale(cost === undefined);
    if (cost !== undefined) {
      const answered = cost;
      keep((shown) => ({ ...shown, cost: answered }));
    }
  }, [id, keep]);

  /** Keeps what changes the recipe: a recipe read again before it is not kept whole over it. */
  const keepInTheRecipe = useCallback(
    (change: (shown: RecipeShown) => RecipeShown) => {
      recipeKeeps.current += 1;
      keep(change);
    },
    [keep],
  );

  /**
   * Reads the recipe again and keeps what the core answers, as soon as it does, beside the cost
   * read again. A change, a nudge or a change of the recipe kept while it was read is newer than
   * what was read and does not change how many components the recipe has: only the count read is
   * then kept. When the core does not answer, what was kept of the addition or the removal stays
   * and the page says the recipe could not be read again.
   */
  const readTheRecipeAgain = useCallback(async () => {
    recipeReads.current += 1;
    const read = recipeReads.current;
    const keeps = recipeKeeps.current;
    const readTheRecipe = async () => {
      const recipe = await desktopApi.readRecipe(id).catch(() => undefined);
      if (read !== recipeReads.current) {
        return;
      }
      setIsRecipeStale(recipe === undefined);
      if (recipe === undefined) {
        return;
      }
      keep((shown) =>
        keeps === recipeKeeps.current
          ? { ...shown, recipe }
          : { ...shown, recipe: { ...shown.recipe, componentsShown: recipe.componentsShown } },
      );
    };
    await Promise.all([readTheRecipe(), readTheCostAgain()]);
  }, [id, keep, readTheCostAgain]);

  /** Keeps the recipe the core answered a change with, then reads its cost again. */
  const keepTheRecipe = useCallback(
    async (recipe: Recipe) => {
      keepInTheRecipe((shown) => ({ ...shown, recipe }));
      await readTheCostAgain();
    },
    [keepInTheRecipe, readTheCostAgain],
  );

  /**
   * Keeps every category in the order the core answered a creation, a renaming or a move: the
   * map holds them in that order. The cost does not depend on them.
   */
  const keepTheCategories = useCallback(
    (categories: readonly Category[]) => {
      keep((shown) => ({
        ...shown,
        categories: new Map(categories.map((category) => [category.id, category])),
      }));
    },
    [keep],
  );

  /** Keeps a component the core answered a change with, in its place, then reads the cost again. */
  const keepTheComponent = useCallback(
    async (component: Component) => {
      keepInTheRecipe((shown) => ({
        ...shown,
        recipe: {
          ...shown.recipe,
          components: shown.recipe.components.map((kept) =>
            kept.id === component.id ? component : kept,
          ),
        },
      }));
      await readTheCostAgain();
    },
    [keepInTheRecipe, readTheCostAgain],
  );

  /**
   * Forgets a component the core removed, so that its line leaves at once, then reads the recipe
   * and its cost again.
   */
  const forgetTheComponent = useCallback(
    async (component: Component) => {
      keepInTheRecipe((shown) => ({
        ...shown,
        recipe: {
          ...shown.recipe,
          components: shown.recipe.components.filter(({ id: kept }) => kept !== component.id),
        },
      }));
      await readTheRecipeAgain();
    },
    [keepInTheRecipe, readTheRecipeAgain],
  );

  /**
   * Keeps a component the core added, last, so that its line shows at once, then reads the recipe
   * and its cost again.
   */
  const keepTheAddedComponent = useCallback(
    async (component: Component) => {
      keepInTheRecipe((shown) => ({
        ...shown,
        recipe: { ...shown.recipe, components: [...shown.recipe.components, component] },
      }));
      await readTheRecipeAgain();
    },
    [keepInTheRecipe, readTheRecipeAgain],
  );

  // What the database holds changed, an assistant's write: the recipe and its cost are read again.
  useDataChanged(() => {
    if (page.status === PageStatus.Shown) {
      void readTheRecipeAgain();
    }
  });

  return {
    page,
    isCostStale,
    isRecipeStale,
    keepTheRecipe,
    keepTheCategories,
    keepTheComponent,
    keepTheAddedComponent,
    forgetTheComponent,
    readTheRecipeAgain,
  };
}
