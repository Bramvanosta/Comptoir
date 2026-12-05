import type { SidebarSubEntry } from "@comptoir/ui";
import { createContext, useContext, useEffect } from "react";
import type { Area } from "../routes/areas.ts";

/** The sub-entries a screen gives the entry of its area, and the one it shows, if any. */
export type SubEntriesOfAnArea = {
  readonly area: Area;
  readonly subEntries: readonly SidebarSubEntry[];
  readonly current: string | undefined;
};

/** What the shell gives a screen to set the sub-entries of the sidebar, none outside the shell. */
export const GiveSubEntries = createContext<
  ((given: SubEntriesOfAnArea | undefined) => void) | undefined
>(undefined);

/**
 * Gives the sidebar the sub-entries of the screen's area once the screen has them, `undefined`
 * while it reads them. The last given stay while the next screen of the same area reads its own,
 * so that nothing in the sidebar moves from one page of a recipe to the next (Recette rc.5, 23);
 * the shell shows them only under the area of the screen. `given` keeps its identity between
 * renders that do not change it.
 */
export function useSubEntriesInTheSidebar(given: SubEntriesOfAnArea | undefined): void {
  const give = useContext(GiveSubEntries);
  useEffect(() => {
    if (given !== undefined) {
      give?.(given);
    }
  }, [give, given]);
}
