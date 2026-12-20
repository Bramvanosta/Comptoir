import { Callout, ClockIcon, Figure, Popover, Segmented, SegmentedSize } from "@comptoir/ui";
import type { TFunction } from "i18next";
import {
  type ReactElement,
  type ReactNode,
  type RefObject,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import { type Offer, PageStatus } from "./article-page.ts";
import { isOld, useOldPriceDays } from "./old-prices.ts";
import { type OfferPrices, type PurchasePrice, useOfferPrices } from "./offer-prices.ts";
import { type PriceAddition, unchangedOf } from "./offer-price-change.tsx";
import { PriceSource } from "./price-source.tsx";
import { usePriceChanges } from "./price-changes.ts";
import {
  FIRST_PERIOD,
  hasPeriods,
  PRICES_DRAWN,
  PRICES_LISTED,
  Period,
  PriceStanding,
} from "./price-curve.ts";
import {
  type OpenedPrice,
  type PriceChanges,
  PriceCurve,
  PriceOfThePoint,
  pointName,
} from "./price-curve.tsx";
import "./article-prices.css";

/**
 * The preferred offer of an article with variants: the name of its variant, and the name of the
 * article, which a line asks for without a variant.
 */
type OfAVariant = { readonly variant: string; readonly name: string };

/** The current price among the prices of an offer, as the core says which it is. */
function currentOf(read: OfferPrices): PurchasePrice | undefined {
  return read.prices.find(({ standing }) => standing === PriceStanding.Current);
}

/** What opens the correction of a price from the section, outside the chart. */
type Opener = (price: PurchasePrice, from: HTMLElement) => void;

/** The amount of a price in the unit of the figure, with that unit: `4,36 € / l`, or `2,18 €`. */
function inTheUnit(t: TFunction, read: OfferPrices, price: PurchasePrice): string {
  return read.per === null
    ? price.shown
    : t("purchasing.article.prices.inTheUnit", { amount: price.shown, unit: read.per });
}

/**
 * The unit price of the preferred offer, large, as Prune A's `Figure`, a button that opens its
 * price to correct or remove it; under it its supplier, its pack and the price of the pack; then,
 * when it grew old, how many days ago it was taken (mockup Prix-ancien-article). An offer whose
 * pack does not convert shows its current price without a unit. Which price is current is the
 * core's to say.
 */
function CurrentPrice({
  offer,
  ofAVariant,
  current,
  onOpen,
}: {
  readonly offer: Offer;
  readonly ofAVariant: OfAVariant | undefined;
  readonly current: PurchasePrice;
  readonly onOpen: Opener;
}): ReactElement {
  const { t } = useTranslation();
  const { unitPrice } = offer;
  const source = {
    supplier: offer.supplier.name,
    pack: offer.pack,
    amount: current.amount,
  };
  return (
    <>
      <p className="article-prices-current">
        <button
          type="button"
          className="article-prices-figure"
          aria-haspopup="dialog"
          onClick={(event) => onOpen(current, event.currentTarget)}
        >
          {unitPrice.outcome === "priced" ? (
            <Figure
              value={unitPrice.amountShown}
              unit={t("purchasing.article.prices.per", { unit: unitPrice.referenceUnitShown })}
            />
          ) : (
            <Figure value={current.amount} />
          )}
        </button>
      </p>
      <p className="article-prices-since">
        {ofAVariant === undefined
          ? t("purchasing.article.prices.source", source)
          : t("purchasing.article.prices.anyVariant", {
              since: t("purchasing.article.prices.sourceOfVariant", {
                ...source,
                variant: ofAVariant.variant,
              }),
              name: ofAVariant.name,
            })}
      </p>
    </>
  );
}

/**
 * How the current price moved: unchanged since its day when it is the first, otherwise its change
 * from the price before it, a rise in the tone that warns and a fall in the good one, with that
 * price, which opens it (recette rc.5, entry 32); a text where nothing opens a price, as in the
 * comparison of the offers of an article (CPT-15.1).
 */
function Movement({
  read,
  current,
  onOpen,
}: {
  readonly read: OfferPrices;
  readonly current: PurchasePrice;
  readonly onOpen?: Opener;
}): ReactElement {
  const { t } = useTranslation();
  const place = read.prices.indexOf(current);
  const before = read.prices[place - 1];
  const { change } = current;
  if (change === null || before === undefined) {
    return (
      <p className="article-prices-since">
        {t("purchasing.article.prices.unchangedSince", { day: current.day })}
      </p>
    );
  }
  return (
    <p className="article-prices-change">
      <span className="article-prices-pill" data-way={change.way}>
        {change.percent === null
          ? t("purchasing.article.prices.change.amount", {
              arrow: t(`purchasing.article.prices.arrow.${change.way}`),
              amount: change.amount,
            })
          : t("purchasing.article.prices.change.both", {
              arrow: t(`purchasing.article.prices.arrow.${change.way}`),
              amount: change.amount,
              percent: change.percent,
            })}
      </span>
      <span>
        {t("purchasing.article.prices.changedOn", { day: current.dayBeside })}
        {onOpen === undefined ? (
          t("purchasing.article.prices.before", { amount: inTheUnit(t, read, before) })
        ) : (
          <button
            type="button"
            className="article-prices-before"
            aria-haspopup="dialog"
            onClick={(event) => onOpen(before, event.currentTarget)}
          >
            {t("purchasing.article.prices.before", { amount: inTheUnit(t, read, before) })}
          </button>
        )}
      </span>
    </p>
  );
}

/**
 * The last prices under the chart of a long history, from the latest: each its day, its amount in
 * the unit of the figure and its change from the one before, a button that opens it; all of them
 * on demand.
 */
function LastPrices({
  read,
  onOpen,
}: {
  readonly read: OfferPrices;
  readonly onOpen: Opener;
}): ReactElement {
  const { t } = useTranslation();
  const [isAll, setIsAll] = useState(false);
  const headingId = useId();
  const latestFirst = [...read.prices].reverse();
  const listed = isAll ? latestFirst : latestFirst.slice(0, PRICES_LISTED);
  return (
    <div className="article-prices-last">
      <div className="article-prices-last-head">
        <h3 id={headingId}>{t("purchasing.article.prices.last")}</h3>
        <button
          type="button"
          className="article-prices-all"
          aria-expanded={isAll}
          onClick={() => setIsAll(!isAll)}
        >
          {isAll
            ? t("purchasing.article.prices.fewer")
            : t("purchasing.article.prices.all", { total: read.countShown })}
        </button>
      </div>
      <ul aria-labelledby={headingId}>
        {listed.map((price) => (
          <li key={price.id}>
            <button
              type="button"
              aria-haspopup="dialog"
              onClick={(event) => onOpen(price, event.currentTarget)}
            >
              <span className="article-prices-last-day">{price.day}</span>
              <span className="article-prices-last-amount">
                <b>{price.shown}</b>
                {read.per === null
                  ? null
                  : ` ${t("purchasing.article.prices.per", { unit: read.per })}`}
              </span>
              <span className="article-prices-last-change" data-way={price.change?.way}>
                {price.change === null
                  ? null
                  : price.change.percent === null
                    ? t("purchasing.article.prices.lastChange.amount", {
                        amount: price.change.amount,
                      })
                    : t("purchasing.article.prices.lastChange.both", {
                        amount: price.change.amount,
                        percent: price.change.percent,
                      })}
              </span>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}

/**
 * What the prices of an offer say, read only unless `onOpen` is given, as the inspector of an
 * article shows those of its preferred offer and the comparison of the offers those of the offer
 * selected (decided by Bram on 2026-12-05): none yet; no current one; or how the current one moved
 * from the price before, unchanged since its day, with what the inspector says around it; then the
 * price that waits, if one does.
 */
export function PriceSummary({
  read,
  onOpen,
  beforeTheMovement,
  afterTheMovement,
}: {
  readonly read: OfferPrices;
  /** Opens a price from its link in how the price moved: the prices are read only without it. */
  readonly onOpen?: Opener;
  /** What shows above how the current price moved: its figure, in the inspector of an article. */
  readonly beforeTheMovement?: (current: PurchasePrice) => ReactNode;
  /** What shows under how the current price moved: how old it is, in the inspector of an article. */
  readonly afterTheMovement?: (current: PurchasePrice) => ReactNode;
}): ReactElement {
  const { t } = useTranslation();
  if (read.prices.length === 0) {
    return <p className="article-prices-none">{t("purchasing.article.prices.none")}</p>;
  }
  const current = currentOf(read);
  // A price is dated tomorrow at the latest: one at most waits.
  const waiting = read.prices.find(({ standing }) => standing === PriceStanding.Waiting);
  return (
    <>
      {current === undefined ? (
        <p className="article-prices-none">{t("purchasing.article.prices.noCurrent")}</p>
      ) : (
        <>
          {beforeTheMovement?.(current)}
          <Movement read={read} current={current} {...(onOpen === undefined ? {} : { onOpen })} />
          {afterTheMovement?.(current)}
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

/** The prices once read: the current one, how it moved, the chart and the last prices. */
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
  // The price whose correction is open, one at a time, and the control it was opened from.
  const [opened, setOpened] = useState<OpenedPrice | undefined>(undefined);
  const openedFrom = useRef<HTMLElement | null>(null);
  const [period, setPeriod] = useState<Period>(FIRST_PERIOD);
  // A price removed is hidden from its banner on, until the core kept it.
  const shown = { ...read, prices: read.prices.filter(({ id }) => !isHidden(id)) };
  if (shown.prices.length === 0) {
    return <PriceSummary read={shown} />;
  }
  const isLong = hasPeriods(shown);
  const openFromTheSection: Opener = (price, from) => {
    openedFrom.current = from;
    setOpened({ id: price.id, from: "section" });
  };
  const openedHere =
    opened?.from === "section" ? shown.prices.find(({ id }) => id === opened.id) : undefined;
  return (
    <>
      <PriceSummary
        read={shown}
        onOpen={openFromTheSection}
        beforeTheMovement={(current) => (
          <CurrentPrice
            offer={offer}
            ofAVariant={ofAVariant}
            current={current}
            onOpen={openFromTheSection}
          />
        )}
        afterTheMovement={(current) => {
          const daysOld = shown.drawnToday - current.drawnDay;
          return isOld(daysOld, oldAfter) ? (
            <div className="article-prices-old">
              <Callout
                isCompact
                icon={ClockIcon}
                title={t("purchasing.article.prices.old.title", { days: oldAfter })}
              >
                <p>{t("purchasing.article.prices.old.text", { count: daysOld })}</p>
              </Callout>
            </div>
          ) : null;
        }}
      />
      {shown.prices.length < PRICES_DRAWN ? null : (
        <>
          <div className="article-prices-evolution">
            <span>
              {shown.per === null
                ? t("purchasing.article.prices.evolutionOfThePack")
                : t("purchasing.article.prices.evolution", { unit: shown.per })}
            </span>
            {isLong ? (
              <Segmented
                label={t("purchasing.article.prices.period.label")}
                size={SegmentedSize.Small}
                options={[
                  {
                    value: Period.SixMonths,
                    label: t("purchasing.article.prices.period.sixMonths"),
                  },
                  { value: Period.OneYear, label: t("purchasing.article.prices.period.oneYear") },
                  { value: Period.All, label: t("purchasing.article.prices.period.all") },
                ]}
                value={period}
                onValueChange={(chosen) => {
                  const next = Object.values(Period).find((known) => known === chosen);
                  if (next !== undefined) {
                    setPeriod(next);
                  }
                }}
              />
            ) : null}
          </div>
          <PriceCurve
            read={shown}
            period={isLong ? period : Period.All}
            changes={changes}
            opened={opened}
            onOpened={setOpened}
          />
          {shown.prices.length > PRICES_LISTED ? (
            <LastPrices read={shown} onOpen={openFromTheSection} />
          ) : null}
        </>
      )}
      <Popover
        anchor={openedFrom}
        label={
          openedHere === undefined ? t("purchasing.article.prices.title") : pointName(t, openedHere)
        }
        open={openedHere !== undefined}
        onOpenChange={(isOpen) => {
          if (!isOpen) {
            setOpened(undefined);
            // A correction refused and left is put back.
            changes.onRevert();
          }
        }}
      >
        {openedHere === undefined ? null : (
          <PriceOfThePoint
            key={openedHere.id}
            price={openedHere}
            changes={changes}
            onCorrected={() => setOpened(undefined)}
          />
        )}
      </Popover>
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
  /**
   * Where the panel says how a price is added to the offer once its prices are read, which the
   * form of a new price in the card of the offer sends through.
   */
  readonly addition: RefObject<PriceAddition | undefined>;
};

/**
 * The prices of the preferred offer in the inspector of its article (CPT-06.8, CPT-25.20, recette
 * rc.5 entry 32): its unit price and the pack it comes from, how it moved since the price before,
 * from three prices the chart of their history in the unit of the figure, from four the last of
 * them, each price opening to be corrected or removed; the form that saves a dated price is in
 * the card of the offer, which adds it through the panel (CPT-8 of the acceptance of 0.3.0-rc.1);
 * then, for a current price an invoice recorded wrote, where it came from (CPT-29.8); read from
 * their route, one call, again after a change and once the database changed.
 */
export function ArticlePrices({
  offer,
  ofAVariant,
  onPricesChanged,
  onSaid,
  addition,
}: ArticlePricesProps): ReactElement {
  const { t } = useTranslation();
  const headingId = useId();
  const heading = useRef<HTMLHeadingElement>(null);
  const prices = useOfferPrices(offer.id);
  const { changes, add, notice } = usePriceChanges({ prices, onPricesChanged, onSaid, heading });
  const { read, retry } = prices;
  const oldAfter = useOldPriceDays();
  const current = read.status === PageStatus.Shown ? currentOf(read) : undefined;
  // How the card of the offer adds a price, once the prices are read: today, and the price of the
  // day when the current one grew old, its amount again from today.
  useLayoutEffect(() => {
    addition.current =
      read.status === PageStatus.Shown
        ? {
            offerId: offer.id,
            today: read.todayShown,
            unchanged: unchangedOf(read, oldAfter),
            add,
          }
        : undefined;
  });
  useLayoutEffect(
    () => () => {
      addition.current = undefined;
    },
    [addition],
  );
  return (
    <>
      <section className="article-inspector-section" aria-labelledby={headingId}>
        <h2 id={headingId} className="article-inspector-heading" ref={heading} tabIndex={-1}>
          {t("purchasing.article.prices.title")}
        </h2>
        {read.status === PageStatus.Failed ? (
          <ListingFailure message={t("purchasing.article.prices.loadFailed")} onRetry={retry} />
        ) : null}
        {read.status === PageStatus.Shown ? (
          <PricesShown
            offer={offer}
            ofAVariant={ofAVariant}
            read={read}
            changes={changes}
            oldAfter={oldAfter}
          />
        ) : null}
        {notice === undefined ? null : (
          <p className="article-page-refusal" role="alert">
            {notice}
          </p>
        )}
      </section>
      {current === undefined || current.source === null ? null : (
        <PriceSource source={current.source} />
      )}
    </>
  );
}
