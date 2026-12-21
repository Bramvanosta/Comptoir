import { Callout, Line, Lines } from "@comptoir/ui";
import { type ReactElement, useId } from "react";
import { useTranslation } from "react-i18next";
import type { ShownPriceChange } from "../api/bindings.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import "./article-price-change.css";

/** What the core answered of the last change of a price: the change, or `null` without one. */
export type PriceChangeRead = { readonly change: ShownPriceChange | null };

/**
 * What the last change of the price of the preferred offer of an article did (CPT-15.2, mockup
 * `Article-hausse`), under "Prix de l'offre retenue": the core's title and count of recipes, a
 * line for each recipe whose cost changed, its name on a line of its own, and under it its detail,
 * its cost before struck through and its cost after (acceptance of 0.3.0-rc.2, CPT-13), and a
 * compact callout in the core's tone holding each of its sentences, one per margin. Nothing while it is read and for an article without a change; that it could not be read,
 * and a new try. Every word and figure is the core's.
 */
export function ArticlePriceChange({
  read,
  hasFailed,
  onRetry,
}: {
  /** What the core answered; nothing while it is read. */
  readonly read: PriceChangeRead | undefined;
  readonly hasFailed: boolean;
  readonly onRetry: () => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const headingId = useId();
  if (read === undefined) {
    return hasFailed ? (
      <div className="article-inspector-section">
        <ListingFailure
          message={t("purchasing.article.priceChange.loadFailed")}
          onRetry={onRetry}
        />
      </div>
    ) : null;
  }
  const { change } = read;
  if (change === null) {
    return null;
  }
  return (
    <section className="article-inspector-section" aria-labelledby={headingId}>
      <h2 id={headingId} className="article-inspector-heading">
        {change.title}
        <small> {change.recipesShown}</small>
      </h2>
      {change.recipes.length === 0 ? null : (
        <div className="article-price-change-lines">
          <Lines>
            {change.recipes.map((recipe) => (
              <Line
                key={recipe.recipeId}
                label={recipe.name}
                before={recipe.before}
                value={recipe.after}
              >
                <small className="article-price-change-detail">{recipe.detail}</small>
              </Line>
            ))}
          </Lines>
        </div>
      )}
      {change.said.length === 0 ? null : (
        <div className="article-price-change-callout">
          <Callout tone={change.tone} isCompact>
            {change.said.map((sentence) => (
              <p key={sentence}>{sentence}</p>
            ))}
          </Callout>
        </div>
      )}
    </section>
  );
}
