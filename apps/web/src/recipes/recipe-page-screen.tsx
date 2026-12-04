import { BannerClosing, UndoBanner } from "@comptoir/ui";
import type { ReactElement } from "react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Link, useLocation, useMatch, useNavigate, useParams } from "react-router";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { Path } from "../routes/paths.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { ComponentLines } from "./component-lines.tsx";
import { createdFromAPhotoIn } from "./created-from-a-photo.ts";
import type { Category } from "./listed-recipes.ts";
import { RecipeCostCard } from "./recipe-cost-card.tsx";
import { RecipeHeader } from "./recipe-header.tsx";
import { type Component, PageStatus, type RecipeShown, useRecipePage } from "./recipe-page.ts";
import { type SheetPage, useRecipeSheet } from "./recipe-sheet.ts";
import { RecipeSheet } from "./recipe-sheet.tsx";
import { RecipeSteps } from "./recipe-steps.tsx";
import "./recipe-page.css";

/**
 * The page of a recipe once shown: its head, its components and the field that adds one, its cost
 * beside them, and its steps under them.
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
}: {
  readonly shown: RecipeShown;
  readonly isCostStale: boolean;
  readonly isRecipeStale: boolean;
  readonly onRecipeChanged: (recipe: RecipeShown["recipe"]) => Promise<void>;
  readonly onCategoriesChanged: (categories: readonly Category[]) => void;
  readonly onComponentChanged: (component: Component) => Promise<void>;
  readonly onComponentAdded: (component: Component) => Promise<void>;
  readonly onComponentRemoved: (component: Component) => Promise<void>;
}): ReactElement {
  const { recipe, categories } = shown;
  return (
    <>
      <RecipeHeader
        recipe={recipe}
        categories={[...categories.values()]}
        onChanged={onRecipeChanged}
        onCategoriesChanged={onCategoriesChanged}
      />
      <div className="recipe-page-columns">
        <ComponentLines
          shown={shown}
          isRecipeStale={isRecipeStale}
          onChanged={onComponentChanged}
          onAdded={onComponentAdded}
          onRemoved={onComponentRemoved}
        />
        <RecipeCostCard shown={shown} isCostStale={isCostStale} />
      </div>
      <RecipeSteps recipe={recipe} />
    </>
  );
}

/** What the page says of a recipe it does not show: unknown, failed, or nothing while it loads. */
function NotShown({
  status,
  onRetry,
}: {
  readonly status: Exclude<PageStatus, typeof PageStatus.Shown>;
  readonly onRetry: () => void;
}): ReactElement {
  const { t } = useTranslation();
  if (status === PageStatus.Unknown) {
    return (
      <>
        <ScreenToolbar title={t("recipes.page.unknown")} />
        <p>{t("recipes.page.unknownExplanation")}</p>
        <Link to={Path.Home}>{t("recipes.page.backToRecipes")}</Link>
      </>
    );
  }
  return (
    <>
      <ScreenToolbar title={t("recipes.title")} />
      {status === PageStatus.Failed ? (
        <ListingFailure message={t("recipes.page.loadFailed")} onRetry={onRetry} />
      ) : null}
    </>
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
  const page: SheetPage = useRecipeSheet(id);
  if (page.status === PageStatus.Shown) {
    return <RecipeSheet shown={page.shown} />;
  }
  return <NotShown status={page.status} onRetry={onRetry} />;
}

/** The page of the recipe of the identifier given: nothing while it loads, then the recipe. */
function RecipePageOf({
  id,
  onRetry,
}: {
  readonly id: string;
  readonly onRetry: () => void;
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
      />
    );
  }
  return <NotShown status={page.status} onRetry={onRetry} />;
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
 * The page of a recipe in its two modes, each at its path: in editing (CPT-07.6), its name and its
 * yield changed in its head, its components changed on their lines, and its material cost beside
 * them, read again after each change; as its technical sheet (CPT-07.7), read and printed, without
 * a cost. The mode switch of each opens the other; in editing the menu of the recipe sits beside it
 * (CPT-07.12).
 */
export function RecipePageScreen(): ReactElement {
  const { id = "" } = useParams();
  const isSheet = useMatch(Path.RecipeSheet) !== null;
  // Each try mounts the page again, which asks the core again; another recipe or another mode is
  // another page.
  const [tries, setTries] = useState(0);
  const retry = () => setTries((count) => count + 1);
  const created = createdFromAPhotoIn(useLocation().state);
  return (
    <div className="recipe-page">
      {created === undefined || isSheet ? null : <CreatedFromAPhoto said={created} />}
      {isSheet ? (
        <RecipeSheetOf key={`sheet-${id}-${tries}`} id={id} onRetry={retry} />
      ) : (
        <RecipePageOf key={`${id}-${tries}`} id={id} onRetry={retry} />
      )}
    </div>
  );
}
