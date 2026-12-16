import { useEffect, useRef, useState } from "react";
import type * as Bindings from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useDataChanged } from "../data/data-changed.ts";
import { keyOfCountedParts, useStationPreferences } from "../profitability/station-preferences.tsx";

/**
 * The full cost of a recipe as its page shows it (CPT-14.3, CPT-11.7), every figure and sentence
 * written by the core: the cost with its parts and what it misses, in the inspector; what its
 * steps cost, each step and the heading of the steps, with the totals of their times that the
 * inspector shows.
 */
export type FullCostShown = {
  readonly cost: Bindings.ShownFullCost;
  readonly steps: Bindings.StepCostsOnItsPage;
};

/**
 * The full cost of the recipe of the identifier given, of the parts the station counts: two calls,
 * the cost and the costs of the steps, asked once the preferences are read, then again each time
 * the parts counted change, what the page holds changes (`revision`, what the core last answered of
 * the components and the steps, written as one text), or the database changes, a setting of the
 * venue for one. A read for an earlier change that arrives after a later one is dropped; one that
 * fails keeps what was shown and says it is stale.
 */
export function useFullCost(id: string, revision: string) {
  const counted = useStationPreferences()?.preferences?.countedParts;
  const countedKey = counted === undefined ? undefined : keyOfCountedParts(counted);
  const [shown, setShown] = useState<FullCostShown | undefined>(undefined);
  const [isStale, setIsStale] = useState(false);
  const [changes, setChanges] = useState(0);
  const reads = useRef(0);

  useDataChanged(() => setChanges((count) => count + 1));

  // biome-ignore lint/correctness/useExhaustiveDependencies: a revision, the parts counted by their key or a change of the database is what asks again.
  useEffect(() => {
    if (counted === undefined) {
      return;
    }
    reads.current += 1;
    const read = reads.current;
    Promise.all([desktopApi.readFullCost(id, counted), desktopApi.readStepCosts(id, counted)]).then(
      ([cost, steps]) => {
        if (read === reads.current) {
          setShown({ cost, steps });
          setIsStale(false);
        }
      },
      () => {
        if (read === reads.current) {
          setIsStale(true);
        }
      },
    );
  }, [id, countedKey, revision, changes]);

  return { shown, isStale };
}
