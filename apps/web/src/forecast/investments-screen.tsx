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
import { type ReactElement, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  InvestmentRow,
  InvestmentWritten,
  ScenarioTab,
  ShownInvestment,
  ShownInvestments,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { useReadAfterARemoval } from "../removal/pending-removal.tsx";
import { ChargeMenu } from "./charge-menu.tsx";
import { ForecastEntry, useForecastInTheSidebar } from "./forecast-entries.tsx";
import { ForecastToolbar } from "./forecast-toolbar.tsx";
import { InvestmentAdditionSheet } from "./investment-addition-sheet.tsx";
import { badgeOfACategory } from "./investment-badge.ts";
import { categoriesOf, InvestmentInspector } from "./investment-inspector.tsx";
import { scenarioToRead, useScenarioChosen } from "./scenario-chosen.tsx";
import { useWritten } from "./written.ts";
import "./forecast.css";

/** What Investissements reads: the scenarios, then the investments of one. */
type InvestmentsRead = {
  readonly scenarios: readonly ScenarioTab[];
  readonly scenario: string | null;
  readonly investments: ShownInvestments;
};

/** The scenarios, then the investments of the one chosen, or of the base. */
async function readTheInvestments(chosen: string | null): Promise<InvestmentsRead> {
  const { scenarios } = await desktopApi.listScenarios();
  const scenario = scenarioToRead(chosen, scenarios);
  const investments = await desktopApi.listInvestments(scenario);
  return { scenarios, scenario, investments };
}

/**
 * A row as `Previsionnel-investissements` writes it: the badge of its category, its name, its
 * category and its source, its range, the amount kept in its tone, its depreciation.
 */
function rowOf(row: InvestmentRow): TableRow {
  return {
    id: row.id,
    cells: [
      <NameCell
        key="name"
        badge={badgeOfACategory(row.category)}
        title={row.title}
        subtitle={row.subtitle}
      />,
      <TextCell key="range" text={row.range ?? ""} isMuted />,
      <span key="value" className="forecast-charge-value" data-tone={row.valueTone}>
        {row.value}
      </span>,
      <TextCell key="depreciation" text={row.depreciationShown} isMuted />,
    ],
  };
}

/**
 * Investissements, the fifth entry of Prévisionnel (CPT-27.13, `Previsionnel-investissements`):
 * the toolbar and the amounts kept between their range; "Ce que tu achètes", a row per investment
 * by category with "Ajouter un investissement", the first selected; the inspector of the one
 * selected. Every figure, tone and sentence is the core's, of the scenario chosen; a write is the
 * base's, and answers the investments and the investment again.
 */
export function ForecastInvestmentsScreen(): ReactElement {
  const { t } = useTranslation();
  const { scenario: chosen } = useScenarioChosen();
  useForecastInTheSidebar(ForecastEntry.Investments);
  const asked = useAskedListing(() => readTheInvestments(chosen), { atOnce: chosen ?? "" });
  const list = useWritten(asked.listed?.investments);
  const investments = list.shown;
  const [selectedId, setSelectedId] = useState<string | undefined>(undefined);
  const [isAdding, setIsAdding] = useState(false);
  // Why a deletion did not go through, said over the table.
  const [said, setSaid] = useState<string | undefined>(undefined);
  const rows = investments?.rows ?? [];
  const selected = rows.find(({ id }) => id === selectedId) ?? rows[0];
  const scenario = asked.listed?.scenario ?? null;
  const selectedOf = selected?.id;
  const investment = useAskedListing(
    () =>
      selectedOf === undefined
        ? Promise.resolve(undefined)
        : desktopApi.readInvestment(selectedOf, scenario),
    { atOnce: `${selectedOf ?? ""} ${scenario ?? ""}`, skip: selectedOf === undefined },
  );
  const inspected = useWritten<ShownInvestment>(investment.listed);
  const shown = inspected.shown?.id === selectedOf ? inspected.shown : undefined;

  // An investment brought back from its banner, or its deletion closed, reads them again.
  useReadAfterARemoval(asked.readAgain);

  // An investment selected that the screen no longer has leaves the first one selected.
  useEffect(() => {
    if (
      investments !== undefined &&
      selectedId !== undefined &&
      !investments.rows.some(({ id }) => id === selectedId)
    ) {
      setSelectedId(undefined);
    }
  }, [investments, selectedId]);

  /** What a write answered: the investments and the investment of the base, read again in a scenario. */
  function onInvestment(written: InvestmentWritten): void {
    if (scenario !== null) {
      asked.readAgain();
      investment.readAgain();
      return;
    }
    list.keep(written.investments);
    inspected.keep(written.investment);
  }

  /** An investment deleted: those left, the first selected. */
  function onDeleted(left: ShownInvestments | undefined): void {
    setSelectedId(undefined);
    if (left === undefined || scenario !== null) {
      asked.readAgain();
      return;
    }
    list.keep(left);
  }

  const read = asked.listed;
  const toolbar = (
    <ForecastToolbar
      title={t("forecast.entries.investments")}
      {...(investments === undefined ? {} : { subtitle: investments.toolbarSubtitle })}
      {...(read === undefined ? {} : { scenarios: read.scenarios })}
    />
  );
  if (read === undefined || investments === undefined) {
    return (
      <>
        {toolbar}
        <Content>
          {asked.hasFailed ? (
            <ListingFailure
              message={t("forecast.investments.loadFailed")}
              onRetry={asked.readAgain}
            />
          ) : null}
        </Content>
      </>
    );
  }
  const categories = categoriesOf(investments.rows);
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
          <Section>
            <SectionHeader title={investments.title} meta={investments.subtitle} />
            <Table
              label={investments.title}
              columns={[
                { label: t("forecast.investments.table.item") },
                { label: t("forecast.investments.table.range"), align: ColumnAlign.End },
                { label: t("forecast.investments.table.kept"), align: ColumnAlign.End },
                { label: t("forecast.investments.table.depreciation"), align: ColumnAlign.End },
              ]}
              rows={investments.rows.map(rowOf)}
              {...(selected === undefined ? {} : { selected: selected.id })}
              onSelect={setSelectedId}
              add={{ label: t("forecast.investments.add"), onAdd: () => setIsAdding(true) }}
            />
          </Section>
          <InvestmentAdditionSheet
            isOpen={isAdding}
            categories={categories}
            category={selected?.category ?? categories[0] ?? ""}
            onOpenChange={setIsAdding}
            onAdded={(added) => {
              setIsAdding(false);
              setSelectedId(added.investment.id);
              onInvestment(added);
            }}
          />
        </Content>
        <Inspector label={selected?.title ?? t("forecast.investments.inspector")}>
          {selected !== undefined && shown !== undefined ? (
            <InvestmentInspector
              key={shown.id}
              investment={shown}
              badge={badgeOfACategory(shown.category)}
              categories={categories}
              menu={
                <ChargeMenu<InvestmentWritten, ShownInvestments>
                  named={{
                    id: shown.id,
                    name: shown.name,
                    rename: (name) => desktopApi.changeInvestment(shown.id, { name }),
                    remove: () => desktopApi.deleteInvestment(shown.id),
                    undo: { kind: "forecast_investment", id: shown.id },
                    deletedSaid: t("forecast.investments.deleted", { name: shown.name }),
                  }}
                  onRenamed={onInvestment}
                  onDeleted={onDeleted}
                  onSaid={setSaid}
                />
              }
              onAnswered={onInvestment}
            />
          ) : null}
        </Inspector>
      </Split>
    </>
  );
}
