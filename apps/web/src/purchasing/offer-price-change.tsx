import { type ReactElement, type RefObject, useRef } from "react";
import { useTranslation } from "react-i18next";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { PageStatus } from "./article-page.ts";
import { isOld, useOldPriceDays } from "./old-prices.ts";
import { type AddedPrice, type OfferPrices, useOfferPrices } from "./offer-prices.ts";
import { PriceAdditionForm } from "./price-addition-form.tsx";
import { usePriceChanges } from "./price-changes.ts";
import { PriceStanding } from "./price-curve.ts";

/**
 * How a price is added to the preferred offer of an article, as "Prix de l'offre retenue" holds
 * it: the offer, today at the venue, the amount of its current price grown old, and the addition,
 * sent in turn with the corrections and removals of its curve, which it reads again after.
 */
export type PriceAddition = {
  readonly offerId: string;
  readonly today: string;
  readonly unchanged: string | undefined;
  readonly add: (addition: () => Promise<AddedPrice | undefined>) => Promise<void>;
};

/** The amount of the current price, as a field holds it, when it grew old; nothing otherwise. */
export function unchangedOf(read: OfferPrices, oldAfter: number): string | undefined {
  const current = read.prices.find(({ standing }) => standing === PriceStanding.Current);
  return current !== undefined && isOld(read.drawnToday - current.drawnDay, oldAfter)
    ? current.value
    : undefined;
}

type OfferPriceChangeProps = {
  readonly offerId: string;
  /** What the form is named by: the offer it changes the price of. */
  readonly label: string;
  /** How many times "Saisir un nouveau prix…" asked for the amount. */
  readonly focusAsked: number;
  /** Reads the offers again, once the current price of the offer changed. */
  readonly onPricesChanged: () => Promise<unknown>;
  /** Says what changed in the status region of the page. */
  readonly onSaid: (said: string) => void;
  /** A price was saved: the form closes. */
  readonly onSaved: () => void;
  readonly onCancel: () => void;
};

/** Sends an addition through `add`, then tells `onSaved` once the core kept the price. */
function sendThen(
  add: PriceAddition["add"],
  onSaved: () => void,
): (addition: () => Promise<AddedPrice | undefined>) => Promise<void> {
  return async (addition) => {
    let isSaved = false;
    await add(async () => {
      const added = await addition();
      isSaved = added !== undefined;
      return added;
    });
    if (isSaved) {
      onSaved();
    }
  };
}

/**
 * The form of a new price of an offer that is not the preferred one: its prices read for today at
 * the venue and its current price, then added and read again as the panel of the preferred offer
 * does, the offers read again when its current price changed.
 */
function OwnPriceChange({
  offerId,
  label,
  focusAsked,
  onPricesChanged,
  onSaid,
  onSaved,
  onCancel,
}: OfferPriceChangeProps): ReactElement | null {
  const { t } = useTranslation();
  // A removal moves the focus to a heading; nothing is removed from this form.
  const heading = useRef<HTMLElement | null>(null);
  const prices = useOfferPrices(offerId);
  const { add } = usePriceChanges({ prices, onPricesChanged, onSaid, heading });
  const oldAfter = useOldPriceDays();
  const { read, retry } = prices;
  if (read.status === PageStatus.Failed) {
    return <ListingFailure message={t("purchasing.article.prices.loadFailed")} onRetry={retry} />;
  }
  if (read.status !== PageStatus.Shown) {
    return null;
  }
  const unchanged = unchangedOf(read, oldAfter);
  return (
    <PriceAdditionForm
      offerId={offerId}
      label={label}
      today={read.todayShown}
      {...(unchanged === undefined ? {} : { unchanged })}
      focusAsked={focusAsked}
      send={sendThen(add, onSaved)}
      onCancel={onCancel}
    />
  );
}

/**
 * The form of a new price of an offer, in its card (CPT-8 of the acceptance of 0.3.0-rc.1): for
 * the preferred offer, through "Prix de l'offre retenue", whose curve and figure follow, and whose
 * changes are sent one after the other; for another offer, through its own prices.
 */
export function OfferPriceChange({
  preferred,
  ...props
}: OfferPriceChangeProps & {
  /** How "Prix de l'offre retenue" adds a price to the preferred offer, once its prices are read. */
  readonly preferred: RefObject<PriceAddition | undefined>;
}): ReactElement | null {
  const ofThePreferred = preferred.current;
  if (ofThePreferred === undefined || ofThePreferred.offerId !== props.offerId) {
    return <OwnPriceChange {...props} />;
  }
  return (
    <PriceAdditionForm
      offerId={props.offerId}
      label={props.label}
      today={ofThePreferred.today}
      {...(ofThePreferred.unchanged === undefined ? {} : { unchanged: ofThePreferred.unchanged })}
      focusAsked={props.focusAsked}
      send={sendThen(ofThePreferred.add, props.onSaved)}
      onCancel={props.onCancel}
    />
  );
}
