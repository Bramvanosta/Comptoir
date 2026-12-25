import {
  BadgeColour,
  BadgeSize,
  ChefHatIcon,
  iconOfKey,
  InlineField,
  Popover,
  ToolbarSeparator,
  TriggerLook,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useLocation, useNavigate } from "react-router";
import type { ErrorDto } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { CategoryPicker } from "./category-picker.tsx";
import { CATEGORY_COLOUR } from "./category-shown.ts";
import { IconPicker } from "./icon-picker.tsx";
import type { Category } from "./listed-recipes.ts";
import { useHeadKept } from "./recipe-heads.ts";
import { RecipeMenu } from "./recipe-menu.tsx";
import { RecipeMode, RecipeModeSwitch } from "./recipe-mode-switch.tsx";
import type { Recipe } from "./recipe-page.ts";
import { asksTheYield } from "./yield-asked.ts";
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
 * The name of the recipe, edited where it is shown: the title of the toolbar. What is typed is sent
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
    <InlineField
      label={t("recipes.page.name")}
      value={recipe.name}
      maxLength={LONGEST_NAME}
      onCommit={rename}
      onRevert={() => setError(undefined)}
      {...(error === undefined ? {} : { error })}
    />
  );
}

/**
 * The yield in the subtitle, a text that opens the form that changes it; open as the page shows
 * when the technical sheet asked for the weight of a piece after baking (CPT-26.7), the location
 * then forgetting it so that going back does not open it again.
 */
function YieldOfTheRecipe({
  recipe,
  onChanged,
}: {
  readonly recipe: Recipe;
  readonly onChanged: (recipe: Recipe) => Promise<void>;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { pathname, state } = useLocation();
  const isAsked = asksTheYield(state);
  const [isOpen, setIsOpen] = useState(isAsked);
  useEffect(() => {
    if (isAsked) {
      void navigate(pathname, { replace: true, state: null });
    }
  }, [isAsked, navigate, pathname]);
  return (
    <Popover
      trigger={{
        look: TriggerLook.Text,
        label: t("recipes.page.batch", { batch: recipe.batchShown }),
        name: t("recipes.page.batchName", { batch: recipe.batchShown }),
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
        onCancel={() => setIsOpen(false)}
      />
    </Popover>
  );
}

/** What is said in the grid of the icons when the core refused the icon, or did not answer. */
function refusalOfAnIcon(t: TFunction, failed: Exclude<Sent<Recipe, ErrorDto>, { data: Recipe }>) {
  return "isUnreachable" in failed ? t("recipes.page.unreachable") : t("recipes.page.changeFailed");
}

/**
 * The toolbar of the page (P-15): back and forward, the recipe's own icon in the hue of its
 * category, grey in none, which opens the grid of the catalogue to choose another, its name edited
 * in place, and under it its batch, which opens the form of its yield, then what the core says of
 * its channels (CPT-14.7), then how many of its prices grew old (mockup Prix-ancien-recette); on the right, the chip of its category, which opens the
 * choice of another, the mode switch and the menu of the
 * recipe, which says why what it was asked did not go through.
 */
export function RecipeHeader({
  recipe,
  categories,
  onChanged,
  onCategoriesChanged,
  onSaid,
  oldPrices = 0,
  channelsSaid,
}: {
  readonly recipe: Recipe;
  /** What the core says of its channels after its batch: `vendue sur 3 canaux`, `coût incomplet`. */
  readonly channelsSaid?: string | undefined;
  /** How many prices its cost is costed at grew old: said after its batch. */
  readonly oldPrices?: number;
  /** Every category, in its order. */
  readonly categories: readonly Category[];
  readonly onChanged: (recipe: Recipe) => Promise<void>;
  readonly onCategoriesChanged: (categories: readonly Category[]) => void;
  readonly onSaid: (said: string | undefined) => void;
}): ReactElement {
  const { t } = useTranslation();
  const category = categories.find(({ id }) => id === recipe.categoryId);
  const badge = {
    colour: category === undefined ? BadgeColour.Grey : CATEGORY_COLOUR[category.colour],
    icon: iconOfKey(recipe.icon, ChefHatIcon),
  };
  useHeadKept(recipe.id, {
    name: recipe.name,
    subtitle: `${t("recipes.page.batch", { batch: recipe.batchShown })}${
      channelsSaid === undefined ? "" : t("recipes.page.afterTheBatch", { said: channelsSaid })
    }`,
    badge,
  });

  async function chooseTheIcon(icon: string): Promise<string | undefined> {
    const changed = await sent(() => answerOrError(desktopApi.changeRecipe(recipe.id, { icon })));
    if ("data" in changed) {
      await onChanged(changed.data);
      return undefined;
    }
    return refusalOfAnIcon(t, changed);
  }

  return (
    <ScreenToolbar
      title={<RecipeName recipe={recipe} onChanged={onChanged} />}
      subtitle={
        <>
          <YieldOfTheRecipe recipe={recipe} onChanged={onChanged} />
          {channelsSaid === undefined ? null : (
            <span>{t("recipes.page.afterTheBatch", { said: channelsSaid })}</span>
          )}
          {oldPrices === 0 ? null : (
            <span className="recipe-header-old">
              {t("recipes.page.afterTheBatch", {
                said: t("recipes.page.oldPrices", { count: oldPrices }),
              })}
            </span>
          )}
        </>
      }
      isReachedFromAList
      badge={
        <IconPicker
          icon={recipe.icon}
          name={recipe.name}
          badge={badge}
          size={BadgeSize.Medium}
          title={t("icons.ofTheRecipe")}
          onChoose={chooseTheIcon}
        />
      }
    >
      <CategoryPicker
        recipe={recipe}
        categories={categories}
        onChanged={onChanged}
        onCategoriesChanged={onCategoriesChanged}
      />
      <ToolbarSeparator />
      <RecipeModeSwitch recipeId={recipe.id} mode={RecipeMode.Editing} />
      <RecipeMenu recipe={recipe} onSaid={onSaid} />
    </ScreenToolbar>
  );
}
