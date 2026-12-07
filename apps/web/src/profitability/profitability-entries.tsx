import type { SidebarSubEntry } from "@comptoir/ui";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { Area } from "../routes/areas.ts";
import { Path } from "../routes/paths.ts";
import { useSubEntriesInTheSidebar } from "../shell/sidebar-sub-entries.tsx";

/** The entries of Rentabilité, in their order: Canaux, Établissement, Appareils. */
export const ProfitabilityEntry = {
  Channels: "channels",
  Venue: "venue",
  Appliances: "appliances",
} as const;
export type ProfitabilityEntry = (typeof ProfitabilityEntry)[keyof typeof ProfitabilityEntry];

const PATH_OF: Readonly<Record<ProfitabilityEntry, Path>> = {
  [ProfitabilityEntry.Channels]: Path.Channels,
  [ProfitabilityEntry.Venue]: Path.Venue,
  [ProfitabilityEntry.Appliances]: Path.Appliances,
};

// What the core writes of a count of nothing: the sidebar then shows none, as Prune A draws a
// station without data.
const NONE = "0";

/**
 * Gives the sidebar the entries of Rentabilité, the one shown current, Canaux and Appareils with
 * the counts of the channels and of the appliances the core writes (none for nothing): read once
 * the screen shows, and again when
 * `counted` changes, what the screen knows of the count, the database changes or the window takes
 * the focus back. The entries are given at once, the count once read.
 */
export function useProfitabilityInTheSidebar(current: ProfitabilityEntry, counted = ""): void {
  const { t } = useTranslation();
  const channels = t("profitability.entries.channels.title");
  const venue = t("profitability.entries.venue.title");
  const appliances = t("profitability.entries.appliances.title");
  const sidebar = useAskedListing(() => desktopApi.readSidebar(), { atOnce: counted });
  const channelsShown = sidebar.listed?.profitability.channelsShown ?? NONE;
  const appliancesShown = sidebar.listed?.profitability.appliancesShown ?? NONE;
  const given = useMemo(() => {
    const labels: Readonly<Record<ProfitabilityEntry, string>> = {
      [ProfitabilityEntry.Channels]: channels,
      [ProfitabilityEntry.Venue]: venue,
      [ProfitabilityEntry.Appliances]: appliances,
    };
    const counts: Readonly<Record<ProfitabilityEntry, string>> = {
      [ProfitabilityEntry.Channels]: channelsShown,
      [ProfitabilityEntry.Venue]: NONE,
      [ProfitabilityEntry.Appliances]: appliancesShown,
    };
    const subEntries: readonly SidebarSubEntry[] = Object.values(ProfitabilityEntry).map(
      (entry) => ({
        id: entry,
        label: labels[entry],
        href: PATH_OF[entry],
        ...(counts[entry] === NONE ? {} : { count: counts[entry] }),
      }),
    );
    return { area: Area.Profitability, subEntries, current };
  }, [channels, venue, appliances, channelsShown, appliancesShown, current]);
  useSubEntriesInTheSidebar(given);
}
