import { useCallback, useEffect, useState } from "react";
import type { RecipeLabelShown } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { useDataChanged } from "../data/data-changed.ts";
import { PageStatus } from "./recipe-page.ts";
import type { SheetShown } from "./recipe-sheet.ts";

/** The tab Étiquette once shown: its recipe's sheet, which its toolbar is drawn from, and its label. */
export type LabelShown = SheetShown & { readonly label: RecipeLabelShown };

export type LabelPage =
  | { readonly status: typeof PageStatus.Loading }
  | { readonly status: typeof PageStatus.Failed }
  | { readonly status: typeof PageStatus.Unknown }
  | { readonly status: typeof PageStatus.Shown; readonly shown: LabelShown };

/**
 * The three calls of the tab, whatever the number of its components: the sheet, whose name,
 * category, icon and batch its toolbar shows, the label and the categories. A recipe the core
 * refuses as `unknown_recipe` is a recipe that is no longer there; any other refusal, or a call
 * not answered, a tab that failed.
 */
async function askForTheLabel(id: string): Promise<LabelPage> {
  const [sheet, label, { categories }] = await Promise.all([
    answerOrError(desktopApi.readRecipeSheet(id)),
    answerOrError(desktopApi.readRecipeLabel(id)),
    desktopApi.listCategories(),
  ]);
  if (sheet.error?.kind === "unknown_recipe" || label.error?.kind === "unknown_recipe") {
    return { status: PageStatus.Unknown };
  }
  if (sheet.data === undefined || label.data === undefined) {
    return { status: PageStatus.Failed };
  }
  const shown = {
    sheet: sheet.data,
    label: label.data,
    categories: new Map(categories.map((category) => [category.id, category])),
  };
  return { status: PageStatus.Shown, shown };
}

/** The tab of a recipe as it is read, and what reads it again once something it shows was changed. */
export type LabelRead = {
  readonly page: LabelPage;
  readonly readAgain: () => void;
};

/**
 * The tab Étiquette of the recipe of the identifier given (CPT-26.9), once the core has answered,
 * read again when what the database holds changed and when the tab itself changed something it
 * shows (the facts of an article typed from "Saisir").
 */
export function useRecipeLabel(id: string): LabelRead {
  const [page, setPage] = useState<LabelPage>({ status: PageStatus.Loading });
  useEffect(() => {
    let isCurrent = true;
    askForTheLabel(id).then(
      (asked) => isCurrent && setPage(asked),
      () => isCurrent && setPage({ status: PageStatus.Failed }),
    );
    return () => {
      isCurrent = false;
    };
  }, [id]);
  const readAgain = useCallback(() => {
    askForTheLabel(id).then(
      (asked) => asked.status === PageStatus.Shown && setPage(asked),
      () => undefined,
    );
  }, [id]);
  // What the database holds changed, an assistant's write: the tab shown is read again.
  useDataChanged(() => {
    if (page.status === PageStatus.Shown) {
      readAgain();
    }
  });
  return { page, readAgain };
}
