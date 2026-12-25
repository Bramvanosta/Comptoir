import { useCallback, useEffect, useState } from "react";
import type * as Bindings from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { useDataChanged } from "../data/data-changed.ts";
import { CATEGORY_COLOUR, categoryIcon } from "./category-shown.ts";
import type { BadgeShown } from "./component-line.tsx";
import type { Category } from "./listed-recipes.ts";
import { PageStatus } from "./recipe-page.ts";

/** The technical sheet of a recipe as the core writes it. */
export type Sheet = Bindings.ShownRecipeSheet;

/** The sheet once shown, with every category by its identifier, which its badges are drawn from. */
export type SheetShown = {
  readonly sheet: Sheet;
  readonly categories: ReadonlyMap<string, Category>;
};

export type SheetPage =
  | { readonly status: typeof PageStatus.Loading }
  | { readonly status: typeof PageStatus.Failed }
  | { readonly status: typeof PageStatus.Unknown }
  | { readonly status: typeof PageStatus.Shown; readonly shown: SheetShown };

/**
 * The two calls of the sheet, whatever the number of its components and its steps: the sheet and
 * the categories. A sheet the core refuses as `unknown_recipe` is a recipe that is no longer
 * there; any other refusal, or a call not answered, a sheet that failed.
 */
async function askForTheSheet(id: string): Promise<SheetPage> {
  const [sheet, { categories }] = await Promise.all([
    answerOrError(desktopApi.readRecipeSheet(id)),
    desktopApi.listCategories(),
  ]);
  if (sheet.error?.kind === "unknown_recipe") {
    return { status: PageStatus.Unknown };
  }
  if (sheet.data === undefined) {
    return { status: PageStatus.Failed };
  }
  const shown = {
    sheet: sheet.data,
    categories: new Map(categories.map((category) => [category.id, category])),
  };
  return { status: PageStatus.Shown, shown };
}

/** The badge of a category, none for a recipe in no category. */
export function badgeOfCategory(category: Category | undefined): BadgeShown | undefined {
  return category === undefined
    ? undefined
    : { colour: CATEGORY_COLOUR[category.colour], icon: categoryIcon(category.icon) };
}

/** The sheet of a recipe as it is read, and what reads it again once something it shows was changed. */
export type SheetRead = {
  readonly page: SheetPage;
  readonly readAgain: () => void;
};

/**
 * The technical sheet of the recipe of the identifier given, once the core has answered, read
 * again when what the database holds changed and when the sheet itself changed something it shows
 * (the facts of an article typed from its column, CPT-26.7).
 */
export function useRecipeSheet(id: string): SheetRead {
  const [page, setPage] = useState<SheetPage>({ status: PageStatus.Loading });
  useEffect(() => {
    let isCurrent = true;
    askForTheSheet(id).then(
      (asked) => isCurrent && setPage(asked),
      () => isCurrent && setPage({ status: PageStatus.Failed }),
    );
    return () => {
      isCurrent = false;
    };
  }, [id]);
  const readAgain = useCallback(() => {
    askForTheSheet(id).then(
      (asked) => asked.status === PageStatus.Shown && setPage(asked),
      () => undefined,
    );
  }, [id]);
  // What the database holds changed, an assistant's write: the sheet shown is read again.
  useDataChanged(() => {
    if (page.status === PageStatus.Shown) {
      readAgain();
    }
  });
  return { page, readAgain };
}
