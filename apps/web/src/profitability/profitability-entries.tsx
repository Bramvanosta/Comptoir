import {
  BadgeColour,
  CoffeeIcon,
  EmptyState,
  type Icon,
  ShoppingBagIcon,
  type SidebarSubEntry,
  StoreIcon,
} from "@comptoir/ui";
import { type ReactElement, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { Area } from "../routes/areas.ts";
import { Path } from "../routes/paths.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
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

/**
 * What Canaux holds until its screen is built (CPT-13.5), by the badges of what it will hold in
 * their hues of the mockups.
 */
const MARKS_OF_THE_CHANNELS: readonly { readonly colour: BadgeColour; readonly icon: Icon }[] = [
  { colour: BadgeColour.Copper, icon: CoffeeIcon },
  { colour: BadgeColour.Blue, icon: ShoppingBagIcon },
  { colour: BadgeColour.Green, icon: StoreIcon },
];

// What the core writes of a count of nothing: the sidebar then shows none, as Prune A draws a
// station without data.
const NONE = "0";

/**
 * Gives the sidebar the entries of Rentabilité, the one shown current, Appareils with the count of
 * the appliances the core writes (none for nothing): read once the screen shows, and again when
 * `counted` changes, what the screen knows of the count, the database changes or the window takes
 * the focus back. The entries are given at once, the count once read.
 */
export function useProfitabilityInTheSidebar(current: ProfitabilityEntry, counted = ""): void {
  const { t } = useTranslation();
  const channels = t("profitability.entries.channels.title");
  const venue = t("profitability.entries.venue.title");
  const appliances = t("profitability.entries.appliances.title");
  const sidebar = useAskedListing(() => desktopApi.readSidebar(), { atOnce: counted });
  const appliancesShown = sidebar.listed?.profitability.appliancesShown ?? NONE;
  const given = useMemo(() => {
    const labels: Readonly<Record<ProfitabilityEntry, string>> = {
      [ProfitabilityEntry.Channels]: channels,
      [ProfitabilityEntry.Venue]: venue,
      [ProfitabilityEntry.Appliances]: appliances,
    };
    const subEntries: readonly SidebarSubEntry[] = Object.values(ProfitabilityEntry).map(
      (entry) => ({
        id: entry,
        label: labels[entry],
        href: PATH_OF[entry],
        ...(entry === ProfitabilityEntry.Appliances && appliancesShown !== NONE
          ? { count: appliancesShown }
          : {}),
      }),
    );
    return { area: Area.Profitability, subEntries, current };
  }, [channels, venue, appliances, appliancesShown, current]);
  useSubEntriesInTheSidebar(given);
}

/**
 * Canaux, the first entry of Rentabilité, until its screen (CPT-13.5): its toolbar, and what it
 * will hold said in an empty state.
 */
export function ChannelsScreen(): ReactElement {
  const { t } = useTranslation();
  useProfitabilityInTheSidebar(ProfitabilityEntry.Channels);
  return (
    <>
      <ScreenToolbar title={t("profitability.entries.channels.title")} />
      <EmptyState
        marks={MARKS_OF_THE_CHANNELS}
        title={t("profitability.entries.channels.toCome")}
        text={t("profitability.entries.channels.toComeExplanation")}
      />
    </>
  );
}
