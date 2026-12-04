import { Popover, TriggerLook } from "@comptoir/ui";
import { type ReactElement, type Ref, useId, useRef } from "react";
import { useTranslation } from "react-i18next";
import { CategoryCreation } from "./category-creation.tsx";
import { CATEGORY_COLOUR, categoryIcon } from "./category-shown.ts";
import { CategoryRow, type CategoryRowActions, Step } from "./category-row.tsx";
import type { Category } from "./listed-recipes.ts";
import { placeAtHeight } from "./place-at-height.ts";
import { type PickerProps, type PlaceOf, useCategoryPicker } from "./use-category-picker.ts";

const stepFrom =
  (step: Step): PlaceOf =>
  (index, count) => {
    const place = index + 1 + step;
    return place >= 1 && place <= count ? place : undefined;
  };

/**
 * The categories in their order, each a row, then the hint of the handles and what the popover
 * says: a move, in a region that announces it, and a refusal.
 */
function CategoryList({
  recipe,
  categories,
  firstChoice,
  actions,
  said,
  refusal,
  list,
}: {
  readonly recipe: PickerProps["recipe"];
  readonly categories: readonly Category[];
  /** The choice the focus goes to when the popover opens: the recipe's, or the first. */
  readonly firstChoice: Ref<HTMLButtonElement>;
  readonly actions: CategoryRowActions;
  readonly said: string | undefined;
  readonly refusal: string | undefined;
  readonly list: Ref<HTMLUListElement>;
}): ReactElement {
  const { t } = useTranslation();
  const hintId = useId();
  const focused = categories.find(({ id }) => id === recipe.categoryId) ?? categories[0];
  return (
    <div>
      <ul ref={list} className="category-picker-list" aria-label={t("recipes.category.list")}>
        {categories.map((category) => (
          <CategoryRow
            key={category.id}
            category={category}
            isCurrent={category.id === recipe.categoryId}
            hintId={hintId}
            {...(category.id === focused?.id ? { choiceRef: firstChoice } : {})}
            actions={actions}
          />
        ))}
      </ul>
      <p id={hintId} className="visually-hidden">
        {t("recipes.category.moveHint")}
      </p>
      <p className="visually-hidden" aria-live="polite">
        {said}
      </p>
      <p className="category-picker-refusal" aria-live="polite">
        {refusal}
      </p>
    </div>
  );
}

/**
 * The chip of the category of a recipe in the toolbar of its page, its badge and its name, which
 * opens the choice of another under its title: the categories in their order, the recipe's marked
 * and focused, each renamed in place and moved by its handle, then the form of a new category,
 * which becomes the recipe's. A choice closes the popover, the
 * focus back on the category. A refusal is said in the popover, which stays open; a move is said too.
 */
export function CategoryPicker(props: PickerProps): ReactElement {
  const { recipe, categories } = props;
  const { t } = useTranslation();
  const list = useRef<HTMLUListElement>(null);
  const firstChoice = useRef<HTMLButtonElement>(null);
  const picker = useCategoryPicker(props);
  const current = categories.find(({ id }) => id === recipe.categoryId);
  const shown = current === undefined ? t("recipes.list.withoutCategory") : current.name;
  const badge =
    current === undefined
      ? {}
      : { badge: { colour: CATEGORY_COLOUR[current.colour], icon: categoryIcon(current.icon) } };

  const actions: CategoryRowActions = {
    onChosen: picker.choose,
    onRenamed: picker.rename,
    onStepped: (category, step) =>
      picker.move({
        category,
        placeOf: stepFrom(step),
        atTheEdge: t(
          step === Step.Up ? "recipes.category.alreadyFirst" : "recipes.category.alreadyLast",
          {
            name: category.name,
          },
        ),
      }),
    onDropped: (category, clientY) => {
      const dragged = categories.findIndex(({ id }) => id === category.id);
      const place = placeAtHeight(list.current, dragged, clientY);
      picker.move({ category, placeOf: () => place });
    },
  };

  return (
    <Popover
      trigger={{
        look: TriggerLook.Chip,
        label: shown,
        name: t("recipes.category.chip", { name: shown }),
        ...badge,
      }}
      label={t("recipes.category.title")}
      open={picker.isOpen}
      onOpenChange={picker.openOrClose}
      initialFocus={firstChoice}
    >
      {/* The dialog is named by it already: shown to the eye alone. */}
      <p className="category-picker-title" aria-hidden="true">
        {t("recipes.category.title")}
      </p>
      <CategoryList
        recipe={recipe}
        categories={categories}
        firstChoice={firstChoice}
        actions={actions}
        said={picker.said}
        refusal={picker.refusal}
        list={list}
      />
      <CategoryCreation onCreate={picker.create} />
    </Popover>
  );
}
