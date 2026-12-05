import { Figure } from "@comptoir/ui";
import { type ReactElement, useId, useRef } from "react";
import { useTranslation } from "react-i18next";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { type Offer, PageStatus } from "./article-page.ts";
import { type OfferPrices, useOfferPrices } from "./offer-prices.ts";
import { PriceAdditionForm } from "./price-addition-form.tsx";
import { usePriceChanges } from "./price-changes.ts";
import { type PriceChanges, PriceCurve } from "./price-curve.tsx";
import { PriceStanding } from "./price-curve.ts";
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import "./article-prices.css";

/**
 * The unit price of the preferred offer, large, as Prune A's `Figure`, with its supplier, its pack
 * and the day it holds since under it, and the price that waits for its day; or that there is none
 * yet. An offer whose pack does not convert shows its current price without a unit. Which price is
 * current is the core's to say.
 */
function CurrentPrice({
  offer,
  read,
}: {
  readonly offer: Offer;
  readonly read: OfferPrices;
}): ReactElement {
  const { t } = useTranslation();
  const current = read.prices.find(({ standing }) => standing === PriceStanding.Current);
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
            {t("purchasing.article.prices.since", {
              supplier: offer.supplier.name,
              pack: offer.pack,
              day: current.day,
            })}
          </p>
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

/** The prices once read: the current one and the curve, or that the offer has none. */
function PricesShown({
  offer,
  read,
  changes,
}: {
  readonly offer: Offer;
  readonly read: OfferPrices;
  readonly changes: PriceChanges;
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
      <CurrentPrice offer={offer} read={shown} />
      <PriceCurve read={shown} changes={changes} />
    </>
  );
}

export type ArticlePricesProps = {
  /** The preferred offer of the article. */
  readonly offer: Offer;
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
  onPricesChanged,
  onSaid,
}: ArticlePricesProps): ReactElement {
  const { t } = useTranslation();
  const headingId = useId();
  const heading = useRef<HTMLHeadingElement>(null);
  const prices = useOfferPrices(offer.id);
  const { changes, add, notice } = usePriceChanges({ prices, onPricesChanged, onSaid, heading });
  const { read, retry } = prices;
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
          <PricesShown offer={offer} read={read} changes={changes} />
          <PriceAdditionForm offerId={offer.id} today={read.todayShown} send={add} />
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
