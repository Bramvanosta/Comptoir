import { Content, Inspector, Split } from "@comptoir/ui";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type {
  ForecastNeed,
  ForecastNotStarted,
  MissingShown,
  ScenarioTab,
  ShownForecastSummary,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { ForecastChargesParameter, ForecastChargesPart, Path } from "../routes/paths.ts";
import { ForecastEmpty } from "./forecast-empty.tsx";
import { ForecastEntry, useForecastInTheSidebar } from "./forecast-entries.tsx";
import { ForecastToolbar } from "./forecast-toolbar.tsx";
import { scenarioToRead, useScenarioChosen } from "./scenario-chosen.tsx";
import {
  BreakEvenShownPart,
  BusiestMonthPart,
  IncompleteCalloutShown,
  RestsOnPart,
  SalesShown,
  StatementShown,
  WhatIsLeftPart,
} from "./summary-parts.tsx";
import "./forecast.css";

/** What Prévisionnel shows: what the forecast needs before it starts, or its summary. */
type ForecastRead =
  | { readonly kind: "not_started"; readonly forecast: ForecastNotStarted }
  | {
      readonly kind: "summary";
      readonly summary: ShownForecastSummary;
      readonly scenarios: readonly ScenarioTab[];
    };

/**
 * The forecast read: what it needs while it is not started; once started, its scenarios and the
 * summary of the one chosen, or of the base when the one chosen is no longer there.
 */
async function readTheForecast(chosen: string | null): Promise<ForecastRead> {
  const forecast = await desktopApi.readForecast(null);
  if (forecast.state === "not_started") {
    return { kind: "not_started", forecast };
  }
  const { scenarios } = await desktopApi.listScenarios();
  const summary = await desktopApi.readForecastSummary(scenarioToRead(chosen, scenarios));
  return { kind: "summary", summary, scenarios };
}

/** The path of Charges of the forecast on "Toi", which "Les donner" opens. */
const CHARGES_ON_YOU = `${Path.ForecastCharges}?${new URLSearchParams({
  [ForecastChargesParameter.Part]: ForecastChargesPart.You,
}).toString()}`;

/**
 * What opens what each thing missing needs: its article on Articles, its recipe, Réglages on
 * Établissement, or the sales.
 */
function useWhatGivesTheMissing(): (missing: MissingShown) => void {
  const navigate = useNavigate();
  return (missing) => {
    switch (missing.opens) {
      case "article":
        if (missing.id !== null) {
          void navigate(generatePath(Path.Article, { id: missing.id }));
        }
        return;
      case "recipe":
        if (missing.id !== null) {
          void navigate(generatePath(Path.Recipe, { id: missing.id }));
        }
        return;
      case "settings":
        desktopApi.openSettings("venue").catch(() => undefined);
        return;
      case "sale":
        void navigate(Path.ForecastSales);
        return;
    }
  };
}

/**
 * Synthèse, the first entry of Prévisionnel (CPT-27.10). Before the forecast is started, the area
 * says what it needs and starts it (`Previsionnel-vide`): "Commencer le prévisionnel 2027" starts
 * it on the first month proposed and Synthèse shows, "Les donner" starts it and opens Charges on
 * "Toi", each other need opens what gives it. Once started, the summary of the first year of the
 * scenario chosen (`Previsionnel-synthese`): with a cost missing, the callout first and the figures
 * bounded (`Previsionnel-incomplet`). Every figure, tone and sentence is the core's; read again
 * once the database changed or the window takes the focus back.
 */
export function ForecastSummaryScreen(): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { scenario } = useScenarioChosen();
  const asked = useAskedListing(() => readTheForecast(scenario), { atOnce: scenario ?? "" });
  const read = asked.listed;
  useForecastInTheSidebar(ForecastEntry.Summary, read?.kind ?? "");
  const onMissing = useWhatGivesTheMissing();
  const [isStarting, setIsStarting] = useState(false);
  const [hasFailed, setHasFailed] = useState(false);

  function start(forecast: ForecastNotStarted, then?: string): void {
    setIsStarting(true);
    setHasFailed(false);
    desktopApi.startForecast(forecast.firstMonth).then(
      () => {
        setIsStarting(false);
        asked.readAgain();
        if (then !== undefined) {
          void navigate(then);
        }
      },
      () => {
        setIsStarting(false);
        setHasFailed(true);
      },
    );
  }

  function act(forecast: ForecastNotStarted, need: ForecastNeed): void {
    switch (need.key) {
      case "recipes":
        if (need.recipeId !== null) {
          void navigate(generatePath(Path.Recipe, { id: need.recipeId }));
        }
        return;
      case "channels":
        void navigate(Path.Channels);
        return;
      case "fixed_charges":
        void navigate(Path.Venue);
        return;
      case "vat":
        desktopApi.openSettings("venue").catch(() => undefined);
        return;
      case "contributions":
        start(forecast, CHARGES_ON_YOU);
        return;
    }
  }

  if (read === undefined) {
    return (
      <>
        <ForecastToolbar title={t("navigation.forecast")} />
        <Content>
          {asked.hasFailed ? (
            <ListingFailure message={t("forecast.summary.loadFailed")} onRetry={asked.readAgain} />
          ) : null}
        </Content>
      </>
    );
  }
  if (read.kind === "not_started") {
    const { forecast } = read;
    return (
      <>
        <ForecastToolbar title={t("navigation.forecast")} subtitle={forecast.toolbarSubtitle} />
        <Content>
          <ForecastEmpty
            forecast={forecast}
            isStarting={isStarting}
            hasFailed={hasFailed}
            onStart={() => start(forecast)}
            onAct={(need) => act(forecast, need)}
          />
        </Content>
      </>
    );
  }
  const { summary, scenarios } = read;
  return (
    <>
      <ForecastToolbar
        title={summary.toolbar.title}
        subtitle={summary.toolbar.subtitle}
        scenarios={scenarios}
      />
      <Split>
        <Content focusableAs={summary.toolbar.title}>
          {summary.incomplete === null ? null : (
            <div className="forecast-incomplete">
              <IncompleteCalloutShown callout={summary.incomplete} onMissing={onMissing} />
            </div>
          )}
          <StatementShown statement={summary.statement} />
          <BreakEvenShownPart breakEven={summary.breakEven} />
          <SalesShown sales={summary.sales} />
        </Content>
        <Inspector label={t("forecast.summary.inspector")} isFocusable>
          <WhatIsLeftPart left={summary.whatIsLeft} onMissing={onMissing} />
          {summary.busiestMonth === null ? null : (
            <BusiestMonthPart busiest={summary.busiestMonth} />
          )}
          <RestsOnPart restsOn={summary.restsOn} />
        </Inspector>
      </Split>
    </>
  );
}
