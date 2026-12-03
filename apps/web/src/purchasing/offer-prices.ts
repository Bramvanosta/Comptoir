import { useEffect, useState } from "react";
import type * as Bindings from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { PageStatus, ReadAgain } from "./article-page.ts";

/**
 * The purchase prices of an offer as the core writes them, from the earliest, each with where it
 * stands, and today with the number it is drawn at.
 */
export type OfferPrices = Bindings.ShownPurchasePrices;
/** A purchase price as the core writes it: its standing, its amount and day, the numbers drawn. */
export type PurchasePrice = Bindings.ShownPurchasePrice;
/** A purchase price as the core answers its addition: its identifier is what the page reads. */
export type AddedPrice = Bindings.PurchasePrice;

/** The prices of the preferred offer: loading, read, or not read. */
export type PricesRead =
  | { readonly status: typeof PageStatus.Loading }
  | { readonly status: typeof PageStatus.Failed }
  | ({ readonly status: typeof PageStatus.Shown } & OfferPrices);

/** What the panel shows of the prices of an offer, and what reads them again. */
export type OfferPricesState = {
  readonly read: PricesRead;
  /** Asks again for prices that could not be read. */
  readonly retry: () => void;
  /** Reads the prices again after a change of one of them; says whether the core answered, with what. */
  readonly readAgain: () => Promise<PricesReadAgain>;
};

/** What came of a read of the prices asked again: the prices, once the core answered. */
export type PricesReadAgain =
  | { readonly outcome: typeof ReadAgain.Read; readonly prices: OfferPrices }
  | { readonly outcome: typeof ReadAgain.Failed };

/**
 * The prices of one offer, from the earliest, each with where it stands, and today at the venue,
 * as the core decides and writes them: one call, asked again by `retry` after a
 * failure and by `readAgain` after a change. One read is under way at a time: the first before
 * anything can change, `retry` only while no price is shown, and the reads after the changes one
 * after the other, as the changes are; the panel is drawn again for another offer.
 */
export function useOfferPrices(offerId: string): OfferPricesState {
  const [read, setRead] = useState<PricesRead>({ status: PageStatus.Loading });
  const [tries, setTries] = useState(0);

  async function readNow(): Promise<PricesReadAgain> {
    const prices = await desktopApi.listPurchasePricesOfOffer(offerId).catch(() => undefined);
    if (prices === undefined) {
      setRead((current) =>
        current.status === PageStatus.Shown ? current : { status: PageStatus.Failed },
      );
      return { outcome: ReadAgain.Failed };
    }
    setRead({ status: PageStatus.Shown, ...prices });
    return { outcome: ReadAgain.Read, prices };
  }

  // biome-ignore lint/correctness/useExhaustiveDependencies: a try is what asks again.
  useEffect(() => {
    readNow();
  }, [offerId, tries]);

  return {
    read,
    retry: () => {
      setRead({ status: PageStatus.Loading });
      setTries((count) => count + 1);
    },
    readAgain: readNow,
  };
}
