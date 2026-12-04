import {
  ColumnAlign,
  hueOfIcon,
  iconOfKey,
  NameCell,
  PriceCell,
  Rate,
  RateTone,
  RowText,
  Table,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import type { ReactElement, ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { ShownArticle } from "../api/bindings.ts";
import { TYPE_SHOWN } from "./article-types.ts";
import { REASONS } from "./unit-price-reasons.ts";

/** The badge of an article: its own icon in the hue the catalogue gives it, or its type's. */
export function badgeOfArticle(article: { readonly type: ShownArticle["type"]; icon: string }) {
  const { colour, icon } = TYPE_SHOWN[article.type];
  return { colour: hueOfIcon(article.icon, colour), icon: iconOfKey(article.icon, icon) };
}

/**
 * The preferred offer of an article: its supplier, then its pack under it, its size written by the
 * core, `plaque de 1 kg`; or, without an offer, why it has no price.
 */
function offerCell(t: TFunction, { preferredOffer, unitPrice }: ShownArticle): ReactNode {
  if (preferredOffer === null) {
    return unitPrice.outcome === "priced" ? null : (
      <Rate tone={RateTone.Warn}>{t(REASONS[unitPrice.reason])}</Rate>
    );
  }
  const { supplierName, packName, packSize } = preferredOffer;
  const pack =
    packName === null
      ? packSize
      : t("purchasing.articles.namedPack", { name: packName, size: packSize });
  return <RowText title={supplierName} subtitle={pack} />;
}

/**
 * The unit price of an article: its amount, its unit and the day it holds since; or, for an
 * article with an offer and no price, why.
 */
function priceCell(t: TFunction, { preferredOffer, unitPrice }: ShownArticle): ReactNode {
  if (unitPrice.outcome === "priced") {
    return (
      <PriceCell
        price={unitPrice.amountShown}
        unit={unitPrice.referenceUnitShown}
        since={t("purchasing.articles.since", { day: unitPrice.sinceBeside })}
      />
    );
  }
  return preferredOffer === null ? null : (
    <Rate tone={RateTone.Warn}>{t(REASONS[unitPrice.reason])}</Rate>
  );
}

/**
 * The articles in Prune A's `Table`, those without a price first as the core orders them: each with
 * its icon, its name, its type and how many offers it has when it has more than one, its preferred
 * offer and its unit price with the day it holds since. The row of the article in the inspector is
 * selected; a row chosen, by the pointer or the arrows, opens its article there.
 */
export function ArticlesTable({
  articles,
  selected,
  onSelect,
}: {
  readonly articles: readonly ShownArticle[];
  readonly selected: string | undefined;
  readonly onSelect: (id: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const rows = articles.map((article) => {
    const type = t(TYPE_SHOWN[article.type].label);
    const kind =
      article.offerCount > 1
        ? t("purchasing.articles.typeAndOffers", { type, offers: article.offersShown })
        : type;
    return {
      id: article.id,
      cells: [
        <NameCell
          key="name"
          badge={badgeOfArticle(article)}
          title={article.name}
          subtitle={kind}
        />,
        offerCell(t, article),
        priceCell(t, article),
      ],
    };
  });
  return (
    <Table
      label={t("purchasing.tabs.articles")}
      columns={[
        { label: t("purchasing.articles.column.article") },
        { label: t("purchasing.articles.column.preferredOffer") },
        { label: t("purchasing.articles.column.price"), align: ColumnAlign.End },
      ]}
      rows={rows}
      {...(selected === undefined ? {} : { selected })}
      onSelect={onSelect}
    />
  );
}
