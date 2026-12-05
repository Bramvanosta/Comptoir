import { Callout, ClockIcon, Figure } from "@comptoir/ui";
import { type ReactElement, useId, useRef } from "react";
import { useTranslation } from "react-i18next";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { type Offer, PageStatus } from "./article-page.ts";
import { isOld, useOldPriceDays } from "./old-prices.ts";
import { type OfferPrices, type PurchasePrice, useOfferPrices } from "./offer-prices.ts";
import { PriceAdditionForm } from "./price-addition-form.tsx";
import { usePriceChanges } from "./price-changes.ts";
import { type PriceChanges, PriceCurve } from "./price-curve.tsx";
import { PriceStanding } from "./price-curve.ts";
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import "./article-prices.css";

/**
 * The unit price of the preferred offer, large, as Prune A's `Figure`, with its supplier, its pack
 * and the day it holds since under it, then, when it grew old, how many days ago it was taken
 * (mockup Prix-ancien-article), and the price that waits for its day; or that there is none
 * yet. An offer whose pack does not convert shows its current price without a unit. Which price is
 * current is the core's to say.
 */
function CurrentPrice({
  offer,
  ofAVariant,
  read,
  oldAfter,
}: {
  readonly offer: Offer;
  readonly ofAVariant: OfAVariant | undefined;
  readonly read: OfferPrices;
  readonly oldAfter: number;
}): ReactElement {
  const { t } = useTranslation();
  const current = currentOf(read);
  const daysOld = current === undefined ? 0 : read.drawnToday - current.drawnDay;
  // A price is dated tomorrow at the latest: one at most waits.
  const waiting = read.prices.find(({ standing }) => standing === PriceStanding.Waiting);
  const { unitPrice } = offer;
  return (
    <>
      {current === undefined ? (
        <p className="article-prices-none">{t("purchasing.article.prices.noCurrent")}</p>
      ) : (
        <>
          <p className="article-prices-current">
            {unitPrice.outcome === "priced" ? (
              <Figure
                value={unitPrice.amountShown}
                unit={t("purchasing.article.prices.per", { unit: unitPrice.referenceUnitShown })}
              />
            ) : (
              <Figure value={current.amount} />
            )}
          </p>
          <p className="article-prices-since">
            {ofAVariant === undefined
              ? t("purchasing.article.prices.since", {
                  supplier: offer.supplier.name,
                  pack: offer.pack,
                  day: current.day,
                })
              : t("purchasing.article.prices.anyVariant", {
                  since: t("purchasing.article.prices.sinceOfVariant", {
                    variant: ofAVariant.variant,
                    supplier: offer.supplier.name,
                    pack: offer.pack,
                    day: current.day,
                  }),
                  name: ofAVariant.name,
                })}
          </p>
          {isOld(daysOld, oldAfter) ? (
            <div className="article-prices-old">
              <Callout
                isCompact
                icon={ClockIcon}
                title={t("purchasing.article.prices.old.title", { days: oldAfter })}
              >
                <p>{t("purchasing.article.prices.old.text", { count: daysOld })}</p>
              </Callout>
            </div>
          ) : null}
        </>
      )}
      {waiting === undefined ? null : (
        <p className="article-prices-since">
          {t("purchasing.article.prices.waiting", {
            amount: waiting.amount,
            day: waiting.day,
          })}
        </p>
      )}
    </>
  );
}

/**
 * The preferred offer of an article with variants: the name of its variant, and the name of the
 * article, which a line asks for without a variant.
 */
type OfAVariant = { readonly variant: string; readonly name: string };

/** The current price among the prices of an offer, as the core says which it is. */
function currentOf(read: OfferPrices): PurchasePrice | undefined {
  return read.prices.find(({ standing }) => standing === PriceStanding.Current);
}

/** The prices once read: the current one and the curve, or that the offer has none. */
function PricesShown({
  offer,
  ofAVariant,
  read,
  changes,
  oldAfter,
}: {
  readonly offer: Offer;
  readonly ofAVariant: OfAVariant | undefined;
  readonly read: OfferPrices;
  readonly changes: PriceChanges;
  readonly oldAfter: number;
}): ReactElement {
  const { t } = useTranslation();
  const { isHidden } = usePendingRemovals();
  // A price removed is hidden from its banner on, until the core kept it.
  const shown = { ...read, prices: read.prices.filter(({ id }) => !isHidden(id)) };
  if (shown.prices.length === 0) {
    return <p className="article-prices-none">{t("purchasing.article.prices.none")}</p>;
  }
  return (
    <>
      <CurrentPrice offer={offer} ofAVariant={ofAVariant} read={shown} oldAfter={oldAfter} />
      <PriceCurve read={shown} changes={changes} />
    </>
  );
}

export type ArticlePricesProps = {
  /** The preferred offer of the article. */
  readonly offer: Offer;
  /** For an article with variants, the variant of the offer and the name of the article. */
  readonly ofAVariant?: OfAVariant;
  /** Reads the offers again, once the current price changed. */
  readonly onPricesChanged: () => Promise<unknown>;
  /** Says what changed in the status region of the page, which announces it. */
  readonly onSaid: (said: string) => void;
};

/**
 * The prices of the preferred offer in the inspector of its article (CPT-06.8, CPT-25.20): its
 * unit price with the day it holds since, the chart of its prices, each point opening its price to
 * correct or remove it, and the form that saves a dated price; read from their route, one call,
 * again after a change.
 */
export function ArticlePrices({
  offer,
  ofAVariant,
  onPricesChanged,
  onSaid,
}: ArticlePricesProps): ReactElement {
  const { t } = useTranslation();
  const headingId = useId();
  const heading = useRef<HTMLHeadingElement>(null);
  const prices = useOfferPrices(offer.id);
  const { changes, add, notice } = usePriceChanges({ prices, onPricesChanged, onSaid, heading });
  const { read, retry } = prices;
  const oldAfter = useOldPriceDays();
  const current = read.status === PageStatus.Shown ? currentOf(read) : undefined;
  // The price of the day, when the current one grew old: its amount again, from today.
  const unchanged =
    read.status === PageStatus.Shown &&
    current !== undefined &&
    isOld(read.drawnToday - current.drawnDay, oldAfter)
      ? current.value
      : undefined;
  return (
    <section className="article-inspector-section" aria-labelledby={headingId}>
      <h2 id={headingId} className="article-inspector-heading" ref={heading} tabIndex={-1}>
        {t("purchasing.article.prices.title")}
      </h2>
      {read.status === PageStatus.Failed ? (
        <ListingFailure message={t("purchasing.article.prices.loadFailed")} onRetry={retry} />
      ) : null}
      {read.status === PageStatus.Shown ? (
        <>
          <PricesShown
            offer={offer}
            ofAVariant={ofAVariant}
            read={read}
            changes={changes}
            oldAfter={oldAfter}
          />
          <PriceAdditionForm
            offerId={offer.id}
            today={read.todayShown}
            send={add}
            {...(unchanged === undefined ? {} : { unchanged })}
          />
        </>
      ) : null}
      {notice === undefined ? null : (
        <p className="article-page-refusal" role="alert">
          {notice}
        </p>
      )}
    </section>
  );
}
