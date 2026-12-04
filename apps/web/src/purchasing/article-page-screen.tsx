import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import { Link, useParams } from "react-router";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { Path } from "../routes/paths.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { ArticleDeletion } from "./article-deletion.tsx";
import { ArticleHeader } from "./article-header.tsx";
import { ArticleOffers } from "./article-offers.tsx";
import {
  type ArticlePageState,
  type Offer,
  PageStatus,
  ReadAgain,
  useArticlePage,
} from "./article-page.ts";
import { ArticlePrices } from "./article-prices.tsx";
import "./article-page.css";

/** The page of an article the API answered: its head, then its offers. */
function ArticleShownPage({ state }: { readonly state: ArticlePageState }): ReactElement | null {
  const { t } = useTranslation();
  const [notice, setNotice] = useState<string | undefined>(undefined);
  // What changed, said by the status region of the page (WCAG 4.1.3).
  const [said, setSaid] = useState("");
  const { page, showArticle, readOffersAgain } = state;
  if (page.status !== PageStatus.Shown) {
    return null;
  }
  const preferred = page.offers.find(({ isPreferred }) => isPreferred);

  /** Reads the offers again; answers them when this read is the one the page shows. */
  async function readAgain(): Promise<readonly Offer[] | undefined> {
    const read = await readOffersAgain();
    if (read.outcome !== ReadAgain.Superseded) {
      setNotice(
        read.outcome === ReadAgain.Read ? undefined : t("purchasing.article.readAgainFailed"),
      );
    }
    return read.outcome === ReadAgain.Read ? read.offers : undefined;
  }

  return (
    <>
      <ArticleHeader
        article={page.article}
        onChanged={showArticle}
        onConversionsChanged={(article) => {
          showArticle(article);
          setSaid(t("purchasing.article.conversionsSaved"));
          void readAgain();
        }}
        actions={<ArticleDeletion article={page.article} onRefused={setNotice} />}
      />
      {notice === undefined ? null : (
        <p className="article-page-refusal" role="alert">
          {notice}
        </p>
      )}
      <div className="article-page-columns">
        <ArticleOffers
          article={page.article}
          offers={page.offers}
          onChanged={readAgain}
          onSaid={setSaid}
        />
        {preferred === undefined ? null : (
          <ArticlePrices
            key={preferred.id}
            offer={preferred}
            dosedIn={t(`purchasing.article.dosedIn.${page.article.unit}`)}
            onPricesChanged={readAgain}
            onSaid={setSaid}
          />
        )}
      </div>
      <p className="visually-hidden" role="status">
        {said}
      </p>
    </>
  );
}

/** The page once asked: nothing while it loads, the article, or why not and a new try. */
function ArticlePage({
  id,
  onRetry,
}: {
  readonly id: string;
  readonly onRetry: () => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const state = useArticlePage(id);
  const { page } = state;
  if (page.status === PageStatus.Shown) {
    return <ArticleShownPage state={state} />;
  }
  if (page.status === PageStatus.Unknown) {
    return (
      <>
        <ScreenToolbar title={t("purchasing.article.unknown")} />
        <p>
          <Link to={Path.Purchasing}>{t("purchasing.article.backToArticles")}</Link>
        </p>
      </>
    );
  }
  return page.status === PageStatus.Failed ? (
    <>
      <ScreenToolbar title={t("purchasing.title")} />
      <ListingFailure message={t("purchasing.article.loadFailed")} onRetry={onRetry} />
    </>
  ) : null;
}

/**
 * The page of an article (CPT-06.7), which its line in the list opens: its facts in the head,
 * its name changed where it is shown, its type and its conversions from their chips, its deletion;
 * then its offers as lines, the preferred one framed, which are added, chosen and deleted there.
 * The prices of the preferred offer come beside them (CPT-06.8).
 */
export function ArticlePageScreen(): ReactElement {
  const { id = "" } = useParams();
  // Each try mounts the page again, which asks the API again.
  const [tries, setTries] = useState(0);
  return (
    <div className="article-page">
      <ArticlePage key={`${id} ${tries}`} id={id} onRetry={() => setTries((count) => count + 1)} />
    </div>
  );
}
