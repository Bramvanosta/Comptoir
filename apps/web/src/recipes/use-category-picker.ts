import type { TFunction } from "i18next";
import { useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { CategoryCreation, ErrorDto } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import { refusalOfACategory, useInTurn } from "./category-writes.ts";
import type { Category } from "./listed-recipes.ts";
import type { Recipe } from "./recipe-page.ts";

/** What creates a category: its name as the kernel read it, its colour and its icon. */
export type CategoryCreationBody = CategoryCreation;

/** The place a category goes to, from 1, or none when it would leave the order. */
export type PlaceOf = (index: number, count: number) => number | undefined;

type ChoiceSent = Sent<Recipe, ErrorDto>;
type ChoiceFailed = Exclude<ChoiceSent, { data: Recipe }>;

/** What is said when the core refused a choice or a move of a category, or did not answer. */
function refusalOfAChoice(
  t: TFunction,
  failed: { readonly isUnreachable: true } | { readonly failure: ErrorDto },
): string {
  if ("isUnreachable" in failed) {
    return t("recipes.page.unreachable");
  }
  return failed.failure.kind === "unknown_category"
    ? t("recipes.category.unknown")
    : t("recipes.page.changeFailed");
}

export type PickerProps = {
  readonly recipe: Recipe;
  /** Every category, in its order. */
  readonly categories: readonly Category[];
  readonly onChanged: (recipe: Recipe) => Promise<void>;
  /** Every category, in its order, as the core answered a creation, a renaming or a move. */
  readonly onCategoriesChanged: (categories: readonly Category[]) => void;
};

/** What a move is: the category, the place it goes to, and what is said when it can go no further. */
export type Move = {
  readonly category: Category;
  readonly placeOf: PlaceOf;
  readonly atTheEdge?: string;
};

/**
 * The writes of the popover and what it says. Every write (a choice, a creation, a renaming, a
 * move) is given to one turn and sent once the one before has ended; what it answers is kept
 * inside its turn, so that the next write is judged on it. A choice clicked while another is under
 * way is not sent; the choice that follows a creation waits its turn.
 */
export function useCategoryPicker({
  recipe,
  categories,
  onChanged,
  onCategoriesChanged,
}: PickerProps) {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  const [said, setSaid] = useState<string | undefined>(undefined);
  const inTurn = useInTurn();
  const isChoosing = useRef(false);
  // The order as the core last answered it, which a write waiting its turn is judged on.
  const latest = useRef(categories);
  latest.current = categories;

  function keep(answered: readonly Category[]): void {
    latest.current = answered;
    onCategoriesChanged(answered);
  }

  function sendTheChoice(category: Category): Promise<ChoiceSent> {
    return sent(() =>
      answerOrError(desktopApi.changeRecipe(recipe.id, { categoryId: category.id })),
    );
  }

  async function keepTheChoice(
    changed: ChoiceSent,
    saidOf: (failed: ChoiceFailed) => string,
  ): Promise<void> {
    if ("data" in changed) {
      setRefusal(undefined);
      setIsOpen(false);
      await onChanged(changed.data);
      return;
    }
    setRefusal(saidOf(changed));
  }

  async function choose(category: Category): Promise<void> {
    if (category.id === recipe.categoryId) {
      setIsOpen(false);
      return;
    }
    if (isChoosing.current) {
      return;
    }
    isChoosing.current = true;
    const changed = await inTurn(() => sendTheChoice(category));
    isChoosing.current = false;
    await keepTheChoice(changed, (failed) => refusalOfAChoice(t, failed));
  }

  /**
   * The order once a category was created: read again from the core, which places it. Should the
   * read fail, the category is put last, where the creation says it is.
   */
  async function keepTheOrderWith(created: Category): Promise<void> {
    const read = await sent(() => answerOrError(desktopApi.listCategories()));
    keep("data" in read ? read.data.categories : [...latest.current, created]);
  }

  /** Creates a category, then makes it the recipe's; says why its name was refused, if it was. */
  async function create(body: CategoryCreationBody): Promise<string | undefined> {
    const done = await inTurn(async () => {
      const created = await sent(() => answerOrError(desktopApi.createCategory(body)));
      if (!("data" in created)) {
        return { refusal: refusalOfACategory(t, created) };
      }
      await keepTheOrderWith(created.data);
      return { category: created.data, changed: await sendTheChoice(created.data) };
    });
    if ("refusal" in done) {
      return done.refusal;
    }
    await keepTheChoice(done.changed, () =>
      t("recipes.category.createdNotChosen", { name: done.category.name }),
    );
    return undefined;
  }

  async function rename(category: Category, typed: string): Promise<string | undefined> {
    return inTurn(async () => {
      const renamed = await sent(() =>
        answerOrError(desktopApi.changeCategory(category.id, { name: typed })),
      );
      if (!("data" in renamed)) {
        return refusalOfACategory(t, renamed);
      }
      const { data } = renamed;
      keep(latest.current.map((kept) => (kept.id === data.id ? data : kept)));
      return undefined;
    });
  }

  function move({ category, placeOf, atTheEdge }: Move): Promise<void> {
    return inTurn(async () => {
      const order = latest.current;
      const index = order.findIndex(({ id }) => id === category.id);
      const position = placeOf(index, order.length);
      if (position === undefined) {
        setSaid(atTheEdge);
      }
      if (index < 0 || position === undefined || position === index + 1) {
        return;
      }
      const moved = await sent(() =>
        answerOrError(desktopApi.moveCategory(category.id, { position })),
      );
      if (!("data" in moved)) {
        setRefusal(refusalOfAChoice(t, moved));
        return;
      }
      keep(moved.data.categories);
      setRefusal(undefined);
      const count = moved.data.categories.length;
      setSaid(t("recipes.category.moved", { name: category.name, position, count }));
    });
  }

  function openOrClose(open: boolean): void {
    setIsOpen(open);
    setRefusal(undefined);
    setSaid(undefined);
  }

  return { isOpen, refusal, said, choose, create, rename, move, openOrClose };
}
