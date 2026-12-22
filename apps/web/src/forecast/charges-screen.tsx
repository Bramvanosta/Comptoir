import {
  ColumnAlign,
  Content,
  Inspector,
  NameCell,
  Section,
  SectionHeader,
  Split,
  Table,
  type TableRow,
  TextCell,
} from "@comptoir/ui";
import { type ReactElement, type RefObject, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate, useSearchParams } from "react-router";
import type {
  ChargeRow,
  ChargesSection,
  ForecastChargeWritten,
  ScenarioTab,
  ShownCalendar,
  ShownForecast,
  ShownForecastCharge,
  ShownForecastCharges,
  ShownStaffMember,
  StaffMemberWritten,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { useReadAfterARemoval } from "../removal/pending-removal.tsx";
import { ForecastChargesParameter, Path } from "../routes/paths.ts";
import { type Added, type AddedTo, ChargeAdditionSheet } from "./charge-addition-sheet.tsx";
import { badgeOf, CHARGES_PARTS, ChargesPart } from "./charge-badge.ts";
import { ChargeInspector } from "./charge-inspector.tsx";
import { ChargeMenu } from "./charge-menu.tsx";
import { ForecastEntry, useForecastInTheSidebar } from "./forecast-entries.tsx";
import { ForecastToolbar } from "./forecast-toolbar.tsx";
import { StaffInspector, YouInspector } from "./people-inspector.tsx";
import { scenarioToRead, useScenarioChosen } from "./scenario-chosen.tsx";
import { useWritten } from "./written.ts";
import "./forecast.css";

/** The part of Charges its address opens on: `?partie=toi` opens "Toi" (CPT-27.10). */
const PART_PARAMETER = "partie";
const YOU_PARAMETER = "toi";

/** What Charges reads: the scenarios, then the charges, the calendar and the settings of one. */
type ChargesRead = {
  readonly scenarios: readonly ScenarioTab[];
  readonly scenario: string | null;
  readonly charges: ShownForecastCharges;
  readonly calendar: ShownCalendar;
  readonly forecast: ShownForecast;
};

/** The scenarios, then the charges, the calendar and the settings of the one chosen, or of the base. */
async function readTheCharges(chosen: string | null): Promise<ChargesRead> {
  const { scenarios } = await desktopApi.listScenarios();
  const scenario = scenarioToRead(chosen, scenarios);
  const [charges, calendar, forecast] = await Promise.all([
    desktopApi.listForecastCharges(scenario),
    desktopApi.readCalendar(scenario),
    desktopApi.readForecast(scenario),
  ]);
  return { scenarios, scenario, charges, calendar, forecast };
}

/** The row of a table, named apart from the others of the screen: a setting of "Toi" by what it is. */
function keyOf(row: ChargeRow): string {
  return row.id ?? `toi-${row.of}`;
}

/** What the inspector shows: a charge, a person, or "Toi", with the section of its row. */
type Selected = {
  readonly key: string;
  readonly part: ChargesPart;
  readonly row: ChargeRow;
};

/** Every row of the screen that opens in the inspector, in the order of the sections. */
function selectable(charges: ShownForecastCharges): Selected[] {
  return CHARGES_PARTS.flatMap((part) =>
    charges[part].rows
      .filter((row) => row.of !== "helper")
      .map((row) => ({ key: keyOf(row), part, row })),
  );
}

/** A row of a table as `Previsionnel-charges` writes it: its name, its range, its amount, its note. */
function rowOf(part: ChargesPart, row: ChargeRow): TableRow {
  return {
    id: keyOf(row),
    cells: [
      <NameCell
        key="name"
        badge={badgeOf(part, row.of)}
        title={row.title}
        subtitle={row.subtitle}
      />,
      <TextCell key="range" text={row.range ?? ""} isMuted />,
      <span key="value" className="forecast-charge-value" data-tone={row.valueTone}>
        {row.value}
      </span>,
      <TextCell key="note" text={row.note ?? ""} isMuted />,
    ],
  };
}

/** A section of Charges: its title and what it is, its table, and its "Ajouter". */
function ChargesTable({
  part,
  section,
  selected,
  onSelect,
  onAdd,
  sectionRef,
}: {
  readonly part: ChargesPart;
  readonly section: ChargesSection;
  readonly selected: string | undefined;
  readonly onSelect: (row: ChargeRow) => void;
  readonly onAdd?: () => void;
  readonly sectionRef?: RefObject<HTMLElement | null>;
}): ReactElement {
  const { t } = useTranslation();
  const rows = section.rows;
  return (
    <Section {...(sectionRef === undefined ? {} : { ref: sectionRef })}>
      <SectionHeader
        title={section.title}
        {...(section.subtitle === null ? {} : { meta: section.subtitle })}
      />
      <Table
        label={section.title}
        columns={[
          { label: t("forecast.charges.table.charge") },
          { label: t("forecast.charges.table.range"), align: ColumnAlign.End },
          { label: t("forecast.charges.table.kept"), align: ColumnAlign.End },
          { label: t("forecast.charges.table.note") },
        ]}
        rows={rows.map((row) => rowOf(part, row))}
        {...(selected === undefined ? {} : { selected })}
        onSelect={(id) => {
          const row = rows.find((shown) => keyOf(shown) === id);
          if (row !== undefined) {
            onSelect(row);
          }
        }}
        {...(onAdd === undefined
          ? {}
          : {
              add: {
                label:
                  part === ChargesPart.Staff
                    ? t("forecast.charges.add.member")
                    : t("forecast.charges.add.charge"),
                onAdd,
              },
            })}
      />
    </Section>
  );
}

/**
 * Charges, the fourth entry of Prévisionnel (CPT-27.28, `Previsionnel-charges`,
 * `Previsionnel-charges-personnel`): the toolbar and what the first year pays, start aside; the
 * charges of each month, of each year, "Toi", the staff, the shares of sales and the start, each a
 * table with its "Ajouter", the first charge selected; the inspector of the row selected, a helper
 * opening its gathering on Ventes. Every figure, tone and sentence is the core's, of the scenario
 * chosen; a write is the base's, and answers the charges and the inspector again.
 */
export function ForecastChargesScreen(): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const [parameters] = useSearchParams();
  const { scenario: chosen } = useScenarioChosen();
  useForecastInTheSidebar(ForecastEntry.Charges);
  const asked = useAskedListing(() => readTheCharges(chosen), { atOnce: chosen ?? "" });
  const list = useWritten(asked.listed?.charges);
  const charges = list.shown;
  const opensOnYou = parameters.get(PART_PARAMETER) === YOU_PARAMETER;
  const [selectedKey, setSelectedKey] = useState<string | undefined>(
    opensOnYou
      ? "toi-contributions"
      : (parameters.get(ForecastChargesParameter.Charge) ?? undefined),
  );
  const [addingTo, setAddingTo] = useState<AddedTo | undefined>(undefined);
  // Why a deletion did not go through, said over the tables.
  const [said, setSaid] = useState<string | undefined>(undefined);
  const youSection = useRef<HTMLElement>(null);
  const rows = charges === undefined ? [] : selectable(charges);
  const selected = rows.find(({ key }) => key === selectedKey) ?? rows[0];
  const scenario = asked.listed?.scenario ?? null;
  const chargeId = selected?.row.of === "charge" ? (selected.row.id ?? undefined) : undefined;
  const memberId = selected?.row.of === "staff_member" ? (selected.row.id ?? undefined) : undefined;
  const charge = useAskedListing(
    () =>
      chargeId === undefined
        ? Promise.resolve(undefined)
        : desktopApi.readForecastCharge(chargeId, scenario),
    { atOnce: `${chargeId ?? ""} ${scenario ?? ""}`, skip: chargeId === undefined },
  );
  const member = useAskedListing(
    () =>
      memberId === undefined
        ? Promise.resolve(undefined)
        : desktopApi.readStaffMember(memberId, scenario),
    { atOnce: `${memberId ?? ""} ${scenario ?? ""}`, skip: memberId === undefined },
  );
  const inspected = useWritten<ShownForecastCharge>(charge.listed);
  const shownCharge = inspected.shown?.id === chargeId ? inspected.shown : undefined;
  const person = useWritten<ShownStaffMember>(member.listed);
  const shownMember = person.shown?.id === memberId ? person.shown : undefined;

  // A charge or a person brought back from its banner, or its deletion closed, reads them again.
  useReadAfterARemoval(asked.readAgain);

  // Opened on "Toi", its section scrolls into view once it is drawn.
  const isOnYou = opensOnYou && charges !== undefined;
  useEffect(() => {
    if (isOnYou) {
      youSection.current?.scrollIntoView({ block: "start" });
    }
  }, [isOnYou]);

  // A row selected that the screen no longer has leaves the first one selected.
  useEffect(() => {
    if (
      charges !== undefined &&
      selectedKey !== undefined &&
      !selectable(charges).some(({ key }) => key === selectedKey)
    ) {
      setSelectedKey(undefined);
    }
  }, [charges, selectedKey]);

  /** What a write of a charge answered: the charges and the charge of the base, read again in a scenario. */
  function onCharge(written: ForecastChargeWritten): void {
    if (scenario !== null) {
      asked.readAgain();
      charge.readAgain();
      return;
    }
    list.keep(written.charges);
    inspected.keep(written.charge);
  }

  /** What a write of a person answered, as a charge's. */
  function onMember(written: StaffMemberWritten): void {
    if (scenario !== null) {
      asked.readAgain();
      member.readAgain();
      return;
    }
    list.keep(written.charges);
    person.keep(written.member);
  }

  /** A charge or a person added: listed and selected, as the core answered them. */
  function onAdded(added: Added): void {
    setAddingTo(undefined);
    if ("charge" in added) {
      setSelectedKey(added.charge.charge.id);
      onCharge(added.charge);
      return;
    }
    setSelectedKey(added.member.member.id);
    onMember(added.member);
  }

  /** A charge or a person deleted: those left, the first selected. */
  function onDeleted(left: ShownForecastCharges | undefined): void {
    setSelectedKey(undefined);
    if (left === undefined || scenario !== null) {
      asked.readAgain();
      return;
    }
    list.keep(left);
  }

  /** A row chosen: its inspector, or for a helper its gathering on Ventes. */
  function onSelect(row: ChargeRow): void {
    if (row.of === "helper") {
      if (row.id !== null) {
        void navigate(`${Path.ForecastSales}?vente=${row.id}`);
      }
      return;
    }
    setSelectedKey(keyOf(row));
  }

  const read = asked.listed;
  const toolbar = (
    <ForecastToolbar
      title={t("forecast.entries.charges")}
      {...(charges === undefined ? {} : { subtitle: charges.toolbarSubtitle })}
      {...(read === undefined ? {} : { scenarios: read.scenarios })}
    />
  );
  if (read === undefined || charges === undefined) {
    return (
      <>
        {toolbar}
        <Content>
          {asked.hasFailed ? (
            <ListingFailure message={t("forecast.charges.loadFailed")} onRetry={asked.readAgain} />
          ) : null}
        </Content>
      </>
    );
  }
  const months = read.calendar.months;
  const firstMonth = Number(months[0]?.month.slice(5) ?? "1");
  const table = (part: ChargesPart, isAdded: boolean): ReactElement => (
    <ChargesTable
      part={part}
      section={charges[part]}
      selected={selected?.part === part ? selected.key : undefined}
      onSelect={onSelect}
      {...(isAdded && part !== ChargesPart.You ? { onAdd: () => setAddingTo(part) } : {})}
      {...(part === ChargesPart.You ? { sectionRef: youSection } : {})}
    />
  );
  return (
    <>
      {toolbar}
      <Split>
        <Content>
          {said === undefined ? null : (
            <p className="forecast-sale-refusal" role="alert">
              {said}
            </p>
          )}
          {table(ChargesPart.EachMonth, true)}
          {table(ChargesPart.EachYear, true)}
          {table(ChargesPart.You, false)}
          {table(ChargesPart.Staff, true)}
          {table(ChargesPart.SharesOfSales, true)}
          {table(ChargesPart.Start, true)}
          <ChargeAdditionSheet
            part={addingTo}
            month={firstMonth}
            onOpenChange={(open) => {
              if (!open) {
                setAddingTo(undefined);
              }
            }}
            onAdded={onAdded}
          />
        </Content>
        <Inspector
          label={
            selected?.part === ChargesPart.You
              ? charges.you.title
              : (selected?.row.title ?? t("forecast.charges.inspector"))
          }
        >
          {selected !== undefined && shownCharge !== undefined ? (
            <ChargeInspector
              key={shownCharge.id}
              charge={shownCharge}
              badge={badgeOf(selected.part, selected.row.of)}
              months={months}
              menu={
                <ChargeMenu
                  named={{
                    id: shownCharge.id,
                    name: shownCharge.name,
                    rename: (name) => desktopApi.changeForecastCharge(shownCharge.id, { name }),
                    remove: () => desktopApi.deleteForecastCharge(shownCharge.id),
                    undo: { kind: "forecast_charge", id: shownCharge.id },
                    deletedSaid: t("forecast.charges.menu.deleted", { name: shownCharge.name }),
                  }}
                  onRenamed={onCharge}
                  onDeleted={onDeleted}
                  onSaid={setSaid}
                />
              }
              onAnswered={onCharge}
            />
          ) : null}
          {selected !== undefined && shownMember !== undefined ? (
            <StaffInspector
              key={shownMember.id}
              member={shownMember}
              badge={badgeOf(selected.part, selected.row.of)}
              months={months}
              menu={
                <ChargeMenu
                  named={{
                    id: shownMember.id,
                    name: shownMember.name,
                    description: shownMember.description,
                    rename: (name, description) =>
                      desktopApi.changeStaffMember(shownMember.id, { name, description }),
                    remove: () => desktopApi.deleteStaffMember(shownMember.id),
                    undo: { kind: "forecast_staff_member", id: shownMember.id },
                    deletedSaid: t("forecast.charges.menu.memberDeleted", {
                      name: shownMember.name,
                    }),
                  }}
                  onRenamed={onMember}
                  onDeleted={onDeleted}
                  onSaid={setSaid}
                />
              }
              onAnswered={onMember}
            />
          ) : null}
          {selected?.part === ChargesPart.You && read.forecast.state === "started" ? (
            <YouInspector
              forecast={read.forecast}
              you={charges.you}
              badge={badgeOf(ChargesPart.You, "contributions")}
              months={months}
              onAnswered={() => asked.readAgain()}
            />
          ) : null}
        </Inspector>
      </Split>
    </>
  );
}
