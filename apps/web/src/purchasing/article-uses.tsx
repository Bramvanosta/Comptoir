import { ChevronRightIcon, Line, Lines } from "@comptoir/ui";
import { type ReactElement, useId } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, Link } from "react-router";
import type { ArticleUses } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";

/**
 * "Sert dans", the last part of the inspector of an article: how many recipes use it, as the core
 * writes it, and each recipe a line that opens its page; or that none uses it, or that they could
 * not be read.
 */
export function ArticleUsesShown({
  uses,
  hasFailed,
}: {
  /** What uses the article, as the core answers it; nothing while it is read. */
  readonly uses: ArticleUses | undefined;
  readonly hasFailed: boolean;
}): ReactElement | null {
  const { t } = useTranslation();
  const headingId = useId();
  if (uses === undefined && !hasFailed) {
    return null;
  }
  const recipes = uses?.uses.filter(({ kind }) => kind === "recipe") ?? [];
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
        <Lines>
          {recipes.map((recipe) => (
            <Line
              key={recipe.id}
              label={<Link to={generatePath(Path.Recipe, { id: recipe.id })}>{recipe.name}</Link>}
              value={<ChevronRightIcon />}
            />
          ))}
        </Lines>
      )}
    </section>
  );
}
