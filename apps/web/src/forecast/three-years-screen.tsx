import { ColumnAlign, Content, Panel, Section, SectionHeader, Table } from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";
import type {
  ForecastChangeGiven,
  ScenarioTab,
  ShownForecastThreeYears,
  WhatChangesShown,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { ForecastChargesParameter, Path } from "../routes/paths.ts";
import { type ChargeRefusal, refusedOn, useChargeWrite } from "./charge-writes.ts";
import { figureRow } from "./figure-rows.tsx";
import { ForecastEntry, useForecastInTheSidebar } from "./forecast-entries.tsx";
import { ForecastToolbar } from "./forecast-toolbar.tsx";
import { FigureField, PopUpField } from "./sale-fields.tsx";
import { scenarioToRead, useScenarioChosen } from "./scenario-chosen.tsx";
import "./forecast.css";

/** What Sur 3 ans reads: the scenarios, and the three years of the one chosen. */
type ThreeYearsRead = {
  readonly scenarios: readonly ScenarioTab[];
  readonly years: ShownForecastThreeYears;
};

/** The scenarios, then the three years of the one chosen, or of the base. */
async function readTheThreeYears(chosen: string | null): Promise<ThreeYearsRead> {
  const { scenarios } = await desktopApi.listScenarios();
  const years = await desktopApi.readForecastThreeYears(scenarioToRead(chosen, scenarios));
  return { scenarios, years };
}

/**
 * The refusal of a change of the first month: a month would have more days open than it has
 * (`daysOpen`), or the month refused (`firstMonth`).
 */
function firstMonthRefusal(refusal: ChargeRefusal | undefined): string | undefined {
  return refusal !== undefined && ["daysOpen", "firstMonth"].includes(refusal.field ?? "")
    ? refusal.said
    : undefined;
}

/**
 * "Ce que tu fais évoluer" (`Previsionnel-trois-ans`): "Premier mois" first, a pop-up of the
 * months of the two years after today (gap G-27.29-1), then the change of the sales of each year
 * on the year before, each written once left, its refusal said on it, and "Charges datées", each
 * dated change opening its charge on Charges.
 */
function WhatChanges({
  changes,
  onWritten,
}: {
  readonly changes: WhatChangesShown;
  readonly onWritten: () => void;
}): ReactElement {
  const { refusal, write } = useChargeWrite(onWritten);
  const change = (given: ForecastChangeGiven): void =>
    void write(() => desktopApi.changeForecast(given));
  const { firstMonth, secondYear, thirdYear, datedChanges } = changes;
  const firstRefused = firstMonthRefusal(refusal);
  // What the core holds: the fields start again from it once it changes.
  const held = `${secondYear.value} ${thirdYear.value}`;
  return (
    <Panel>
      <div className="forecast-changes">
        <div className="forecast-change-month">
          <PopUpField
            label={firstMonth.label}
            shown={firstMonth.shown}
            items={firstMonth.choices.map((choice) => ({
              value: choice.month,
              label: choice.shown,
            }))}
            value={firstMonth.month}
            onChoose={(month) => {
              if (month !== firstMonth.month) {
                change({ firstMonth: month });
              }
            }}
          />
          {firstRefused === undefined ? null : (
            <p className="forecast-changes-refusal" role="alert">
              {firstRefused}
            </p>
          )}
        </div>
        <div className="forecast-change-year">
          <FigureField
            key={`second ${held}`}
            label={secondYear.label}
            value={secondYear.value}
            after="%"
            {...refusedOn(refusal, "changeOfTheSecondYear")}
            onLeft={(typed) => change({ changeOfTheSecondYear: typed })}
          />
        </div>
        <div className="forecast-change-year">
          <FigureField
            key={`third ${held}`}
            label={thirdYear.label}
            value={thirdYear.value}
            after="%"
            {...refusedOn(refusal, "changeOfTheThirdYear")}
            onLeft={(typed) => change({ changeOfTheThirdYear: typed })}
          />
        </div>
        <div className="ui-field forecast-dated-changes">
          <span className="ui-label">{datedChanges.label}</span>
          <ul aria-label={datedChanges.label}>
            {datedChanges.changes.length === 0 ? (
              <li>{datedChanges.noneSaid}</li>
            ) : (
              datedChanges.changes.map((dated) => (
                <li key={`${dated.chargeId} ${dated.said}`}>
                  <Link
                    className="forecast-dated-change"
                    to={`${Path.ForecastCharges}?${ForecastChargesParameter.Charge}=${dated.chargeId}`}
                  >
                    {dated.said}
                  </Link>
                </li>
              ))
            )}
          </ul>
          <p className="forecast-isec-text">{datedChanges.detail}</p>
        </div>
      </div>
      {refusal !== undefined &&
      firstRefused === undefined &&
      !["changeOfTheSecondYear", "changeOfTheThirdYear"].includes(refusal.field ?? "") ? (
        <p className="forecast-changes-refusal" role="alert">
          {refusal.said}
        </p>
      ) : null}
    </Panel>
  );
}

/**
 * Sur 3 ans, the eighth entry of Prévisionnel (CPT-27.29, `Previsionnel-trois-ans`): the toolbar,
 * what changes over the years, and the figures year by year, what is left a month against the pay
 * aimed for in its tone. A change is the base's, the three years then read again; every figure,
 * tone and sentence is the core's, of the scenario chosen.
 */
export function ForecastThreeYearsScreen(): ReactElement {
  const { t } = useTranslation();
  const { scenario: chosen } = useScenarioChosen();
  useForecastInTheSidebar(ForecastEntry.ThreeYears);
  const asked = useAskedListing(() => readTheThreeYears(chosen), { atOnce: chosen ?? "" });
  const read = asked.listed;
  if (read === undefined) {
    return (
      <>
        <ForecastToolbar title={t("forecast.entries.threeYears")} />
        <Content>
          {asked.hasFailed ? (
            <ListingFailure
              message={t("forecast.threeYears.loadFailed")}
              onRetry={asked.readAgain}
            />
          ) : null}
        </Content>
      </>
    );
  }
  const { years, scenarios } = read;
  const { table } = years;
  return (
    <>
      <ForecastToolbar
        title={years.toolbar.title}
        subtitle={years.toolbar.subtitle}
        scenarios={scenarios}
      />
      <Content>
        <Section>
          <SectionHeader title={years.whatChanges.title} />
          <WhatChanges changes={years.whatChanges} onWritten={asked.readAgain} />
        </Section>
        <Section>
          <SectionHeader title={table.title} meta={table.subtitle} />
          <div className="forecast-years">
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
