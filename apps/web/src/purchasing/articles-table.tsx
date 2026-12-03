import { Badge, Panel, Tag, TagTone } from "@comptoir/ui";
import type { TFunction } from "i18next";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, Link } from "react-router";
import type { ShownArticle } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { TYPE_SHOWN } from "./article-types.ts";
import { REASONS } from "./unit-price-reasons.ts";

/**
 * The preferred offer of an article: its supplier, then its pack, its size written by the core,
 * `Laiterie exemple, plaque de 1 kg`.
 */
function shownOffer(t: TFunction, offer: NonNullable<ShownArticle["preferredOffer"]>): string {
  const { supplierName, packName, packSize } = offer;
  const pack =
    packName === null
      ? packSize
      : t("purchasing.articles.namedPack", { name: packName, size: packSize });
  return t("purchasing.articles.offer", { supplier: supplierName, pack });
}

function ArticleCell({ article }: { readonly article: ShownArticle }): ReactElement {
  const { t } = useTranslation();
  const type = TYPE_SHOWN[article.type];
  const kind =
    article.offerCount > 1
      ? t("purchasing.articles.typeAndOffers", { type: t(type.label), offers: article.offersShown })
      : t(type.label);
  return (
    <th scope="row" className="articles-article">
      <span className="articles-with-badge">
        <Badge colour={type.colour} icon={type.icon} />
        <span>
          <Link to={generatePath(Path.Article, { id: article.id })}>{article.name}</Link>
          <span className="articles-kind">{kind}</span>
        </span>
      </span>
    </th>
  );
}

function ArticleRow({ article }: { readonly article: ShownArticle }): ReactElement {
  const { t } = useTranslation();
  const { preferredOffer, unitPrice } = article;
  const reason =
    unitPrice.outcome === "priced" ? null : (
      <Tag tone={TagTone.Warn}>{t(REASONS[unitPrice.reason])}</Tag>
    );
  return (
    <tr>
      <ArticleCell article={article} />
      <td>{preferredOffer === null ? reason : shownOffer(t, preferredOffer)}</td>
      <td className="articles-number">
        {unitPrice.outcome === "priced" ? unitPrice.shown : preferredOffer !== null && reason}
      </td>
      <td>{unitPrice.outcome === "priced" ? unitPrice.since : null}</td>
    </tr>
  );
}

/**
 * The articles in a table, each with the badge of its type, its preferred offer, its unit price
 * and the day that price applies from; an article without a price says why in a tag, under the
 * offer when it has none, under the price otherwise. The name of an article opens its page.
 */
export function ArticlesTable({
  articles,
}: {
  readonly articles: readonly ShownArticle[];
}): ReactElement {
  const { t } = useTranslation();
  return (
    <Panel isFlush>
      <div className="articles-scroll">
        <table className="articles-table">
          <thead>
            <tr>
              <th scope="col">{t("purchasing.articles.column.article")}</th>
              <th scope="col">{t("purchasing.articles.column.preferredOffer")}</th>
              <th scope="col" className="articles-number">
                {t("purchasing.articles.column.price")}
              </th>
              <th scope="col">{t("purchasing.articles.column.since")}</th>
            </tr>
          </thead>
          <tbody>
            {articles.map((article) => (
              <ArticleRow key={article.id} article={article} />
            ))}
          </tbody>
        </table>
      </div>
    </Panel>
  );
}
