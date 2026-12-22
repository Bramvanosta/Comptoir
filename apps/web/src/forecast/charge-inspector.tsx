import {
  Badge,
  BadgeSize,
  Button,
  ButtonSize,
  Field,
  FieldGrid,
  FieldGridColumns,
  IconButton,
  PlusIcon,
  type RowBadge,
  Trash2Icon,
} from "@comptoir/ui";
import { type ReactElement, type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  AssumptionSourceKey,
  CalendarMonth,
  ChargeKindGiven,
  EachMonthShown,
  EachYearShown,
  ForecastChargeChange,
  ForecastChargeKindShown,
  ForecastChargeWritten,
  ShareOfSalesShown,
  ShownForecastCharge,
  StartShown,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { type ChargeRefusal, refusedOn, useChargeWrite } from "./charge-writes.ts";
import { FigureField, PopUpField } from "./sale-fields.tsx";
import { InspectorSection } from "./summary-parts.tsx";

/** The six sources of an assumption, in the order the pop-up lists them. */
export const SOURCES: readonly AssumptionSourceKey[] = [
  "measured",
  "contract",
  "quote",
  "survey",
  "estimated",
  "to_estimate",
];

/** What the inspector does with what the core answered a write of the charge with. */
export type ChargeAnswered = (written: ForecastChargeWritten) => void;

/** What a part of the inspector sends: a change of the charge, or another write of it. */
type Writes = {
  readonly refusal: ChargeRefusal | undefined;
  readonly change: (change: ForecastChargeChange) => void;
  readonly write: (asked: () => Promise<ForecastChargeWritten>) => void;
};

/** What a charge holds by its kind, given back as typed. */
function kindGiven(kind: ForecastChargeKindShown): ChargeKindGiven {
  switch (kind.kind) {
    case "each_month":
      return { kind: "each_month", low: kind.low, kept: kind.kept, high: kind.high };
    case "each_year":
      return {
        kind: "each_year",
        low: kind.low,
        kept: kind.kept,
        high: kind.high,
        month: kind.month,
        isATax: kind.isATax,
      };
    case "share_of_sales":
      return {
        kind: "share_of_sales",
        rate: kind.rate,
        sales: kind.onEverySale
          ? { kind: "every" }
          : { kind: "named", sales: kind.sales.map(({ id }) => id) },
      };
    case "start":
      return { kind: "start", amount: kind.amount, isACharge: kind.isACharge };
    default:
      return kind satisfies never;
  }
}

/** An estimate given back with one of its amounts as typed; any other kind as it is. */
function estimateWith(
  given: ChargeKindGiven,
  field: "low" | "kept" | "high",
  typed: string,
): ChargeKindGiven {
  if (given.kind !== "each_month" && given.kind !== "each_year") {
    return given;
  }
  return {
    ...given,
    low: field === "low" ? typed : given.low,
    kept: field === "kept" ? typed : given.kept,
    high: field === "high" ? typed : given.high,
  };
}

/** A share of sales as the core holds it, given back as typed. */
function shareGiven(
  kind: ShareOfSalesShown,
): ChargeKindGiven & { readonly kind: "share_of_sales" } {
  return {
    kind: "share_of_sales",
    rate: kind.rate,
    sales: kind.onEverySale
      ? { kind: "every" }
      : { kind: "named", sales: kind.sales.map(({ id }) => id) },
  };
}

/**
 * Prune A's `InspectorHeader` of Charges: the badge of the row, its name, what it is, and its menu
 * at the end.
 */
export function ChargesHeader({
  badge,
  title,
  subtitle,
  menu,
}: {
  readonly badge: RowBadge;
  readonly title: string;
  readonly subtitle: string;
  readonly menu?: ReactNode;
}): ReactElement {
  return (
    <header className="forecast-isec forecast-sale-head">
      <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Large} />
      <div className="forecast-sale-names">
        <p className="forecast-sale-title">{title}</p>
        <p className="forecast-sale-subtitle">{subtitle}</p>
      </div>
      {menu}
    </header>
  );
}

/** "Source", the pop-up of the six sources, written once chosen. */
export function SourceField({
  source,
  shown,
  onChoose,
}: {
  readonly source: AssumptionSourceKey;
  readonly shown: string;
  readonly onChoose: (source: AssumptionSourceKey) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <PopUpField
      label={t("forecast.sales.source.label")}
      shown={shown}
      items={SOURCES.map((key) => ({ value: key, label: t(`forecast.sales.source.${key}`) }))}
      value={source}
      onChoose={(value) => {
        const chosen = SOURCES.find((key) => key === value);
        if (chosen !== undefined && chosen !== source) {
          onChoose(chosen);
        }
      }}
    />
  );
}

/** "Note", the note written once it is left, and what becomes of it (`Previsionnel-charges`). */
export function NoteSection({
  note,
  error,
  onLeft,
}: {
  readonly note: string | null;
  readonly error?: string;
  readonly onLeft: (note: string | null) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState(note ?? "");
  const label = t("forecast.charges.note.title");
  return (
    <InspectorSection title={label} meta={null}>
      <Field
        label={label}
        isLabelHidden
        isMultiline
        placeholder={t("forecast.sales.source.notePlaceholder")}
        value={typed}
        onValueChange={setTyped}
        onBlur={() => {
          if (typed !== (note ?? "")) {
            onLeft(typed.trim() === "" ? null : typed);
          }
        }}
        hint={t("forecast.sales.source.inTheExport")}
        {...(error === undefined ? {} : { error })}
      />
    </InspectorSection>
  );
}

/** A refusal said for the whole of a part, when it names no field of it. */
export function RefusalSaid({
  refusal,
  fields,
}: {
  readonly refusal: ChargeRefusal | undefined;
  readonly fields: readonly string[];
}): ReactElement | null {
  if (refusal === undefined || (refusal.field !== undefined && fields.includes(refusal.field))) {
    return null;
  }
  return (
    <p className="forecast-sale-refusal forecast-charge-refusal" role="alert">
      {refusal.said}
    </p>
  );
}

/**
 * "Basse" and "Haute", then "Retenu" and "Source", and what an amount kept outside its range
 * says; at a venue subject to VAT, "TVA" (gap G-27.28-2).
 */
function EstimateFields({
  charge,
  kind,
  writes,
}: {
  readonly charge: ShownForecastCharge;
  readonly kind: EachMonthShown | EachYearShown;
  readonly writes: Writes;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, change } = writes;
  const given = kindGiven(charge.kind);
  const amount = (field: "low" | "kept" | "high", label: string): ReactElement => (
    <FigureField
      label={label}
      value={kind[field]}
      after="€"
      {...refusedOn(refusal, field)}
      onLeft={(typed) => change({ kind: estimateWith(given, field, typed) })}
    />
  );
  return (
    <>
      <FieldGrid columns={FieldGridColumns.Two}>
        {amount("low", t("forecast.charges.amount.low"))}
        {amount("high", t("forecast.charges.amount.high"))}
      </FieldGrid>
      <div className="forecast-charge-grid">
        <FieldGrid columns={FieldGridColumns.Two}>
          {amount("kept", t("forecast.charges.amount.kept"))}
          <SourceField
            source={charge.source}
            shown={charge.sourceShown}
            onChoose={(source) => change({ source })}
          />
        </FieldGrid>
      </div>
      {kind.keptSaid === null ? null : (
        <p className="forecast-isec-text forecast-charge-warn">{kind.keptSaid}</p>
      )}
      <VatField charge={charge} writes={writes} />
      <RefusalSaid refusal={refusal} fields={["low", "kept", "high", "vatRate", "note", "name"]} />
    </>
  );
}

/** "TVA", the rate of VAT of a charge, at a venue subject to VAT alone (gap G-27.28-2). */
function VatField({
  charge,
  writes,
}: {
  readonly charge: ShownForecastCharge;
  readonly writes: Writes;
}): ReactElement | null {
  const { t } = useTranslation();
  if (charge.vatRate === null) {
    return null;
  }
  return (
    <div className="forecast-charge-grid">
      <FieldGrid columns={FieldGridColumns.Two}>
        <FigureField
          label={t("forecast.charges.vat")}
          value={charge.vatRate}
          after="%"
          {...refusedOn(writes.refusal, "vatRate")}
          onLeft={(typed) => writes.change({ vatRate: typed })}
        />
      </FieldGrid>
    </div>
  );
}

/**
 * "Dans le temps", "si le montant change": each dated change, its month and its amount, removed
 * with its trash button; what the charge counts until then; "Ajouter un changement", a month of
 * the three years to choose and an amount, written once the amount is left (`Previsionnel-charges`).
 * A change is not changed in place: it is removed and added again (gap G-27.28-4).
 */
function DatedChanges({
  charge,
  kind,
  writes,
}: {
  readonly charge: ShownForecastCharge;
  readonly kind: EachMonthShown;
  readonly writes: Writes;
}): ReactElement {
  const { t } = useTranslation();
  const [adding, setAdding] = useState<string | undefined>(undefined);
  const from = t("forecast.charges.changes.from");
  const amount = t("forecast.charges.changes.amount");
  const chosen = kind.fromChoices.find(({ month }) => month === adding);
  return (
    <InspectorSection
      title={t("forecast.charges.changes.title")}
      meta={t("forecast.charges.changes.meta")}
    >
      {kind.changes.map((change) => (
        <div key={change.id} className="forecast-change">
          <Field label={from} value={change.fromShown} readOnly />
          <Field label={amount} value={change.amount} after="€" isFigure readOnly />
          <IconButton
            icon={Trash2Icon}
            label={t("forecast.charges.changes.remove", { from: change.fromShown })}
            onClick={() => writes.write(() => desktopApi.removeChargeChange(charge.id, change.id))}
          />
        </div>
      ))}
      {kind.changesSaid === null ? null : <p className="forecast-isec-text">{kind.changesSaid}</p>}
      {adding === undefined ? null : (
        <div className="forecast-change">
          <PopUpField
            label={from}
            shown={chosen?.shown ?? ""}
            items={kind.fromChoices.map(({ month, shown }) => ({ value: month, label: shown }))}
            value={adding}
            onChoose={setAdding}
          />
          <FigureField
            label={amount}
            value=""
            after="€"
            {...refusedOn(writes.refusal, "amount")}
            onLeft={(typed) => {
              if (typed.trim() !== "") {
                writes.write(() =>
                  desktopApi.addChargeChange(charge.id, { from: adding, amount: typed }),
                );
              }
            }}
          />
          <IconButton
            icon={Trash2Icon}
            label={t("forecast.charges.changes.cancel")}
            onClick={() => setAdding(undefined)}
          />
        </div>
      )}
      {writes.refusal?.field === "from" ? (
        <p className="forecast-sale-refusal forecast-charge-refusal" role="alert">
          {writes.refusal.said}
        </p>
      ) : null}
      {adding === undefined ? (
        <div className="forecast-sale-action">
          <Button size={ButtonSize.Small} onClick={() => setAdding(kind.fromProposed)}>
            <PlusIcon />
            {t("forecast.charges.changes.add")}
          </Button>
        </div>
      ) : null}
    </InspectorSection>
  );
}

/** The months of the year from January, each by its name, from the calendar of the first year. */
function monthsOfTheYear(
  months: readonly CalendarMonth[],
): { readonly value: string; readonly label: string }[] {
  return months
    .map((month) => ({ value: String(Number(month.month.slice(5))), label: month.name }))
    .sort((one, other) => Number(one.value) - Number(other.value));
}

/** "Dans l'année": the month a charge of each year is paid in, and whether it is a tax. */
function YearParts({
  charge,
  kind,
  months,
  writes,
}: {
  readonly charge: ShownForecastCharge;
  readonly kind: EachYearShown;
  readonly months: readonly CalendarMonth[];
  readonly writes: Writes;
}): ReactElement {
  const { t } = useTranslation();
  const given = kindGiven(charge.kind);
  const natures = [
    { value: "charge", label: t("forecast.charges.year.charge") },
    { value: "tax", label: t("forecast.charges.year.tax") },
  ];
  const nature = kind.isATax ? "tax" : "charge";
  return (
    <InspectorSection title={t("forecast.charges.year.title")} meta={null}>
      <FieldGrid columns={FieldGridColumns.Two}>
        <PopUpField
          label={t("forecast.charges.year.month")}
          shown={kind.monthShown}
          items={monthsOfTheYear(months)}
          value={String(kind.month)}
          onChoose={(value) => {
            if (Number(value) !== kind.month && given.kind === "each_year") {
              writes.change({ kind: { ...given, month: Number(value) } });
            }
          }}
        />
        <PopUpField
          label={t("forecast.charges.year.nature")}
          shown={natures.find(({ value }) => value === nature)?.label ?? ""}
          items={natures}
          value={nature}
          onChoose={(value) => {
            if (value !== nature && given.kind === "each_year") {
              writes.change({ kind: { ...given, isATax: value === "tax" } });
            }
          }}
        />
      </FieldGrid>
    </InspectorSection>
  );
}

/**
 * "La part", its rate and its source; "Sur", every sale or those chosen, each sale of the forecast
 * then chosen or not from its own pop-up.
 */
function ShareParts({
  charge,
  kind,
  writes,
}: {
  readonly charge: ShownForecastCharge;
  readonly kind: ShareOfSalesShown;
  readonly writes: Writes;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, change } = writes;
  const named = kind.sales.map(({ id }) => id);
  const on = kind.onEverySale ? "every" : "named";
  const ons = [
    { value: "every", label: t("forecast.charges.share.every") },
    { value: "named", label: t("forecast.charges.share.named") },
  ];
  const takenOn = (sales: readonly string[]): void =>
    change({
      kind: {
        kind: "share_of_sales",
        rate: kind.rate,
        sales: { kind: "named", sales: [...sales] },
      },
    });
  const yes = t("forecast.charges.share.yes");
  const no = t("forecast.charges.share.no");
  return (
    <>
      <InspectorSection
        title={t("forecast.charges.share.title")}
        meta={t("forecast.charges.share.meta")}
      >
        <FieldGrid columns={FieldGridColumns.Two}>
          <FigureField
            label={t("forecast.charges.share.rate")}
            value={kind.rate}
            after="%"
            {...refusedOn(refusal, "rate")}
            onLeft={(typed) => change({ kind: { ...shareGiven(kind), rate: typed } })}
          />
          <SourceField
            source={charge.source}
            shown={charge.sourceShown}
            onChoose={(source) => change({ source })}
          />
        </FieldGrid>
        <VatField charge={charge} writes={writes} />
      </InspectorSection>
      <InspectorSection title={t("forecast.charges.share.on")} meta={null}>
        <FieldGrid columns={FieldGridColumns.Two}>
          <PopUpField
            label={t("forecast.charges.share.which")}
            shown={ons.find(({ value }) => value === on)?.label ?? ""}
            items={ons}
            value={on}
            onChoose={(value) => {
              if (value === on) {
                return;
              }
              if (value === "every") {
                change({
                  kind: { kind: "share_of_sales", rate: kind.rate, sales: { kind: "every" } },
                });
              } else {
                takenOn(kind.saleChoices.map(({ id }) => id));
              }
            }}
          />
        </FieldGrid>
        {kind.onEverySale ? null : (
          <div className="forecast-charge-sales">
            {kind.saleChoices.map((sale) => {
              const isTaken = named.includes(sale.id);
              return (
                <div key={sale.id} className="forecast-charge-sale">
                  <span className="forecast-charge-sale-name">{sale.name}</span>
                  <PopUpField
                    label={sale.name}
                    shown={isTaken ? yes : no}
                    items={[
                      { value: "yes", label: yes },
                      { value: "no", label: no },
                    ]}
                    value={isTaken ? "yes" : "no"}
                    onChoose={(value) => {
                      if ((value === "yes") !== isTaken) {
                        takenOn(
                          isTaken
                            ? named.filter((id) => id !== sale.id)
                            : kind.saleChoices
                                .map(({ id }) => id)
                                .filter((id) => id === sale.id || named.includes(id)),
                        );
                      }
                    }}
                  />
                </div>
              );
            })}
          </div>
        )}
        <RefusalSaid refusal={refusal} fields={["rate", "vatRate", "note", "name"]} />
      </InspectorSection>
    </>
  );
}

/** "Le montant" of the start, its source, and whether it is a charge of the first year. */
function StartParts({
  charge,
  kind,
  writes,
}: {
  readonly charge: ShownForecastCharge;
  readonly kind: StartShown;
  readonly writes: Writes;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, change } = writes;
  const counted = kind.isACharge ? "charge" : "cash";
  const counts = [
    { value: "cash", label: t("forecast.charges.start.cash") },
    { value: "charge", label: t("forecast.charges.start.charge") },
  ];
  return (
    <InspectorSection title={t("forecast.charges.amount.title")} meta={null}>
      <FieldGrid columns={FieldGridColumns.Two}>
        <FigureField
          label={t("forecast.charges.start.amount")}
          value={kind.amount}
          after="€"
          {...refusedOn(refusal, "amount")}
          onLeft={(typed) =>
            change({ kind: { kind: "start", amount: typed, isACharge: kind.isACharge } })
          }
        />
        <SourceField
          source={charge.source}
          shown={charge.sourceShown}
          onChoose={(source) => change({ source })}
        />
      </FieldGrid>
      <div className="forecast-charge-grid">
        <FieldGrid columns={FieldGridColumns.Two}>
          <PopUpField
            label={t("forecast.charges.start.counted")}
            shown={counts.find(({ value }) => value === counted)?.label ?? ""}
            items={counts}
            value={counted}
            onChoose={(value) => {
              if (value !== counted) {
                change({
                  kind: { kind: "start", amount: kind.amount, isACharge: value === "charge" },
                });
              }
            }}
          />
        </FieldGrid>
      </div>
      <VatField charge={charge} writes={writes} />
      <RefusalSaid refusal={refusal} fields={["amount", "vatRate", "note", "name"]} />
    </InspectorSection>
  );
}

/**
 * The inspector of the charge selected (CPT-27.28): its header and its menu, then by its kind its
 * amounts and their source, its dated changes, its month, its rate and its sales, or what the start
 * counts; at a venue subject to VAT its rate; then its note. Every figure and sentence is the
 * core's; a field is written once it is left, its refusal said on it.
 */
export function ChargeInspector({
  charge,
  badge,
  months,
  menu,
  onAnswered,
}: {
  readonly charge: ShownForecastCharge;
  readonly badge: RowBadge;
  readonly months: readonly CalendarMonth[];
  readonly menu: ReactNode;
  readonly onAnswered: ChargeAnswered;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, write } = useChargeWrite(onAnswered);
  const writes: Writes = {
    refusal,
    change: (change) => void write(() => desktopApi.changeForecastCharge(charge.id, change)),
    write: (asked) => void write(asked),
  };
  const { kind } = charge;
  // What the core holds of the charge: its fields start again from it once it changes.
  const held = JSON.stringify(kind);
  return (
    <>
      <ChargesHeader badge={badge} title={charge.name} subtitle={charge.subtitle} menu={menu} />
      {kind.kind === "each_month" || kind.kind === "each_year" ? (
        <InspectorSection
          title={t("forecast.charges.amount.title")}
          meta={
            kind.kind === "each_month"
              ? t("forecast.charges.amount.perMonth")
              : t("forecast.charges.amount.perYear")
          }
        >
          <EstimateFields
            key={`${held} ${charge.vatRate ?? ""}`}
            charge={charge}
            kind={kind}
            writes={writes}
          />
        </InspectorSection>
      ) : null}
      {kind.kind === "each_month" ? (
        <DatedChanges key={held} charge={charge} kind={kind} writes={writes} />
      ) : null}
      {kind.kind === "each_year" ? (
        <YearParts charge={charge} kind={kind} months={months} writes={writes} />
      ) : null}
      {kind.kind === "share_of_sales" ? (
        <ShareParts
          key={`${held} ${charge.vatRate ?? ""}`}
          charge={charge}
          kind={kind}
          writes={writes}
        />
      ) : null}
      {kind.kind === "start" ? (
        <StartParts
          key={`${held} ${charge.vatRate ?? ""}`}
          charge={charge}
          kind={kind}
          writes={writes}
        />
      ) : null}
      <NoteSection
        key={charge.note ?? ""}
        note={charge.note}
        {...refusedOn(refusal, "note")}
        onLeft={(note) => writes.change({ note })}
      />
    </>
  );
}
