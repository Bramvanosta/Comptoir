import { type ReactElement, useId, useRef } from "react";
import { useTranslation } from "react-i18next";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { type Offer, PageStatus } from "./article-page.ts";
import { type OfferPrices, useOfferPrices } from "./offer-prices.ts";
import { PriceAdditionForm } from "./price-addition-form.tsx";
import { usePriceChanges } from "./price-changes.ts";
import { type PriceChanges, PriceCurve } from "./price-curve.tsx";
import { PriceStanding } from "./price-curve.ts";
import "./article-prices.css";

/**
 * The current price, large, with its pack and the day it holds since, and the price that waits
 * for its day under it; or that there is none yet. Which one is current is the API's to say.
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
  return (
    <>
      {current === undefined ? (
        <p className="article-prices-none">{t("purchasing.article.prices.noCurrent")}</p>
      ) : (
        <>
          <p className="article-prices-current">{current.amount}</p>
          <p className="article-prices-since">
            {t("purchasing.article.prices.since", {
              pack: offer.packStartingASentence,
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
  if (read.prices.length === 0) {
    return <p className="article-prices-none">{t("purchasing.article.prices.none")}</p>;
  }
  return (
    <>
      <CurrentPrice offer={offer} read={read} />
      <PriceCurve read={read} changes={changes} />
    </>
  );
}

export type ArticlePricesProps = {
  /** The preferred offer of the article. */
  readonly offer: Offer;
  /** The label of the chip of the unit, which the note under the panel names. */
  readonly dosedIn: string;
  /** Reads the offers again, once the current price changed. */
  readonly onPricesChanged: () => Promise<unknown>;
  /** Says what changed in the status region of the page, which announces it. */
  readonly onSaid: (said: string) => void;
};

/**
 * The prices of the preferred offer beside the offers (CPT-06.8): its current price with the day
 * it holds since, the curve of its prices, each point opening its price to correct or remove it,
 * and the form that saves a dated price; read from their route, one call, again after a change.
 */
export function ArticlePrices({
  offer,
  dosedIn,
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
    <div className="article-prices">
      <section className="article-prices-panel" aria-labelledby={headingId}>
        <h2 id={headingId} className="article-prices-heading" ref={heading} tabIndex={-1}>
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
      <p className="article-prices-foot">
        {t("purchasing.article.prices.foot", { chip: dosedIn })}
      </p>
    </div>
  );
}
