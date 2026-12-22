import type { SidebarSubEntry } from "@comptoir/ui";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { ForecastInTheSidebar } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { Area } from "../routes/areas.ts";
import { Path } from "../routes/paths.ts";
import { useSubEntriesInTheSidebar } from "../shell/sidebar-sub-entries.tsx";

/** The entries of Prévisionnel, in their order (`Previsionnel-synthese`). */
export const ForecastEntry = {
  Summary: "summary",
  Sales: "sales",
  Year: "year",
  Charges: "charges",
  Investments: "investments",
  Financing: "financing",
  Cash: "cash",
  ThreeYears: "threeYears",
  Scenarios: "scenarios",
} as const;
export type ForecastEntry = (typeof ForecastEntry)[keyof typeof ForecastEntry];

/** The path of each entry of Prévisionnel. */
export const PATH_OF_THE_ENTRY: Readonly<Record<ForecastEntry, Path>> = {
  [ForecastEntry.Summary]: Path.Forecast,
  [ForecastEntry.Sales]: Path.ForecastSales,
  [ForecastEntry.Year]: Path.ForecastYear,
  [ForecastEntry.Charges]: Path.ForecastCharges,
  [ForecastEntry.Investments]: Path.ForecastInvestments,
  [ForecastEntry.Financing]: Path.ForecastFinancing,
  [ForecastEntry.Cash]: Path.ForecastCash,
  [ForecastEntry.ThreeYears]: Path.ForecastThreeYears,
  [ForecastEntry.Scenarios]: Path.ForecastScenarios,
};

// What the core writes of a count of nothing: the entry then shows none.
const NONE = "0";

/** The count the core writes beside an entry, none for the entries it counts nothing of. */
function countOf(entry: ForecastEntry, counted: ForecastInTheSidebar): string {
  switch (entry) {
    case ForecastEntry.Sales:
      return counted.salesShown;
    case ForecastEntry.Investments:
      return counted.investmentsShown;
    case ForecastEntry.Scenarios:
      return counted.scenariosShown;
    default:
      return NONE;
  }
}

/**
 * Gives the sidebar the entries of Prévisionnel once the forecast is started, the one shown
 * current, Ventes, Investissements and Scénarios with the counts the core writes (none for
 * nothing); the area alone before it is started. Read once the screen shows, at once when `counted`
 * changes (what the screen knows changed: the forecast started), and again when the database
 * changes or the window takes the focus back.
 */
export function useForecastInTheSidebar(current: ForecastEntry, counted = ""): void {
  const { t } = useTranslation();
  const sidebar = useAskedListing(() => desktopApi.readSidebar(), { atOnce: counted });
  const forecast = sidebar.listed?.forecast;
  const given = useMemo(() => {
    if (forecast === undefined) {
      return undefined;
    }
    if (forecast === null) {
      return { area: Area.Forecast, subEntries: [], current: undefined };
    }
    const subEntries: readonly SidebarSubEntry[] = Object.values(ForecastEntry).map((entry) => {
      const count = countOf(entry, forecast);
      return {
        id: entry,
        label: t(`forecast.entries.${entry}`),
        href: PATH_OF_THE_ENTRY[entry],
        ...(count === NONE ? {} : { count }),
      };
    });
    return { area: Area.Forecast, subEntries, current };
  }, [forecast, current, t]);
  useSubEntriesInTheSidebar(given);
}
