import { Inspector } from "@comptoir/ui";
import { type ReactElement, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { Path } from "../routes/paths.ts";
import { ArticleFactsShown } from "./article-facts.tsx";
import { ArticleHeader } from "./article-header.tsx";
import { ArticleMenu } from "./article-menu.tsx";
import { ArticleOffers } from "./article-offers.tsx";
import {
  type ArticlePageState,
  type Offer,
  PageStatus,
  ReadAgain,
  useArticlePage,
} from "./article-page.ts";
import { ArticlePriceChange, type PriceChangeRead } from "./article-price-change.tsx";
import { ArticlePrices } from "./article-prices.tsx";
import { ArticleUsesShown } from "./article-uses.tsx";
import type { PriceAddition } from "./offer-price-change.tsx";

/**
 * The article the core answered, in the inspector: its head with its menu, its allergens and its
 * values per 100 g and where they come from, but for a packaging, the prices of its preferred
 * offer and what their last change did, its offers, and the recipes it serves in.
 */
function ShownArticle({
  id,
  state,
  onListChanged,
}: {
  readonly id: string;
  readonly state: ArticlePageState;
  /** Reads the list again, once what its row shows may have changed. */
  readonly onListChanged: () => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const [notice, setNotice] = useState<string | undefined>(undefined);
  // What changed, said by the status region of the inspector (WCAG 4.1.3).
  const [said, setSaid] = useState("");
  const uses = useAskedListing(() => desktopApi.readArticleUses(id));
  // How a price is added to the preferred offer from its card, through the panel of its prices.
  const preferredPrices = useRef<PriceAddition | undefined>(undefined);
  const { page, showArticle, readOffersAgain } = state;
  const preferred =
    page.status === PageStatus.Shown
      ? page.offers.find(({ isPreferred }) => isPreferred)
      : undefined;
  // What the last change of its price did, read for an article with a preferred offer alone, and
  // again once another offer is retained.
  const priceChange = useAskedListing(
    () =>
      desktopApi.readLastPriceChangeOfArticle(id).then((change): PriceChangeRead => ({ change })),
    { atOnce: preferred?.id ?? "", skip: preferred === undefined },
  );
  if (page.status !== PageStatus.Shown) {
    return null;
  }
  const variantOfThePreferred = page.variants.find(({ id }) => id === preferred?.variantId);
  // The tag of the recipes, only once a recipe uses the article.
  const usesARecipe = uses.listed?.uses.some(({ kind }) => kind === "recipe") === true;

  /** Reads the offers again; answers them when this read is the one the inspector shows. */
  async function readAgain(): Promise<readonly Offer[] | undefined> {
    const read = await readOffersAgain();
    onListChanged();
    // Another offer retained reads the change again by its key; the same one, whose prices may
    // have changed, is read again here: the core is asked once either way.
    if (
      read.outcome === ReadAgain.Read &&
      read.offers.find(({ isPreferred }) => isPreferred)?.id === preferred?.id
    ) {
      priceChange.readAgain();
    }
    if (read.outcome !== ReadAgain.Superseded) {
      setNotice(
        read.outcome === ReadAgain.Read ? undefined : t("purchasing.article.readAgainFailed"),
      );
    }
    return read.outcome === ReadAgain.Read ? read.offers : undefined;
  }

  return (
    <div className="article-inspector">
      <ArticleHeader
        article={page.article}
        recipesShown={usesARecipe ? uses.listed?.recipesShown : undefined}
        {...(page.variants.length === 0
          ? {}
          : {
              variantsShown: t("purchasing.article.variantsTag", { count: page.variants.length }),
            })}
        menu={<ArticleMenu article={page.article} onSaid={setNotice} />}
        onChanged={(article) => {
          showArticle(article);
          onListChanged();
        }}
        onConversionsChanged={(article) => {
          showArticle(article);
          setSaid(t("purchasing.article.conversionsSaved"));
          void readAgain();
        }}
      />
      {notice === undefined ? null : (
        <p className="article-page-refusal" role="alert">
          {notice}
        </p>
      )}
      {page.article.facts === null ? null : (
        <ArticleFactsShown
          article={page.article}
          facts={page.article.facts}
          onSaved={(article) => {
            showArticle(article);
            onListChanged();
          }}
        />
      )}
      {preferred === undefined ? null : (
        <ArticlePrices
          key={preferred.id}
          offer={preferred}
          {...(variantOfThePreferred === undefined
            ? {}
            : { ofAVariant: { variant: variantOfThePreferred.name, name: page.article.name } })}
          onPricesChanged={readAgain}
          onSaid={setSaid}
          addition={preferredPrices}
        />
      )}
      <ArticlePriceChange
        read={priceChange.listed}
        hasFailed={priceChange.hasFailed}
        onRetry={priceChange.readAgain}
      />
      <ArticleOffers
        article={page.article}
        offers={page.offers}
        variants={page.variants}
        canBeCompared={page.canBeCompared}
        todayShown={page.todayShown}
        onArticleChanged={(article) => {
          showArticle(article);
          onListChanged();
        }}
        onChanged={readAgain}
        onSaid={setSaid}
        preferredPrices={preferredPrices}
      />
      <ArticleUsesShown articleId={page.article.id} uses={uses.listed} hasFailed={uses.hasFailed} />
      <p className="visually-hidden" role="status">
        {said}
      </p>
    </div>
  );
}

/** The article once asked: nothing while it loads, the article, or why not and a new try. */
function InspectedArticle({
  id,
  onRetry,
  onListChanged,
}: {
  readonly id: string;
  readonly onRetry: () => void;
  readonly onListChanged: () => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const state = useArticlePage(id);
  const { page } = state;
  if (page.status === PageStatus.Shown) {
    return <ShownArticle id={id} state={state} onListChanged={onListChanged} />;
  }
  if (page.status === PageStatus.Unknown) {
    return (
      <div className="article-inspector">
        <h2 className="article-inspector-heading">{t("purchasing.article.unknown")}</h2>
        <p>
          <Link to={Path.Purchasing}>{t("purchasing.article.backToArticles")}</Link>
        </p>
      </div>
    );
  }
  return page.status === PageStatus.Failed ? (
    <ListingFailure message={t("purchasing.article.loadFailed")} onRetry={onRetry} />
  ) : null;
}

/**
 * The inspector of Articles (CPT-06.7, CPT-25.20), in place of the page an article had: the
 * article of the row selected, its name changed where it is shown, its type and its conversions
 * from their tags, its allergens and its values per 100 g (CPT-26.3), the prices of its preferred offer with their chart, what the last change of that price did (CPT-15.2), its offers, which are added, chosen,
 * priced from their card and deleted there, the recipes it serves in, and its deletion from its menu "…". A change that the
 * row of the article shows reads the list again.
 */
export function ArticleInspector({
  id,
  onListChanged,
}: {
  readonly id: string;
  readonly onListChanged: () => void;
}): ReactElement {
  const { t } = useTranslation();
  // Each try mounts the article again, which asks the core again.
  const [tries, setTries] = useState(0);
  return (
    <Inspector label={t("purchasing.articles.inspector")}>
      <InspectedArticle
        key={`${id} ${tries}`}
        id={id}
        onRetry={() => setTries((count) => count + 1)}
        onListChanged={onListChanged}
      />
    </Inspector>
  );
}
