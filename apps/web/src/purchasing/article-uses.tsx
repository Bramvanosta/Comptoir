import {
  BadgeColour,
  ChefHatIcon,
  ChevronRightIcon,
  iconOfKey,
  List,
  ListRow,
  type RowBadge,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, Link } from "react-router";
import type { ArticleUse, ArticleUses, Category, RecipeOnItsPage } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { CATEGORY_COLOUR } from "../recipes/category-shown.ts";
import { Path } from "../routes/paths.ts";

/** What a recipe that uses the article says of itself: its icon, its category, and its quantity. */
type RecipeRead = {
  readonly recipe: RecipeOnItsPage;
  readonly category: Category | undefined;
};

/**
 * Each recipe that uses the article read as its page is, and the categories, so that its row shows
 * its badge, its category and the quantity of the article in it. A recipe that could not be read
 * keeps its name alone.
 */
function useRecipesRead(recipes: readonly ArticleUse[]): ReadonlyMap<string, RecipeRead> {
  const [read, setRead] = useState<ReadonlyMap<string, RecipeRead>>(new Map());
  const ids = recipes.map(({ id }) => id).join(" ");
  useEffect(() => {
    if (ids === "") {
      return;
    }
    let isCurrent = true;
    const asked = ids.split(" ");
    void Promise.all([
      answerOrError(desktopApi.listCategories()),
      ...asked.map((id) => answerOrError(desktopApi.readRecipe(id))),
    ]).then(([categories, ...pages]) => {
      if (!isCurrent) {
        return;
      }
      const byId = new Map((categories.data?.categories ?? []).map((one) => [one.id, one]));
      const shown = new Map<string, RecipeRead>();
      for (const page of pages) {
        const recipe = page.data;
        if (recipe !== undefined) {
          const category = recipe.categoryId === null ? undefined : byId.get(recipe.categoryId);
          shown.set(recipe.id, { recipe, category });
        }
      }
      setRead(shown);
    });
    return () => {
      isCurrent = false;
    };
  }, [ids]);
  return read;
}

/** The quantities of the article in the recipe, as its lines write them: `50 g`. */
function quantitiesIn(recipe: RecipeOnItsPage, articleId: string): string[] {
  return recipe.components.flatMap((component) =>
    component.kind === "ingredient" && component.ingredient.id === articleId
      ? [`${component.quantity.value} ${component.quantity.unitShown}`]
      : [],
  );
}

/**
 * A recipe that uses the article, as a row of the list of the offers above it: its own icon in the
 * hue of its category, grey in none, its name, its category and the quantity of the article under
 * it; the whole row opens the recipe.
 */
function RecipeUseRow({
  use,
  read,
  articleId,
}: {
  readonly use: ArticleUse;
  readonly read: RecipeRead | undefined;
  readonly articleId: string;
}): ReactElement {
  const { t } = useTranslation();
  const badge: RowBadge = {
    colour: read?.category === undefined ? BadgeColour.Grey : CATEGORY_COLOUR[read.category.colour],
    icon: iconOfKey(read?.recipe.icon ?? "", ChefHatIcon),
  };
  const subtitle =
    read === undefined
      ? undefined
      : [
          read.category?.name ?? t("purchasing.article.uses.noCategory"),
          ...quantitiesIn(read.recipe, articleId),
        ].join(", ");
  return (
    <ListRow
      badge={badge}
      title={
        <Link className="article-use-link" to={generatePath(Path.Recipe, { id: use.id })}>
          {use.name}
        </Link>
      }
      {...(subtitle === undefined ? {} : { subtitle })}
    >
      <ChevronRightIcon className="article-use-chevron" aria-hidden />
    </ListRow>
  );
}

/**
 * "Sert dans", the last part of the inspector of an article: how many recipes use it, as the core
 * writes it, and each recipe a row that opens its page; or that none uses it, or that they could
 * not be read.
 */
export function ArticleUsesShown({
  articleId,
  uses,
  hasFailed,
}: {
  readonly articleId: string;
  /** What uses the article, as the core answers it; nothing while it is read. */
  readonly uses: ArticleUses | undefined;
  readonly hasFailed: boolean;
}): ReactElement | null {
  const { t } = useTranslation();
  const headingId = useId();
  const recipes = uses?.uses.filter(({ kind }) => kind === "recipe") ?? [];
  const read = useRecipesRead(recipes);
  if (uses === undefined && !hasFailed) {
    return null;
  }
  return (
    <section className="article-inspector-section" aria-labelledby={headingId}>
      <h2 id={headingId} className="article-inspector-heading">
        {t("purchasing.article.uses.title")}
        {uses === undefined || recipes.length === 0 ? null : <small> {uses.recipesShown}</small>}
      </h2>
      {uses === undefined ? (
        <p className="article-inspector-none" role="alert">
          {t("purchasing.article.uses.loadFailed")}
        </p>
      ) : null}
      {uses !== undefined && recipes.length === 0 ? (
        <p className="article-inspector-none">{t("purchasing.article.uses.none")}</p>
      ) : null}
      {recipes.length === 0 ? null : (
        <div className="article-uses">
          <List label={t("purchasing.article.uses.title")}>
            {recipes.map((use) => (
              <RecipeUseRow key={use.id} use={use} read={read.get(use.id)} articleId={articleId} />
            ))}
          </List>
        </div>
      )}
    </section>
  );
}
