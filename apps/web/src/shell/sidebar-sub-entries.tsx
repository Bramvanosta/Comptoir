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
 * Gives the sidebar the sub-entries of the screen's area while the screen shows, `undefined` for
 * none yet; they leave with the screen. `given` keeps its identity between renders that do not
 * change it.
 */
export function useSubEntriesInTheSidebar(given: SubEntriesOfAnArea | undefined): void {
  const give = useContext(GiveSubEntries);
  useEffect(() => {
    give?.(given);
  }, [give, given]);
  useEffect(() => () => give?.(undefined), [give]);
}
