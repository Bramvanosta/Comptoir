import {
  Callout,
  CalloutTone,
  ColumnAlign,
  Content,
  Section,
  SectionHeader,
  Table,
} from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import type { ScenarioTab, ShownForecastCash } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { figureRow } from "./figure-rows.tsx";
import { ForecastEntry, useForecastInTheSidebar } from "./forecast-entries.tsx";
import { ForecastToolbar } from "./forecast-toolbar.tsx";
import { scenarioToRead, useScenarioChosen } from "./scenario-chosen.tsx";
import "./forecast.css";

/** What Trésorerie reads: the scenarios, and the cash plan of the one chosen. */
type CashRead = {
  readonly scenarios: readonly ScenarioTab[];
  readonly cash: ShownForecastCash;
};

/** The scenarios, then the cash plan of the one chosen, or of the base. */
async function readTheCash(chosen: string | null): Promise<CashRead> {
  const { scenarios } = await desktopApi.listScenarios();
  const cash = await desktopApi.readForecastCash(scenarioToRead(chosen, scenarios));
  return { scenarios, cash };
}

/**
 * Trésorerie, the seventh entry of Prévisionnel (CPT-27.29, `Previsionnel-tresorerie`): the
 * toolbar, the account's lowest point said first, in the info tone over zero and in the bad tone
 * under it, then the account month by month, the columns of the months sharing one width. Every
 * figure, tone and sentence is the core's, of the scenario chosen.
 */
export function ForecastCashScreen(): ReactElement {
  const { t } = useTranslation();
  const { scenario: chosen } = useScenarioChosen();
  useForecastInTheSidebar(ForecastEntry.Cash);
  const asked = useAskedListing(() => readTheCash(chosen), { atOnce: chosen ?? "" });
  const read = asked.listed;
  if (read === undefined) {
    return (
      <>
        <ForecastToolbar title={t("forecast.entries.cash")} />
        <Content>
          {asked.hasFailed ? (
            <ListingFailure message={t("forecast.cash.loadFailed")} onRetry={asked.readAgain} />
          ) : null}
        </Content>
      </>
    );
  }
  const { cash, scenarios } = read;
  const { callout, table } = cash;
  return (
    <>
      <ForecastToolbar
        title={cash.toolbar.title}
        subtitle={cash.toolbar.subtitle}
        scenarios={scenarios}
      />
      <Content focusableAs={cash.toolbar.title}>
        <div className="forecast-cash-callout">
          <Callout
            tone={callout.tone === "bad" ? CalloutTone.Bad : CalloutTone.Info}
            title={callout.title}
          >
            <p>{callout.text}</p>
          </Callout>
        </div>
        <Section>
          <SectionHeader title={table.title} meta={table.subtitle} />
          <div className="forecast-year forecast-cash">
            <Table
              label={table.title}
              columns={[
                { label: table.head },
                ...table.columns.map((label) => ({ label, align: ColumnAlign.End })),
              ]}
              rows={table.rows.map(figureRow)}
            />
          </div>
        </Section>
      </Content>
    </>
  );
}
