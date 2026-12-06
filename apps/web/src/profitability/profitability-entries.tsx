import {
  BadgeColour,
  ClockIcon,
  CoffeeIcon,
  CookingPotIcon,
  EmptyState,
  FlameIcon,
  HandIcon,
  HouseIcon,
  type Icon,
  type SidebarSubEntry,
  ShoppingBagIcon,
  SnowflakeIcon,
  StoreIcon,
} from "@comptoir/ui";
import { type ReactElement, useMemo } from "react";
import { useTranslation } from "react-i18next";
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
 * What an entry holds until its screen is built, by the badges of what it will hold in their hues
 * of the mockups: the channels (CPT-13.5), the venue and its work (CPT-12.4), the appliances
 * (CPT-11.6).
 */
const MARKS_OF: Readonly<
  Record<ProfitabilityEntry, readonly { readonly colour: BadgeColour; readonly icon: Icon }[]>
> = {
  [ProfitabilityEntry.Channels]: [
    { colour: BadgeColour.Copper, icon: CoffeeIcon },
    { colour: BadgeColour.Blue, icon: ShoppingBagIcon },
    { colour: BadgeColour.Green, icon: StoreIcon },
  ],
  [ProfitabilityEntry.Venue]: [
    { colour: BadgeColour.Rose, icon: HandIcon },
    { colour: BadgeColour.Grey, icon: ClockIcon },
    { colour: BadgeColour.Slate, icon: HouseIcon },
  ],
  [ProfitabilityEntry.Appliances]: [
    { colour: BadgeColour.Signal, icon: FlameIcon },
    { colour: BadgeColour.Signal, icon: CookingPotIcon },
    { colour: BadgeColour.Signal, icon: SnowflakeIcon },
  ],
};

/** The texts of each entry in the catalog: its name, and what it will hold. */
const TEXTS_OF = {
  [ProfitabilityEntry.Channels]: {
    title: "profitability.entries.channels.title",
    toCome: "profitability.entries.channels.toCome",
    toComeExplanation: "profitability.entries.channels.toComeExplanation",
  },
  [ProfitabilityEntry.Venue]: {
    title: "profitability.entries.venue.title",
    toCome: "profitability.entries.venue.toCome",
    toComeExplanation: "profitability.entries.venue.toComeExplanation",
  },
  [ProfitabilityEntry.Appliances]: {
    title: "profitability.entries.appliances.title",
    toCome: "profitability.entries.appliances.toCome",
    toComeExplanation: "profitability.entries.appliances.toComeExplanation",
  },
} as const;

/**
 * Gives the sidebar the entries of Rentabilité, the one shown current. Their counts come with the
 * screens of Canaux and Appareils, from the read of the sidebar.
 */
function useProfitabilityInTheSidebar(current: ProfitabilityEntry): void {
  const { t } = useTranslation();
  const channels = t(TEXTS_OF.channels.title);
  const venue = t(TEXTS_OF.venue.title);
  const appliances = t(TEXTS_OF.appliances.title);
  const given = useMemo(() => {
    const labels: Readonly<Record<ProfitabilityEntry, string>> = {
      [ProfitabilityEntry.Channels]: channels,
      [ProfitabilityEntry.Venue]: venue,
      [ProfitabilityEntry.Appliances]: appliances,
    };
    const subEntries: readonly SidebarSubEntry[] = Object.values(ProfitabilityEntry).map(
      (entry) => ({ id: entry, label: labels[entry], href: PATH_OF[entry] }),
    );
    return { area: Area.Profitability, subEntries, current };
  }, [channels, venue, appliances, current]);
  useSubEntriesInTheSidebar(given);
}

/**
 * An entry of Rentabilité before its screen: its toolbar, and what it will hold said in an empty
 * state. It reads nothing from the core.
 */
function EntryToCome({ entry }: { readonly entry: ProfitabilityEntry }): ReactElement {
  const { t } = useTranslation();
  useProfitabilityInTheSidebar(entry);
  const texts = TEXTS_OF[entry];
  return (
    <>
      <ScreenToolbar title={t(texts.title)} />
      <EmptyState
        marks={MARKS_OF[entry]}
        title={t(texts.toCome)}
        text={t(texts.toComeExplanation)}
      />
    </>
  );
}

/** Canaux, the first entry of Rentabilité, until its screen (CPT-13.5). */
export function ChannelsScreen(): ReactElement {
  return <EntryToCome entry={ProfitabilityEntry.Channels} />;
}

/** Établissement, the second entry of Rentabilité, until its screen (CPT-12.4). */
export function VenueScreen(): ReactElement {
  return <EntryToCome entry={ProfitabilityEntry.Venue} />;
}

/** Appareils, the third entry of Rentabilité, until its screen (CPT-11.6). */
export function AppliancesScreen(): ReactElement {
  return <EntryToCome entry={ProfitabilityEntry.Appliances} />;
}
