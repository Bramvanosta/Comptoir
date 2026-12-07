import { type RefObject, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useLocation } from "react-router";
import type { ErrorDto } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import { useIsDrawn, usePendingRemovals } from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { PageStatus, ReadAgain } from "./article-page.ts";
import type { AddedPrice, OfferPrices, OfferPricesState, PurchasePrice } from "./offer-prices.ts";
import { amountRefusal } from "./price-addition-form.tsx";
import { PriceStanding } from "./price-curve.ts";
import type { PriceChanges } from "./price-curve.tsx";

/** Whether the core answered that it has no such price: removed elsewhere in the meantime. */
function isGone(answered: Sent<unknown, ErrorDto>): boolean {
  return "failure" in answered && answered.failure.kind === "unknown_purchase_price";
}

/** The current price as the core says it, to tell whether a change moved it. */
function currentOf({ prices }: OfferPrices): string {
  return JSON.stringify(prices.find(({ standing }) => standing === PriceStanding.Current) ?? null);
}

export type PriceChangesState = {
  /** What the points of the curve do with their price. */
  readonly changes: PriceChanges;
  /** Sends an addition once the changes before it are answered, then reads the prices again. */
  readonly add: (addition: () => Promise<AddedPrice | undefined>) => Promise<void>;
  /** What a change could not do, said in the panel: a removal refused, a read that failed. */
  readonly notice: string | undefined;
};

/**
 * The changes of the prices of an offer: an addition, a correction or a removal, each sent once
 * the one before it is answered; then the prices are read again, and the offers too when the
 * current price changed, since the line of the offer and the unit price follow it. What changed is
 * said in the status region of the page; after a removal, the focus goes to the heading of the
 * panel, the point being gone.
 */
export function usePriceChanges({
  prices,
  onPricesChanged,
  onSaid,
  heading,
}: {
  readonly prices: OfferPricesState;
  readonly onPricesChanged: () => Promise<unknown>;
  readonly onSaid: (said: string) => void;
  readonly heading: RefObject<HTMLElement | null>;
}): PriceChangesState {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const { removeLater } = usePendingRemovals();
  const isDrawn = useIsDrawn();
  const [notice, setNotice] = useState<string | undefined>(undefined);
  const [refused, setRefused] = useState<{ id: string; reason: string } | undefined>(undefined);
  // The changes, sent one after the other.
  const queue = useRef<Promise<unknown>>(Promise.resolve());
  // How many prices left the curve: once the prices read again are drawn, the heading takes the
  // focus again, a frame after the popover of the point that left gives it back.
  const [removals, setRemovals] = useState(0);
  useEffect(() => {
    if (removals === 0) {
      return undefined;
    }
    const frame = requestAnimationFrame(() => heading.current?.focus());
    return () => cancelAnimationFrame(frame);
  }, [removals, heading]);
  // The prices last shown, which a change compares the current price with.
  const shown = useRef(prices.read);
  shown.current = prices.read;

  function inTurn<Made>(change: () => Promise<Made>): Promise<Made> {
    const made = queue.current.then(change);
    queue.current = made.catch(() => undefined);
    return made;
  }

  /**
   * Reads the prices again, the offers too when the current price moved; says what changed, as
   * the prices read again write it, or nothing when they no longer hold the price it names.
   */
  async function afterChange(said: (read: OfferPrices) => string | undefined): Promise<void> {
    const before = shown.current;
    const again = await prices.readAgain();
    if (again.outcome === ReadAgain.Failed) {
      setNotice(t("purchasing.article.prices.readAgainFailed"));
      return;
    }
    setNotice(undefined);
    if (before.status !== PageStatus.Shown || currentOf(before) !== currentOf(again.prices)) {
      await onPricesChanged();
    }
    const saying = said(again.prices);
    if (saying !== undefined) {
      onSaid(saying);
    }
  }

  async function correct(price: PurchasePrice, typed: string): Promise<boolean> {
    return inTurn(async () => {
      const corrected = await sent(() =>
        answerOrError(desktopApi.correctPurchasePrice(price.id, { amount: typed })),
      );
      if (isGone(corrected)) {
        setRefused(undefined);
        await afterRemoval(t("purchasing.article.prices.gone", { day: price.day }));
        return true;
      }
      if ("data" in corrected) {
        setRefused(undefined);
        await afterChange((read) => {
          const kept = read.prices.find(({ id }) => id === price.id);
          return kept === undefined
            ? t("purchasing.article.prices.gone", { day: price.day })
            : t("purchasing.article.prices.corrected", { day: kept.day, amount: kept.amount });
        });
        return true;
      }
      setRefused({ id: price.id, reason: reasonOf(corrected) });
      return false;
    });
  }

  function reasonOf(failed: Exclude<Sent<unknown, ErrorDto>, { data: unknown }>): string {
    if ("isUnreachable" in failed) {
      return t("purchasing.article.unreachable");
    }
    const { failure } = failed;
    if (failure.kind !== "invalid_input") {
      return t("purchasing.article.changeFailed");
    }
    return amountRefusal(t, failure.data.reason);
  }

  /** Once a price left the curve, its point with it: the focus goes to the heading of the panel. */
  async function afterRemoval(said: string): Promise<void> {
    heading.current?.focus();
    await afterChange(() => said);
    setRemovals((count) => count + 1);
  }

  /**
   * Removes the price at once behind the banner that brings it back, as the deletion of an article
   * (decisions.md, "A deletion written at once, undone from the journal"), the focus on the heading
   * of the panel, its point gone; the removal and its undo are sent in turn with the other
   * changes, and a price the core keeps shows again with why under the banner.
   */
  function remove(price: PurchasePrice): void {
    setNotice(undefined);
    removeLater({
      id: price.id,
      message: t("purchasing.article.prices.removedLater", { day: price.day }),
      page: pathname,
      send: () =>
        inTurn(async () => {
          const removed = await sent(() => answerOrError(desktopApi.removePurchasePrice(price.id)));
          // A price the core no longer has is removed as well.
          if (!("data" in removed || isGone(removed))) {
            return t("purchasing.article.prices.notRemoved", {
              day: price.day,
              why: reasonOf(removed),
            });
          }
          if (isDrawn.current) {
            await afterChange(() => undefined);
          }
          return undefined;
        }),
      undo: () =>
        inTurn(async () => {
          const said = await undoneOrSaid(t, { kind: "purchase_price", id: price.id });
          if (said === undefined && isDrawn.current) {
            await afterChange(() => undefined);
          }
          return said;
        }),
    });
    setRemovals((count) => count + 1);
  }

  async function add(addition: () => Promise<AddedPrice | undefined>): Promise<void> {
    await inTurn(async () => {
      const added = await addition();
      if (added !== undefined) {
        await afterChange((read) => {
          const saved = read.prices.find(({ id }) => id === added.id);
          return saved === undefined
            ? undefined
            : t("purchasing.article.prices.saved", { amount: saved.amount, day: saved.day });
        });
      }
    });
  }

  return {
    changes: {
      onCorrect: correct,
      onRemove: remove,
      onRevert: () => setRefused(undefined),
      refusalOf: ({ id }) => (refused?.id === id ? refused.reason : undefined),
    },
    add,
    notice,
  };
}
