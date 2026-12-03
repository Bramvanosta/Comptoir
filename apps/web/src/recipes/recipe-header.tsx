import { Badge, BadgeSize, InlineField, InlineFieldSize, Popover, TriggerLook } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { CategoryPicker } from "./category-picker.tsx";
import { RecipeMenu } from "./recipe-menu.tsx";
import { CATEGORY_COLOUR, CATEGORY_ICON } from "./category-shown.ts";
import { RecipeMode, RecipeModeSwitch } from "./recipe-mode-switch.tsx";
import type { Category } from "./listed-recipes.ts";
import { type Sent, sent } from "../api/sent.ts";
import type { Recipe } from "./recipe-page.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { YieldForm } from "./yield-form.tsx";

/** What is said beside the name when the core refused it, or did not answer. */
function refusalOfAName(
  t: TFunction,
  failed: Exclude<Sent<Recipe, ErrorDto>, { data: Recipe }>,
): string {
  if ("isUnreachable" in failed) {
    return t("recipes.page.unreachable");
  }
  const { failure } = failed;
  if (failure.kind === "recipe_name_already_used") {
    return failure.data.recipe === undefined
      ? t("recipes.creation.nameUsedByAnother")
      : t("recipes.creation.nameUsed", { name: failure.data.recipe.name });
  }
  if (failure.kind !== "invalid_input") {
    return t("recipes.page.changeFailed");
  }
  return t(
    failure.data.reason === "empty"
      ? "recipes.creation.nameMissing"
      : "recipes.creation.nameRefused",
  );
}

/**
 * The name of the recipe, edited where it is shown: the title of the page. What is typed is sent
 * as typed, and the core's refusal is said beside it.
 */
function RecipeName({
  recipe,
  onChanged,
}: {
  readonly recipe: Recipe;
  readonly onChanged: (recipe: Recipe) => Promise<void>;
}): ReactElement {
  const { t } = useTranslation();
  const [error, setError] = useState<string | undefined>(undefined);

  async function rename(typed: string): Promise<boolean> {
    const renamed = await sent(() =>
      answerOrError(desktopApi.changeRecipe(recipe.id, { name: typed })),
    );
    if ("data" in renamed) {
      setError(undefined);
      await onChanged(renamed.data);
      return true;
    }
    setError(refusalOfAName(t, renamed));
    return false;
  }

  return (
    <>
      {/* The title as assistive technology reads it; the field shows it to the eye. */}
      <h1 className="visually-hidden">{recipe.name}</h1>
      <InlineField
        label={t("recipes.page.name")}
        value={recipe.name}
        maxLength={LONGEST_NAME}
        size={InlineFieldSize.Title}
        onCommit={rename}
        onRevert={() => setError(undefined)}
        {...(error === undefined ? {} : { error })}
      />
    </>
  );
}

/** The chip of the yield, which opens the form that changes it. */
function YieldChip({
  recipe,
  onChanged,
}: {
  readonly recipe: Recipe;
  readonly onChanged: (recipe: Recipe) => Promise<void>;
}): ReactElement {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  return (
    <Popover
      trigger={{
        look: TriggerLook.Chip,
        label: recipe.batchShown,
        detail: t("recipes.page.perBatch"),
      }}
      label={t("recipes.page.yieldTitle")}
      open={isOpen}
      onOpenChange={setIsOpen}
    >
      <YieldForm
        recipe={recipe}
        onChanged={async (changed) => {
          setIsOpen(false);
          await onChanged(changed);
        }}
      />
    </Popover>
  );
}

/**
 * The head of the page: the badge of the category, the name edited in place, then the chips of
 * the category, which opens the choice of another, and of the yield, which changes from its chip;
 * on the right, the menu of the recipe, why what it was asked did not go through said under the
 * head. A recipe in no category shows no badge, and its chip says so.
 */
export function RecipeHeader({
  recipe,
  categories,
  onChanged,
  onCategoriesChanged,
}: {
  readonly recipe: Recipe;
  /** Every category, in its order. */
  readonly categories: readonly Category[];
  readonly onChanged: (recipe: Recipe) => Promise<void>;
  readonly onCategoriesChanged: (categories: readonly Category[]) => void;
}): ReactElement {
  const { t } = useTranslation();
  const category = categories.find(({ id }) => id === recipe.categoryId);
  const [said, setSaid] = useState<string | undefined>(undefined);
  return (
    <header className="recipe-page-head">
      <div className="recipe-page-facts">
        <div className="recipe-page-title">
          {category === undefined ? null : (
            <Badge
              colour={CATEGORY_COLOUR[category.colour]}
              icon={CATEGORY_ICON[category.icon]}
              size={BadgeSize.Large}
            />
          )}
          <div className="recipe-page-name">
            <p className="ui-label">{t("recipes.title")}</p>
            <RecipeName recipe={recipe} onChanged={onChanged} />
          </div>
        </div>
        <div className="recipe-page-chips">
          <CategoryPicker
            recipe={recipe}
            categories={categories}
            onChanged={onChanged}
            onCategoriesChanged={onCategoriesChanged}
          />
          <YieldChip recipe={recipe} onChanged={onChanged} />
        </div>
      </div>
      <div className="recipe-page-tools">
        <RecipeModeSwitch recipeId={recipe.id} mode={RecipeMode.Editing} />
        <RecipeMenu recipe={recipe} onSaid={setSaid} />
      </div>
      {said === undefined ? null : (
        // An alert, which assistive technology says as it arrives.
        <p className="recipe-page-refusal recipe-page-said" role="alert">
          {said}
        </p>
      )}
    </header>
  );
}
