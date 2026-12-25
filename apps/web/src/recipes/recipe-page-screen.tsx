import { BannerClosing, Content, Split, UndoBanner } from "@comptoir/ui";
import { type ReactElement, type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import { Link, useLocation, useMatch, useNavigate, useParams } from "react-router";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { isOld, useOldPriceDays } from "../purchasing/old-prices.ts";
import { Path } from "../routes/paths.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { ComponentLines } from "./component-lines.tsx";
import { createdFromAPhotoIn } from "./created-from-a-photo.ts";
import type { Category } from "./listed-recipes.ts";
import { useRecipeChannels } from "./recipe-channels.ts";
import { RecipeChannels } from "./recipe-channels.tsx";
import { RecipeHeader } from "./recipe-header.tsx";
import { useFullCost } from "./full-cost.ts";
import { headOf } from "./recipe-heads.ts";
import { RecipeInspector } from "./recipe-inspector.tsx";
import { type LabelRead, useRecipeLabel } from "./recipe-label.ts";
import { RecipeLabel } from "./recipe-label.tsx";
import { type Component, PageStatus, type RecipeShown, useRecipePage } from "./recipe-page.ts";
import { type SheetRead, useRecipeSheet } from "./recipe-sheet.ts";
import { RecipeSheet } from "./recipe-sheet.tsx";
import { useRecipeSteps } from "./recipe-steps.ts";
import { RecipeSteps } from "./recipe-steps.tsx";
import { useRecipesInTheSidebar } from "./recipes-in-the-sidebar.ts";
import "./recipe-page.css";

/**
 * Gives the sidebar the sub-entries of Recettes, read again when what they count may have changed:
 * the category of the recipe, its cost complete or not, the categories.
 */
function useRecipeInTheSidebar({ recipe, cost, categories }: RecipeShown): void {
  useRecipesInTheSidebar(
    recipe.categoryId,
    JSON.stringify([recipe.categoryId, cost.isIncomplete, [...categories.values()]]),
  );
}

/**
 * The page of a recipe once shown, Prune A's `Split`: its toolbar; in its content, what the menu
 * says, its components and the field that adds one, then its channels, then its steps; in its inspector, its full
 * cost and the totals of the times of its steps, read again each time the core answers another
 * material cost or other totals of the steps.
 */
function ShownRecipe({
  shown,
  isCostStale,
  isRecipeStale,
  onRecipeChanged,
  onCategoriesChanged,
  onComponentChanged,
  onComponentAdded,
  onComponentRemoved,
  onComponentBack,
  banner,
}: {
  readonly shown: RecipeShown;
  readonly isCostStale: boolean;
  readonly isRecipeStale: boolean;
  readonly onRecipeChanged: (recipe: RecipeShown["recipe"]) => Promise<void>;
  readonly onCategoriesChanged: (categories: readonly Category[]) => void;
  readonly onComponentChanged: (component: Component) => Promise<void>;
  readonly onComponentAdded: (component: Component) => Promise<void>;
  readonly onComponentRemoved: (component: Component) => Promise<void>;
  /** Reads the recipe and its cost again once a component removed is back. */
  readonly onComponentBack: () => Promise<void>;
  /** The banner of a recipe just created from a photo, if it is one. */
  readonly banner: ReactNode;
}): ReactElement {
  const { recipe, categories } = shown;
  const [said, setSaid] = useState<string | undefined>(undefined);
  const steps = useRecipeSteps(recipe);
  const revision = JSON.stringify([shown.cost, steps.totals, steps.linked]);
  const fullCost = useFullCost(recipe.id, revision);
  const channels = useRecipeChannels(recipe.id, revision);
  useRecipeInTheSidebar(shown);
  const oldAfter = useOldPriceDays();
  // The prices the cost is costed at that grew old, said on their lines, in the subtitle of the
  // recipe and in the inspector.
  const oldPrices = shown.cost.datedPrices.filter(({ daysOld }) => isOld(daysOld, oldAfter));
  return (
    <Split>
      <RecipeHeader
        recipe={recipe}
        categories={[...categories.values()]}
        onChanged={onRecipeChanged}
        onCategoriesChanged={onCategoriesChanged}
        onSaid={setSaid}
        oldPrices={oldPrices.length}
        channelsSaid={channels.shown?.subtitleShown ?? undefined}
      />
      <Content>
        <div className="recipe-page">
          {banner}
          {said === undefined ? null : (
            // An alert, which assistive technology says as it arrives.
            <p className="recipe-page-refusal recipe-page-said" role="alert">
              {said}
            </p>
          )}
          <ComponentLines
            shown={shown}
            oldPrices={oldPrices}
            isRecipeStale={isRecipeStale}
            onChanged={onComponentChanged}
            onAdded={onComponentAdded}
            onRemoved={onComponentRemoved}
            onBack={onComponentBack}
          />
          <RecipeChannels recipeId={recipe.id} recipeName={recipe.name} channels={channels} />
          <RecipeSteps steps={steps} costs={fullCost.shown?.steps} />
        </div>
      </Content>
      <RecipeInspector
        fullCost={fullCost.shown}
        isCostStale={isCostStale || fullCost.isStale}
        oldPrices={oldPrices}
        oldAfter={oldAfter}
      />
    </Split>
  );
}

/** What the page says of a recipe it does not show: unknown, failed, or nothing while it loads. */
function NotShown({
  id,
  status,
  onRetry,
}: {
  readonly id: string;
  readonly status: Exclude<PageStatus, typeof PageStatus.Shown>;
  readonly onRetry: () => void;
}): ReactElement {
  const { t } = useTranslation();
  if (status === PageStatus.Unknown) {
    return (
      <Content>
        <ScreenToolbar title={t("recipes.page.unknown")} />
        <p>{t("recipes.page.unknownExplanation")}</p>
        <Link to={Path.Home}>{t("recipes.page.backToRecipes")}</Link>
      </Content>
    );
  }
  // While it loads, the head its toolbar last showed, so that nothing moves (Recette rc.5, 23).
  const head = status === PageStatus.Loading ? headOf(id) : undefined;
  return (
    <Content>
      {head === undefined ? (
        <ScreenToolbar title={t("recipes.title")} />
      ) : (
        <ScreenToolbar
          title={head.name}
          subtitle={head.subtitle}
          badge={head.badge}
          isReachedFromAList
        />
      )}
      {status === PageStatus.Failed ? (
        <ListingFailure message={t("recipes.page.loadFailed")} onRetry={onRetry} />
      ) : null}
    </Content>
  );
}

/** The technical sheet of the recipe of the identifier given: nothing while it loads, then it. */
function RecipeSheetOf({
  id,
  onRetry,
}: {
  readonly id: string;
  readonly onRetry: () => void;
}): ReactElement {
  const { page, readAgain }: SheetRead = useRecipeSheet(id);
  if (page.status === PageStatus.Shown) {
    return <RecipeSheet shown={page.shown} onChanged={readAgain} />;
  }
  return <NotShown id={id} status={page.status} onRetry={onRetry} />;
}

/** The tab Étiquette of the recipe of the identifier given: nothing while it loads, then it. */
function RecipeLabelOf({
  id,
  onRetry,
}: {
  readonly id: string;
  readonly onRetry: () => void;
}): ReactElement {
  const { page, readAgain }: LabelRead = useRecipeLabel(id);
  if (page.status === PageStatus.Shown) {
    return <RecipeLabel shown={page.shown} onChanged={readAgain} />;
  }
  return <NotShown id={id} status={page.status} onRetry={onRetry} />;
}

/** The page of the recipe of the identifier given: nothing while it loads, then the recipe. */
function RecipePageOf({
  id,
  onRetry,
  banner,
}: {
  readonly id: string;
  readonly onRetry: () => void;
  readonly banner: ReactNode;
}): ReactElement {
  const {
    page,
    isCostStale,
    isRecipeStale,
    keepTheRecipe,
    keepTheCategories,
    keepTheComponent,
    keepTheAddedComponent,
    forgetTheComponent,
    readTheRecipeAgain,
  } = useRecipePage(id);
  if (page.status === PageStatus.Shown) {
    return (
      <ShownRecipe
        shown={page.shown}
        isCostStale={isCostStale}
        isRecipeStale={isRecipeStale}
        onRecipeChanged={keepTheRecipe}
        onCategoriesChanged={keepTheCategories}
        onComponentChanged={keepTheComponent}
        onComponentAdded={keepTheAddedComponent}
        onComponentRemoved={forgetTheComponent}
        onComponentBack={readTheRecipeAgain}
        banner={banner}
      />
    );
  }
  return <NotShown id={id} status={page.status} onRetry={onRetry} />;
}

/**
 * The banner of a recipe just created from a photo (CPT-24.9): what the core said of the creation,
 * the articles created without a price named, and "Voir les articles", which opens Purchasing. It
 * stays until it is closed; closed, the page forgets it, and opened again does not show it.
 */
function CreatedFromAPhoto({ said }: { readonly said: string }): ReactElement | null {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { pathname } = useLocation();
  return (
    <div className="recipe-page-created">
      <UndoBanner
        message={said}
        action={t("recipes.page.createdFromAPhoto.articles")}
        closeLabel={t("recipes.page.createdFromAPhoto.close")}
        onClose={(closing) => {
          void navigate(closing === BannerClosing.Acted ? Path.Purchasing : pathname, {
            replace: closing !== BannerClosing.Acted,
            state: null,
          });
        }}
      />
    </div>
  );
}

/**
 * The page of a recipe in its three modes, each at its path: in editing (CPT-07.6, CPT-25.17), its
 * name and its yield changed in its toolbar, its components changed on their rows, its steps
 * under them, and its full cost in the inspector, read again after each change; as its technical sheet (CPT-07.7), read and printed, without
 * a cost; as its tab Étiquette (CPT-26.9), its allergens, its values and its product label. The
 * mode switch of each opens the others; in editing the menu of the recipe sits beside it
 * (CPT-07.12).
 */
export function RecipePageScreen(): ReactElement {
  const { id = "" } = useParams();
  const isSheet = useMatch(Path.RecipeSheet) !== null;
  const isLabel = useMatch(Path.RecipeLabel) !== null;
  // Each try mounts the page again, which asks the core again; another recipe or another mode is
  // another page.
  const [tries, setTries] = useState(0);
  const retry = () => setTries((count) => count + 1);
  const created = createdFromAPhotoIn(useLocation().state);
  if (isSheet) {
    return <RecipeSheetOf key={`sheet-${id}-${tries}`} id={id} onRetry={retry} />;
  }
  if (isLabel) {
    return <RecipeLabelOf key={`label-${id}-${tries}`} id={id} onRetry={retry} />;
  }
  return (
    <RecipePageOf
      key={`${id}-${tries}`}
      id={id}
      onRetry={retry}
      banner={created === undefined ? null : <CreatedFromAPhoto said={created} />}
    />
  );
}
