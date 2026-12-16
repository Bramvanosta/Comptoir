import { useEffect, useRef, useState } from "react";
import type * as Bindings from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useDataChanged } from "../data/data-changed.ts";
import { keyOfCountedParts, useStationPreferences } from "../profitability/station-preferences.tsx";
import { usePendingRemovals, useReadAfterARemoval } from "../removal/pending-removal.tsx";

/** A sale taken off a channel whose banner has not closed: its identifier and its channel. */
export type SaleStopping = { readonly saleId: string; readonly channelId: string };

/**
 * The channels of the recipe of the identifier given as its page shows them (CPT-14.7), every
 * figure and sentence written by the core, of the parts the station counts: asked once the
 * preferences are read, then again each time the parts counted change, what the page holds changes
 * (`revision`, as the full cost reads it), a sale is taken off or comes back, a removal is sent,
 * or the database changes. A sale being stopped is read as stopped, so that its card is empty and
 * the toolbar counts one channel less before the core answered. A read for an earlier change that arrives after
 * a later one is dropped; one that fails keeps what was shown.
 */
export function useRecipeChannels(id: string, revision: string) {
  const countedParts = useStationPreferences()?.preferences?.countedParts;
  const countedKey = countedParts === undefined ? undefined : keyOfCountedParts(countedParts);
  const { isHidden } = usePendingRemovals();
  const [shown, setShown] = useState<Bindings.ShownChannelsOfARecipe | undefined>(undefined);
  const [stopping, setStopping] = useState<readonly SaleStopping[]>([]);
  const [changes, setChanges] = useState(0);
  const reads = useRef(0);
  const readAgain = (): void => setChanges((count) => count + 1);

  useDataChanged(readAgain);
  useReadAfterARemoval(readAgain);

  const stoppingOn = stopping
    .filter(({ saleId }) => isHidden(saleId))
    .map(({ channelId }) => channelId);
  const asked = JSON.stringify(stoppingOn);

  // biome-ignore lint/correctness/useExhaustiveDependencies: a revision, the sales stopping, the parts counted by their key or a change of the database is what asks again.
  useEffect(() => {
    if (countedParts === undefined) {
      return;
    }
    reads.current += 1;
    const read = reads.current;
    desktopApi.readChannelsOfRecipe(id, stoppingOn, countedParts).then(
      (channels) => {
        if (read === reads.current) {
          setShown(channels);
        }
      },
      () => undefined,
    );
  }, [id, countedKey, revision, changes, asked]);

  return {
    shown,
    countedParts,
    readAgain,
    /** Reads the sale given as stopped while its banner shows. */
    stop: (sale: SaleStopping): void => setStopping((before) => [...before, sale]),
  };
}

/** The channels of a recipe as its page reads them, and what reads them again. */
export type RecipeChannelsRead = ReturnType<typeof useRecipeChannels>;
