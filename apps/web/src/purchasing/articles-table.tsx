import {
  ColumnAlign,
  ColumnWidth,
  NameCell,
  PriceCell,
  Rate,
  RateTone,
  RowText,
  Table,
  TextCell,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import type { ReactElement, ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { NoUnitPriceKind, ShownArticle } from "../api/bindings.ts";
import { badgeOfArticle, TYPE_SHOWN } from "./article-types.ts";
import { isOld } from "./old-prices.ts";
import { REASONS, REASONS_IN_THE_TABLE } from "./unit-price-reasons.ts";

/**
 * Why an article has no unit price, in a tag: shortened where the whole would take the room of the
 * names ("Poids manquant"), its whole text under the pointer, where the bound of its column may
 * also cut it, and to assistive technology.
 */
function reasonTag(t: TFunction, reason: NoUnitPriceKind): ReactNode {
  return (
    <Rate tone={RateTone.Warn} whole={t(REASONS[reason])}>
      {t(REASONS_IN_THE_TABLE[reason])}
    </Rate>
  );
}

/**
 * The preferred offer of an article: its supplier, then its pack under it, its size written by the
 * core, `plaque de 1 kg`, after the name of its variant for an article with variants, `64 %,
 * sachet de 1 kg`; or, without an offer, why it has no price.
 */
function offerCell(t: TFunction, { preferredOffer, unitPrice }: ShownArticle): ReactNode {
  if (preferredOffer === null) {
    return unitPrice.outcome === "priced" ? null : reasonTag(t, unitPrice.reason);
  }
  const { supplierName, packName, packSize, variantName } = preferredOffer;
  const pack =
    packName === null
      ? packSize
      : t("purchasing.articles.namedPack", { name: packName, size: packSize });
  return (
    <RowText
      title={supplierName}
      subtitle={
        variantName === null
          ? pack
          : t("purchasing.articles.ofItsVariant", { variant: variantName, pack })
      }
    />
  );
}

/**
 * The unit price of an article: its amount, its unit and since when it holds, as the core says it
 * with the invoice it came from (`depuis le 28 nov., facture EX-2041`), or the day it grew old
 * from; or, for an article with an offer and no price, why.
 */
function priceCell(
  t: TFunction,
  { preferredOffer, unitPrice }: ShownArticle,
  oldAfter: number,
): ReactNode {
  if (unitPrice.outcome === "priced") {
    return (
      <PriceCell
        price={unitPrice.amountShown}
        unit={unitPrice.referenceUnitShown}
        since={
          isOld(unitPrice.daysOld, oldAfter)
            ? t("purchasing.articles.sinceOld", { day: unitPrice.sinceBeside })
            : unitPrice.sinceShown
        }
      />
    );
  }
  return preferredOffer === null ? null : reasonTag(t, unitPrice.reason);
}

/**
 * The allergens of an article as the core writes them in its row: `Soja, lait, traces de fruits à
 * coque`, `Gluten (blé)`, `aucun` muted, or `Pas saisis` in a tag of the warn tone; nothing for a
 * packaging.
 */
function allergensCell({ allergensShown }: ShownArticle): ReactNode {
  if (allergensShown === null) {
    return null;
  }
  const { shown, tone } = allergensShown;
  return tone === "warn" ? (
    <Rate tone={RateTone.Warn}>{shown}</Rate>
  ) : (
    <TextCell text={shown} isMuted={tone === "muted"} />
  );
}

/**
 * What an article is, under its name: its type, then how many variants it has, or how many offers
 * when it has more than one, `Ingrédient, 2 offres`; then "nouveau" for an article an invoice just
 * recorded created, `Ingrédient, nouveau`.
 */
export function kindOfArticle(t: TFunction, article: ShownArticle, isNew = false): string {
  const type = t(TYPE_SHOWN[article.type].label);
  // An article with variants says how many it has, rather than its offers.
  const counted =
    article.variantsShown ?? (article.offerCount > 1 ? article.offersShown : undefined);
  const kind =
    counted === undefined
      ? type
      : t("purchasing.articles.typeAndOffers", { type, offers: counted });
  return isNew ? t("purchasing.articles.kindAndNew", { kind }) : kind;
}

/**
 * The articles in Prune A's `Table`, those without a price first as the core orders them: each with
 * its icon, its name, its type and how many variants it has, or how many offers when it has more
 * than one, "nouveau" when an invoice just recorded created it, its preferred offer and its unit
 * price with since when it holds, and its invoice, then its allergens and its energy per 100 g
 * (CPT-26.3), a row to complete flagged. The row of the article in the inspector is selected; a
 * row chosen, by the pointer or the arrows, opens its article there.
 */
export function ArticlesTable({
  articles,
  selected,
  created,
  oldAfter,
  onSelect,
}: {
  readonly articles: readonly ShownArticle[];
  readonly selected: string | undefined;
  /** The articles an invoice just recorded created, said "nouveau". */
  readonly created: ReadonlySet<string>;
  /** The number of days after which a price is old, said "ancien" under it. */
  readonly oldAfter: number;
  readonly onSelect: (id: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const rows = articles.map((article) => {
    const kind = kindOfArticle(t, article, created.has(article.id));
    return {
      id: article.id,
      isFlagged: article.toComplete,
      cells: [
        <NameCell
          key="name"
          badge={badgeOfArticle(article)}
          title={article.name}
          subtitle={kind}
        />,
        offerCell(t, article),
        priceCell(t, article, oldAfter),
        allergensCell(article),
        article.energyShown === null ? null : <TextCell key="energy" text={article.energyShown} />,
      ],
    };
  });
  return (
    <Table
      label={t("purchasing.tabs.articles")}
      columns={[
        { label: t("purchasing.articles.column.article"), width: ColumnWidth.Name },
        { label: t("purchasing.articles.column.preferredOffer") },
        {
          label: t("purchasing.articles.column.price"),
          align: ColumnAlign.End,
          width: ColumnWidth.Bounded,
        },
        { label: t("purchasing.articles.column.allergens") },
        { label: t("purchasing.articles.column.per100Grams"), align: ColumnAlign.End },
      ]}
      rows={rows}
      {...(selected === undefined ? {} : { selected })}
      onSelect={onSelect}
    />
  );
}
