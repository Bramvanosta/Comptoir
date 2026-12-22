import { Content } from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { type ForecastEntry, useForecastInTheSidebar } from "./forecast-entries.tsx";
import { ForecastToolbar } from "./forecast-toolbar.tsx";
import "./forecast.css";

/**
 * An entry of Prévisionnel whose screen comes with a later ticket (CPT-27.11 to CPT-27.14,
 * CPT-27.27 to CPT-27.29): the toolbar the area shares, its title the entry's and "Scénario" once
 * the scenarios are read, over an empty content (gap G-27.10-6). The entry is current in the
 * sidebar.
 */
export function ForecastEntryScreen({ entry }: { readonly entry: ForecastEntry }): ReactElement {
  const { t } = useTranslation();
  useForecastInTheSidebar(entry);
  const listed = useAskedListing(() => desktopApi.listScenarios()).listed;
  return (
    <>
      <ForecastToolbar
        title={t(`forecast.entries.${entry}`)}
        {...(listed === undefined ? {} : { scenarios: listed.scenarios })}
      />
      <Content>{null}</Content>
    </>
  );
}
