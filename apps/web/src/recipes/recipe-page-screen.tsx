import { BannerClosing, Content, Split, UndoBanner } from "@comptoir/ui";
import { type ReactElement, type ReactNode, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Link, useLocation, useMatch, useNavigate, useParams } from "react-router";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { Area } from "../routes/areas.ts";
import { Path } from "../routes/paths.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { useSubEntriesInTheSidebar } from "../shell/sidebar-sub-entries.tsx";
import { ComponentLines } from "./component-lines.tsx";
import { createdFromAPhotoIn } from "./created-from-a-photo.ts";
import type { Category } from "./listed-recipes.ts";
import { RecipeHeader } from "./recipe-header.tsx";
import { RecipeInspector } from "./recipe-inspector.tsx";
import { type Component, PageStatus, type RecipeShown, useRecipePage } from "./recipe-page.ts";
import { type SheetPage, useRecipeSheet } from "./recipe-sheet.ts";
import { RecipeSheet } from "./recipe-sheet.tsx";
import { useRecipeSteps } from "./recipe-steps.ts";
import { RecipeSteps } from "./recipe-steps.tsx";
import { subEntriesOf } from "./recipes-groups.ts";
import "./recipe-page.css";

// What the core writes of "À compléter" when no recipe is to complete (CPT-25.10): the sidebar
// then leaves it out.
const NONE_TO_COMPLETE = "0";

/**
 * Gives the sidebar the sub-entries of Recettes as the core counts them, read once the page shows
 * and again when what they count may have changed: the category of the recipe, its cost complete
 * or not, the categories. The category of the recipe is current; "À compléter" shows while a
 * recipe is to complete.
 */
function useRecipesInTheSidebar({ recipe, cost, categories }: RecipeShown): void {
  const { t } = useTranslation();
  const toCompleteLabel = t("recipes.list.toComplete");
  const sidebar = useAskedListing(() => desktopApi.readSidebar(), {
    atOnce: JSON.stringify([recipe.categoryId, cost.isIncomplete, [...categories.values()]]),
  });
  const recipes = sidebar.listed?.recipes;
  const current = recipe.categoryId ?? undefined;
  const given = useMemo(
    () =>
      recipes === undefined
        ? undefined
        : {
            area: Area.Recipes,
            subEntries: subEntriesOf(recipes, {
              toCompleteLabel,
              isToCompleteShown: recipes.toCompleteShown !== NONE_TO_COMPLETE,
            }),
            current,
          },
    [recipes, toCompleteLabel, current],
  );
  useSubEntriesInTheSidebar(given);
}

/**
 * The page of a recipe once shown, Prune A's `Split`: its toolbar; in its content, what the menu
 * says, its components and the field that adds one, then its steps; in its inspector, its material
 * cost and the totals of the times of its steps.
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
  /** The banner of a recipe just created from a photo, if it is one. */
  readonly banner: ReactNode;
}): ReactElement {
  const { recipe, categories } = shown;
  const [said, setSaid] = useState<string | undefined>(undefined);
  const steps = useRecipeSteps(recipe);
  useRecipesInTheSidebar(shown);
  return (
    <Split>
      <RecipeHeader
        recipe={recipe}
        categories={[...categories.values()]}
        onChanged={onRecipeChanged}
        onCategoriesChanged={onCategoriesChanged}
        onSaid={setSaid}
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
            isRecipeStale={isRecipeStale}
            onChanged={onComponentChanged}
            onAdded={onComponentAdded}
            onRemoved={onComponentRemoved}
          />
          <RecipeSteps steps={steps} />
        </div>
      </Content>
      <RecipeInspector shown={shown} isCostStale={isCostStale} stepTotals={steps.totals} />
    </Split>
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
      <Content>
        <ScreenToolbar title={t("recipes.page.unknown")} />
        <p>{t("recipes.page.unknownExplanation")}</p>
        <Link to={Path.Home}>{t("recipes.page.backToRecipes")}</Link>
      </Content>
    );
  }
  return (
    <Content>
      <ScreenToolbar title={t("recipes.title")} />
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
  const page: SheetPage = useRecipeSheet(id);
  if (page.status === PageStatus.Shown) {
    return (
      <Content>
        <RecipeSheet shown={page.shown} />
      </Content>
    );
  }
  return <NotShown status={page.status} onRetry={onRetry} />;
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
        banner={banner}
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
 * The page of a recipe in its two modes, each at its path: in editing (CPT-07.6, CPT-25.17), its
 * name and its yield changed in its toolbar, its components changed on their rows, its steps
 * under them, and its material cost in the inspector, read again after each change; as its technical sheet (CPT-07.7), read and printed, without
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
  if (isSheet) {
    return <RecipeSheetOf key={`sheet-${id}-${tries}`} id={id} onRetry={retry} />;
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
