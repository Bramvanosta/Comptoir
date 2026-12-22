import { FieldGrid, FieldGridColumns, Line, Lines, type RowBadge } from "@comptoir/ui";
import type { ReactElement, ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type {
  CalendarMonth,
  ChargeRowOf,
  ChargesSection,
  ForecastChangeGiven,
  ForecastStarted,
  ShownForecast,
  ShownStaffMember,
  StaffMemberChangeGiven,
  StaffMemberWritten,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { ChargesHeader, NoteSection, SourceField } from "./charge-inspector.tsx";
import { refusedOn, useChargeWrite } from "./charge-writes.ts";
import { FigureField, MonthsFields, PopUpField } from "./sale-fields.tsx";
import { InspectorSection } from "./summary-parts.tsx";

/** A refusal said under the part it is about. */
function Refused({ said }: { readonly said: string | undefined }): ReactElement | null {
  return said === undefined ? null : (
    <p className="forecast-sale-refusal forecast-charge-refusal" role="alert">
      {said}
    </p>
  );
}

/**
 * The inspector of a person paid by the hour (`Previsionnel-charges-personnel`): "Le coût"
 * "cotisations comprises", the hourly cost and its source; "Les heures" "par mois", the twelve
 * months of the first year; "Sur l'année", their hours and their cost; the note. Every figure is
 * the core's; a field is written once it is left, its refusal said on it.
 */
export function StaffInspector({
  member,
  badge,
  months,
  menu,
  onAnswered,
}: {
  readonly member: ShownStaffMember;
  readonly badge: RowBadge;
  readonly months: readonly CalendarMonth[];
  readonly menu: ReactNode;
  readonly onAnswered: (written: StaffMemberWritten) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, write } = useChargeWrite(onAnswered);
  const change = (given: StaffMemberChangeGiven): void =>
    void write(() => desktopApi.changeStaffMember(member.id, given));
  const hours = refusedOn(refusal, "hours").error;
  return (
    <>
      <ChargesHeader badge={badge} title={member.name} subtitle={member.subtitle} menu={menu} />
      <InspectorSection
        title={t("forecast.charges.staff.cost")}
        meta={t("forecast.charges.staff.costMeta")}
      >
        <FieldGrid columns={FieldGridColumns.Two}>
          <FigureField
            key={member.hourlyCost}
            label={t("forecast.charges.staff.hourly")}
            value={member.hourlyCost}
            after="€"
            {...refusedOn(refusal, "hourlyCost")}
            onLeft={(typed) => change({ hourlyCost: typed })}
          />
          <SourceField
            source={member.source}
            shown={member.sourceShown}
            onChoose={(source) => change({ source })}
          />
        </FieldGrid>
      </InspectorSection>
      <InspectorSection
        title={t("forecast.charges.staff.hours")}
        meta={t("forecast.charges.staff.hoursMeta")}
      >
        <MonthsFields
          key={member.hours.join(" ")}
          months={months}
          values={member.hours}
          onLeft={(typed) => change({ hours: typed })}
        />
        <Refused said={hours} />
        <div className="forecast-charge-grid">
          <Lines>
            <Line
              label={member.year.label}
              {...(member.year.detail === null ? {} : { detail: member.year.detail })}
              value={member.year.value}
              isTotal
            />
          </Lines>
        </div>
        <Refused
          said={
            refusal !== undefined &&
            !["hours", "hourlyCost", "note", "name", "description"].includes(refusal.field ?? "")
              ? refusal.said
              : undefined
          }
        />
      </InspectorSection>
      <NoteSection
        key={member.note ?? ""}
        note={member.note}
        {...refusedOn(refusal, "note")}
        onLeft={(note) => change({ note })}
      />
    </>
  );
}

/** The title of a row of "Toi", as the core writes it. */
function titleOf(you: ChargesSection, of: ChargeRowOf): string {
  return you.rows.find((row) => row.of === of)?.title ?? "";
}

/** The subtitle of a row of "Toi", as the core writes it. */
function subtitleOf(you: ChargesSection, of: ChargeRowOf): string | undefined {
  return you.rows.find((row) => row.of === of)?.subtitle;
}

/**
 * The inspector of "Toi", which no mockup draws (gap G-27.28-3), built as the inspector of a
 * charge: the contribution rate and its base, the net pay aimed for and when it is drawn, the
 * person's hours of each month; at a venue subject to VAT, the rate of the purchases and the period
 * of payment (gap G-27.28-2). No source and no note: a setting carries none (decisions.md, "The
 * settings of the forecast and the deferral of a loan"). Each field is written once it is left.
 */
export function YouInspector({
  forecast,
  you,
  badge,
  months,
  onAnswered,
}: {
  readonly forecast: ForecastStarted;
  readonly you: ChargesSection;
  readonly badge: RowBadge;
  readonly months: readonly CalendarMonth[];
  readonly onAnswered: (forecast: ShownForecast) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, write } = useChargeWrite(onAnswered);
  const change = (given: ForecastChangeGiven): void =>
    void write(() => desktopApi.changeForecast(given));
  const bases = [
    { value: "turnover", label: t("forecast.charges.you.onTurnover") },
    { value: "result", label: t("forecast.charges.you.onResult") },
  ];
  const periods = [
    { value: "month", label: t("forecast.charges.you.eachMonth") },
    { value: "quarter", label: t("forecast.charges.you.eachQuarter") },
  ];
  const drawn = subtitleOf(you, "net_pay_aimed_for");
  // What the core holds of the settings: the fields start again from it once it changes.
  const held = JSON.stringify(forecast);
  return (
    <>
      <ChargesHeader badge={badge} title={you.title} subtitle={you.subtitle ?? ""} />
      <InspectorSection title={titleOf(you, "contributions")} meta={null}>
        <FieldGrid columns={FieldGridColumns.Two}>
          <FigureField
            key={`rate ${held}`}
            label={t("forecast.charges.you.rate")}
            value={forecast.contributionRate ?? ""}
            after="%"
            {...refusedOn(refusal, "contributionRate")}
            onLeft={(typed) => change({ contributionRate: typed.trim() === "" ? null : typed })}
          />
          <PopUpField
            label={t("forecast.charges.you.base")}
            shown={bases.find(({ value }) => value === forecast.contributionBase)?.label ?? ""}
            items={bases}
            value={forecast.contributionBase}
            onChoose={(value) => {
              if (value !== forecast.contributionBase) {
                change({ contributionBase: value === "result" ? "result" : "turnover" });
              }
            }}
          />
        </FieldGrid>
      </InspectorSection>
      <InspectorSection title={titleOf(you, "net_pay_aimed_for")} meta={null}>
        <FieldGrid columns={FieldGridColumns.Two}>
          <FigureField
            key={`pay ${held}`}
            label={t("forecast.charges.you.pay")}
            value={forecast.netPayAimedFor ?? ""}
            after="€"
            {...refusedOn(refusal, "netPayAimedFor")}
            onLeft={(typed) => change({ netPayAimedFor: typed.trim() === "" ? null : typed })}
          />
        </FieldGrid>
        {drawn === undefined ? null : <p className="forecast-isec-text">{drawn}</p>}
      </InspectorSection>
      <InspectorSection title={titleOf(you, "hours")} meta={t("forecast.charges.staff.hoursMeta")}>
        <MonthsFields
          key={`hours ${held}`}
          months={months}
          values={forecast.hours ?? months.map(() => "")}
          onLeft={(typed) =>
            change({ hours: typed.every((hours) => hours.trim() === "") ? null : typed })
          }
        />
        <Refused said={refusedOn(refusal, "hours").error} />
      </InspectorSection>
      {forecast.subjectToVat ? (
        <InspectorSection title={t("forecast.charges.vat")} meta={null}>
          <FieldGrid columns={FieldGridColumns.Two}>
            <FigureField
              key={`vat ${held}`}
              label={titleOf(you, "purchases_vat_rate")}
              value={forecast.purchasesVatRate}
              after="%"
              {...refusedOn(refusal, "purchasesVatRate")}
              onLeft={(typed) => change({ purchasesVatRate: typed })}
            />
            <PopUpField
              label={titleOf(you, "vat_period")}
              shown={periods.find(({ value }) => value === forecast.vatPeriod)?.label ?? ""}
              items={periods}
              value={forecast.vatPeriod}
              onChoose={(value) => {
                if (value !== forecast.vatPeriod) {
                  change({ vatPeriod: value === "quarter" ? "quarter" : "month" });
                }
              }}
            />
          </FieldGrid>
        </InspectorSection>
      ) : null}
      <Refused
        said={
          refusal !== undefined &&
          !["contributionRate", "netPayAimedFor", "hours", "purchasesVatRate"].includes(
            refusal.field ?? "",
          )
            ? refusal.said
            : undefined
        }
      />
    </>
  );
}
