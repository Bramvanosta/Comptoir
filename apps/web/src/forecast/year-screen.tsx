import {
  ColumnAlign,
  Content,
  Field,
  FieldType,
  Menu,
  Section,
  SectionHeader,
  Table,
  type TableRow,
  TriggerLook,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  CalendarMonth,
  CalendarMonthChange,
  ErrorDto,
  ScenarioTab,
  SeasonKey,
  ShownCalendar,
  ShownForecastYear,
} from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { figureRow, RowLabel } from "./figure-rows.tsx";
import { ForecastEntry, useForecastInTheSidebar } from "./forecast-entries.tsx";
import { ForecastToolbar } from "./forecast-toolbar.tsx";
import { scenarioToRead, useScenarioChosen } from "./scenario-chosen.tsx";
import "./forecast.css";

/** What L'année reads: the scenarios, and the first year of the one chosen. */
type YearRead = {
  readonly scenarios: readonly ScenarioTab[];
  readonly year: ShownForecastYear;
};

/** The scenarios, then the first year of the one chosen, or of the base. */
async function readTheYear(chosen: string | null): Promise<YearRead> {
  const { scenarios } = await desktopApi.listScenarios();
  const year = await desktopApi.readForecastYear(scenarioToRead(chosen, scenarios));
  return { scenarios, year };
}

/** The entry of "Saison" for a month closed: no season is its value. */
const CLOSED = "closed";

/** The season of an entry of "Saison", none for a month closed. */
function seasonOf(value: string): SeasonKey | null {
  return value === "winter" || value === "summer" ? value : null;
}

/** A write of a month that did not go through: refused, or not answered. */
type NotDone = Exclude<Sent<ShownCalendar, ErrorDto>, { data: ShownCalendar }>;

/**
 * What the screen says of a write of a month that did not go through: days that are not those of
 * the month, nothing or no number typed, or the core out of reach.
 */
function refusalOf(t: TFunction, notDone: NotDone): string {
  if ("isUnreachable" in notDone) {
    return t("forecast.year.refused.unreachable");
  }
  switch (notDone.failure.kind) {
    case "invalid_days":
      return t("forecast.year.refused.days");
    case "invalid_input":
      return t(
        notDone.failure.data.reason === "empty"
          ? "forecast.year.refused.valueMissing"
          : "forecast.year.refused.notANumber",
      );
    default:
      return t("forecast.year.refused.failed");
  }
}

/**
 * The days open of a month in their field, as the core holds them: sent with the month's season
 * once left when they differ, or when they were refused, the refusal said on the field, which keeps
 * what was typed.
 */
function DaysField({
  month,
  error,
  onLeft,
}: {
  readonly month: CalendarMonth;
  readonly error: string | undefined;
  readonly onLeft: (typed: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState(month.daysOpen);
  return (
    <div className="forecast-year-field">
      <Field
        label={t("forecast.year.daysOf", { month: month.name })}
        isLabelHidden
        type={FieldType.Decimal}
        isFigure
        value={typed}
        onValueChange={setTyped}
        onBlur={() => {
          if (typed !== month.daysOpen || error !== undefined) {
            onLeft(typed);
          }
        }}
        {...(error === undefined ? {} : { error })}
      />
    </div>
  );
}

/** The season of a month, Prune A's `PopUpButton`: winter, summer, or none for a month closed. */
function SeasonPopUp({
  month,
  onChoose,
}: {
  readonly month: CalendarMonth;
  readonly onChoose: (season: SeasonKey | null) => void;
}): ReactElement {
  const { t } = useTranslation();
  const chosen = month.season ?? CLOSED;
  return (
    <div className="forecast-year-season">
      <Menu
        trigger={{
          look: TriggerLook.PopUp,
          label: month.seasonShown,
          name: t("forecast.year.seasonOf", { month: month.name, season: month.seasonShown }),
        }}
        items={[
          { value: "winter", label: t("forecast.year.seasons.winter") },
          { value: "summer", label: t("forecast.year.seasons.summer") },
          { value: CLOSED, label: t("forecast.year.seasons.closed") },
        ].map((item) => ({ ...item, isChecked: item.value === chosen }))}
        onChoose={(value) => {
          if (value !== chosen) {
            onChoose(seasonOf(value));
          }
        }}
      />
    </div>
  );
}

/**
 * "Mois par mois" (`Previsionnel-annee`): the head and the months the core writes, the days open
 * and the season of each month in their fields, then each row of figures of the core. The columns
 * of the months share one width.
 */
function YearTable({
  year,
  errors,
  onDays,
  onSeason,
}: {
  readonly year: ShownForecastYear;
  readonly errors: Readonly<Record<string, string>>;
  readonly onDays: (month: CalendarMonth, typed: string) => void;
  readonly onSeason: (month: CalendarMonth, season: SeasonKey | null) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { table, calendar } = year;
  const { months } = calendar;
  const rows: TableRow[] = [
    {
      id: "days",
      cells: [
        <RowLabel key="label" label={t("forecast.year.days")} detail={calendar.closedSaid} />,
        ...months.map((month) => (
          <DaysField
            // A value the core answered anew replaces what the field holds.
            key={`${month.month} ${month.daysOpen}`}
            month={month}
            error={errors[month.month]}
            onLeft={(typed) => onDays(month, typed)}
          />
        )),
      ],
    },
    {
      id: "seasons",
      cells: [
        <RowLabel
          key="label"
          label={t("forecast.year.season")}
          detail={t("forecast.year.seasonDetail")}
        />,
        ...months.map((month) => (
          <SeasonPopUp
            key={month.month}
            month={month}
            onChoose={(season) => onSeason(month, season)}
          />
        )),
      ],
    },
    ...table.rows.map(figureRow),
  ];
  return (
    <div className="forecast-year">
      <Table
        label={table.title}
        columns={[
          { label: table.head },
          ...table.columns.map((label) => ({ label, align: ColumnAlign.End })),
        ]}
        rows={rows}
      />
    </div>
  );
}

/**
 * L'année, the third entry of Prévisionnel (CPT-27.12, `Previsionnel-annee`): the toolbar, and the
 * first year month by month of the scenario chosen, its calendar in fields, each sale and each line
 * to what is left. The days open and the season of a month are written once left or chosen, as
 * the base's, the year then read again; every figure, tone and sentence is the core's.
 */
export function ForecastYearScreen(): ReactElement {
  const { t } = useTranslation();
  const { scenario: chosen } = useScenarioChosen();
  useForecastInTheSidebar(ForecastEntry.Year);
  const asked = useAskedListing(() => readTheYear(chosen), { atOnce: chosen ?? "" });
  // The refusal of each month's days, by its month, kept until its next write.
  const [errors, setErrors] = useState<Readonly<Record<string, string>>>({});
  // Why a season could not be written, said over the table.
  const [said, setSaid] = useState<string | undefined>(undefined);

  // Each month as the core answered its last write, by its month, until the year read again holds
  // it; and how many writes are under way.
  const written = useRef(new Map<string, Promise<CalendarMonth>>());
  const writing = useRef(0);
  useEffect(() => {
    if (!asked.isAsking && !asked.hasFailed && writing.current === 0) {
      written.current.clear();
    }
  }, [asked.isAsking, asked.hasFailed]);

  /**
   * Writes a month once its write under way is done, `change` given the month as the core then
   * holds it: days typed then a season chosen quicker than the year is read again each keep what
   * the other wrote.
   */
  async function write(
    month: CalendarMonth,
    change: (held: CalendarMonth) => CalendarMonthChange,
  ): Promise<NotDone | undefined> {
    writing.current += 1;
    const before = written.current.get(month.month);
    const done = (async () => {
      const held = before === undefined ? month : await before;
      const sentOnce = await sent(() =>
        answerOrError(desktopApi.changeCalendarMonth(month.month, change(held))),
      );
      const answered =
        "data" in sentOnce
          ? (sentOnce.data.months.find((shown) => shown.month === month.month) ?? held)
          : held;
      return { answered, notDone: "data" in sentOnce ? undefined : sentOnce };
    })();
    written.current.set(
      month.month,
      done.then(({ answered }) => answered),
    );
    const { notDone } = await done;
    writing.current -= 1;
    if (notDone === undefined) {
      asked.readAgain();
    }
    return notDone;
  }

  function keepTheError(month: string, error: string | undefined): void {
    setErrors((shown) => {
      const { [month]: _, ...others } = shown;
      return error === undefined ? others : { ...others, [month]: error };
    });
  }

  async function onDays(month: CalendarMonth, typed: string): Promise<void> {
    const notDone = await write(month, (held) => ({ days: typed, season: held.season }));
    keepTheError(month.month, notDone === undefined ? undefined : refusalOf(t, notDone));
  }

  async function onSeason(month: CalendarMonth, season: SeasonKey | null): Promise<void> {
    const notDone = await write(month, (held) => ({ days: held.daysOpen, season }));
    setSaid(notDone === undefined ? undefined : refusalOf(t, notDone));
  }

  const read = asked.listed;
  if (read === undefined) {
    return (
      <>
        <ForecastToolbar title={t("forecast.entries.year")} />
        <Content>
          {asked.hasFailed ? (
            <ListingFailure message={t("forecast.year.loadFailed")} onRetry={asked.readAgain} />
          ) : null}
        </Content>
      </>
    );
  }
  const { year, scenarios } = read;
  return (
    <>
      <ForecastToolbar
        title={year.toolbar.title}
        subtitle={year.toolbar.subtitle}
        scenarios={scenarios}
      />
      <Content>
        {said === undefined ? null : (
          <p className="forecast-year-said" role="alert">
            {said}
          </p>
        )}
        <Section>
          <SectionHeader title={year.table.title} meta={year.table.subtitle} />
          <YearTable
            year={year}
            errors={errors}
            onDays={(month, typed) => void onDays(month, typed)}
            onSeason={(month, season) => void onSeason(month, season)}
          />
        </Section>
      </Content>
    </>
  );
}
