import { Content } from "@comptoir/ui";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type {
  ForecastNeed,
  ForecastNotStarted,
  ScenarioTab,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { ForecastChargesParameter, ForecastChargesPart, Path } from "../routes/paths.ts";
import { ForecastEmpty } from "./forecast-empty.tsx";
import { ForecastEntry, useForecastInTheSidebar } from "./forecast-entries.tsx";
import { ForecastToolbar } from "./forecast-toolbar.tsx";
import "./forecast.css";

/** What Prévisionnel shows: what the forecast needs before it starts, or its scenarios. */
type ForecastRead =
  | { readonly kind: "not_started"; readonly forecast: ForecastNotStarted }
  | { readonly kind: "summary"; readonly scenarios: readonly ScenarioTab[] };

/** The forecast read: what it needs while it is not started; once started, its scenarios. */
async function readTheForecast(): Promise<ForecastRead> {
  const forecast = await desktopApi.readForecast(null);
  if (forecast.state === "not_started") {
    return { kind: "not_started", forecast };
  }
  const { scenarios } = await desktopApi.listScenarios();
  return { kind: "summary", scenarios };
}

/** The path of Charges of the forecast on "Toi", which "Les donner" opens. */
const CHARGES_ON_YOU = `${Path.ForecastCharges}?${new URLSearchParams({
  [ForecastChargesParameter.Part]: ForecastChargesPart.You,
}).toString()}`;

/**
 * Synthèse, the first entry of Prévisionnel (CPT-27.10). Before the forecast is started, the area
 * says what it needs and starts it (`Previsionnel-vide`): "Commencer le prévisionnel 2027" starts
 * it on the first month proposed and Synthèse shows, "Les donner" starts it and opens Charges on
 * "Toi", each other need opens what gives it. Once started, the toolbar the area shares. Every
 * word is the core's; read again once the database changed or the window takes the focus back.
 */
export function ForecastSummaryScreen(): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const asked = useAskedListing(readTheForecast);
  const read = asked.listed;
  useForecastInTheSidebar(ForecastEntry.Summary, read?.kind ?? "");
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
  return (
    <>
      <ForecastToolbar title={t("forecast.entries.summary")} scenarios={read.scenarios} />
      <Content>{null}</Content>
    </>
  );
}
