import {
  Change,
  ChangeTone,
  ColumnAlign,
  Content,
  Figure,
  IconButton,
  Inspector,
  Line,
  Lines,
  List,
  ListAddRow,
  ListRow,
  Rate,
  RateTone,
  RowTone,
  Section,
  SectionHeader,
  Segmented,
  Split,
  Table,
  ToolbarSeparator,
  Trash2Icon,
} from "@comptoir/ui";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import { useLocation } from "react-router";
import type {
  FigureTone,
  ScenarioChangeRow,
  ScenarioInspector,
  ShownBaseScenario,
  ShownScenario,
  ShownScenarios,
} from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { usePendingRemovals, useReadAfterARemoval } from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { ChargeMenu } from "./charge-menu.tsx";
import { figureRow } from "./figure-rows.tsx";
import { ForecastEntry, useForecastInTheSidebar } from "./forecast-entries.tsx";
import { badgeOfAChange } from "./scenario-badge.ts";
import { ScenarioChangeSheet } from "./scenario-change-sheet.tsx";
import { scenarioToRead, useScenarioChosen } from "./scenario-chosen.tsx";
import { ScenarioCreationSheet } from "./scenario-creation-sheet.tsx";
import { InspectorSection } from "./summary-parts.tsx";
import { useWritten } from "./written.ts";
import "./forecast.css";

// The way of the base in the segmented control: no scenario has it as its identifier, a UUID.
const THE_BASE = "base";

/** What Scénarios reads: the base chosen, or a scenario with its comparison. */
type ScenariosRead =
  | { readonly kind: "base"; readonly base: ShownBaseScenario }
  | { readonly kind: "scenario"; readonly scenario: ShownScenario };

/** The scenarios, then the base or the scenario chosen while the forecast still has it. */
async function readTheScenarios(chosen: string | null): Promise<ScenariosRead> {
  const { scenarios } = await desktopApi.listScenarios();
  const read = scenarioToRead(chosen, scenarios);
  return read === null
    ? { kind: "base", base: await desktopApi.readBaseScenario() }
    : { kind: "scenario", scenario: await desktopApi.readScenario(read) };
}

/** A tone of the core as a change says it: neither good nor bad is plain. */
function changeToneOf(tone: FigureTone): ChangeTone {
  switch (tone) {
    case "good":
      return ChangeTone.Good;
    case "bad":
      return ChangeTone.Bad;
    default:
      return ChangeTone.Plain;
  }
}

/** A tone of the core as a rate says it. */
const RATE_TONE: Readonly<Record<FigureTone, RateTone>> = {
  plain: RateTone.Plain,
  good: RateTone.Good,
  warn: RateTone.Warn,
  bad: RateTone.Bad,
  muted: RateTone.Plain,
};

/** A tone of the core as a line says it. */
const ROW_TONE: Readonly<Record<FigureTone, RowTone>> = {
  plain: RowTone.Plain,
  good: RowTone.Good,
  warn: RowTone.Warn,
  bad: RowTone.Bad,
  muted: RowTone.Muted,
};

/**
 * The inspector of `Previsionnel-scenario`: "Ce qui te reste" "par mois, prudent", its figure and
 * how far it is from the aim; "La trésorerie" "prudent", its lowest point and what it says.
 */
function ScenarioInspectorShown({
  inspector,
}: {
  readonly inspector: ScenarioInspector;
}): ReactElement {
  const { left, cash } = inspector;
  return (
    <>
      <InspectorSection title={left.title} meta={left.subtitle}>
        <Figure value={left.value} />
        {left.againstTheAim === null ? null : (
          <div className="forecast-aim">
            <Rate tone={RATE_TONE[left.againstTheAim.tone]}>{left.againstTheAim.said}</Rate>
          </div>
        )}
      </InspectorSection>
      <InspectorSection title={cash.title} meta={cash.subtitle}>
        <Lines>
          <Line
            label={cash.lowest.label}
            value={cash.lowest.value}
            valueTone={ROW_TONE[cash.lowest.tone]}
          />
        </Lines>
        <p className="forecast-isec-text">{cash.text}</p>
      </InspectorSection>
    </>
  );
}

/**
 * A change of "Ce qui change", as `Previsionnel-scenario` draws it: the badge of what it is about,
 * its title and what it sets, its value in the base struck through then the one it sets in its
 * tone, and its trash button.
 */
function ChangeRowShown({
  row,
  onRemove,
}: {
  readonly row: ScenarioChangeRow;
  readonly onRemove: () => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <ListRow badge={badgeOfAChange(row.of, row.way)} title={row.title} subtitle={row.subtitle}>
      <Change
        {...(row.before === null ? {} : { before: row.before })}
        after={row.after}
        tone={changeToneOf(row.tone)}
      />
      <IconButton
        icon={Trash2Icon}
        label={t("forecast.scenarios.removeChange", { title: row.title })}
        onClick={onRemove}
      />
    </ListRow>
  );
}

/**
 * Scénarios, the last entry of Prévisionnel (CPT-27.14, `Previsionnel-scenario`): the toolbar, the
 * base and each scenario in a segmented control, the menu of the scenario chosen and "Nouveau
 * scénario"; "Ce qui change", each change with its trash button and "Ajouter un changement", or the
 * sentence of the base; "Comparé à la base" on the first year; the inspector. Every figure, tone and
 * sentence is the core's. The scenario chosen here is the one every screen of the area reads.
 */
export function ForecastScenariosScreen(): ReactElement {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const { scenario: chosen, choose } = useScenarioChosen();
  useForecastInTheSidebar(ForecastEntry.Scenarios);
  const asked = useAskedListing(() => readTheScenarios(chosen), { atOnce: chosen ?? "" });
  const written = useWritten<ScenariosRead>(asked.listed);
  const { isHidden, removeLater } = usePendingRemovals();
  const [isCreating, setIsCreating] = useState(false);
  const [isAdding, setIsAdding] = useState(false);
  // Why a deletion or a removal did not go through, said over "Ce qui change".
  const [said, setSaid] = useState<string | undefined>(undefined);

  // A change or a scenario brought back from its banner, or its removal closed, reads them again.
  useReadAfterARemoval(asked.readAgain);

  const read = written.shown;
  const shown: ShownScenarios | undefined =
    read === undefined
      ? undefined
      : read.kind === "base"
        ? read.base.scenarios
        : read.scenario.scenarios;

  /** A scenario as a write answered it, chosen. */
  function keep(scenario: ShownScenario): void {
    written.keep({ kind: "scenario", scenario });
  }

  /** Removes a change at once, behind the banner whose "Annuler" brings it back. */
  async function remove(scenario: ShownScenario, row: ScenarioChangeRow): Promise<void> {
    setSaid(undefined);
    const removed = await sent(() =>
      answerOrError(desktopApi.removeScenarioChange(scenario.id, row.id)),
    );
    if ("data" in removed) {
      removeLater({
        id: row.id,
        message: t("forecast.scenarios.changeRemoved", { title: row.title }),
        page: pathname,
        // The removal was written as the button sent it: the banner has nothing more to send.
        send: () => Promise.resolve(undefined),
        undo: () => undoneOrSaid(t, { kind: "forecast_scenario_change", id: row.id }),
      });
      keep(removed.data);
      return;
    }
    const why =
      "isUnreachable" in removed
        ? t("forecast.charges.refused.unreachable")
        : t("forecast.sales.menu.failed");
    setSaid(t("forecast.scenarios.changeNotRemoved", { title: row.title, why }));
  }

  const toolbar = (
    <ScreenToolbar
      title={shown?.toolbar.title ?? t("forecast.entries.scenarios")}
      {...(shown === undefined ? {} : { subtitle: shown.toolbar.subtitle })}
    >
      {shown === undefined ? null : (
        <Segmented
          label={t("forecast.toolbar.scenario")}
          options={[
            { value: THE_BASE, label: t("forecast.toolbar.base") },
            ...shown.scenarios.map(({ id, name }) => ({ value: id, label: name })),
          ]}
          value={read?.kind === "scenario" ? read.scenario.id : THE_BASE}
          onValueChange={(value) => choose(value === THE_BASE ? null : value)}
        />
      )}
      {read?.kind === "scenario" ? (
        <ChargeMenu<ShownScenario, ShownScenarios>
          named={{
            id: read.scenario.id,
            name: read.scenario.name,
            rename: (name) => desktopApi.renameScenario(read.scenario.id, name),
            remove: () => desktopApi.deleteScenario(read.scenario.id),
            undo: { kind: "forecast_scenario", id: read.scenario.id },
            deletedSaid: t("forecast.scenarios.deleted", { name: read.scenario.name }),
          }}
          onRenamed={keep}
          onDeleted={() => asked.readAgain()}
          onSaid={setSaid}
        />
      ) : null}
      {shown === undefined ? null : <ToolbarSeparator />}
      <ScenarioCreationSheet
        isOpen={isCreating}
        onOpenChange={setIsCreating}
        onCreated={(created) => {
          keep(created);
          choose(created.id);
        }}
      />
    </ScreenToolbar>
  );
  if (read === undefined) {
    return (
      <>
        {toolbar}
        <Content>
          {asked.hasFailed ? (
            <ListingFailure
              message={t("forecast.scenarios.loadFailed")}
              onRetry={asked.readAgain}
            />
          ) : null}
        </Content>
      </>
    );
  }
  const scenario = read.kind === "scenario" ? read.scenario : undefined;
  const changes = read.kind === "base" ? read.base.changes : read.scenario.changes;
  const inspector = read.kind === "base" ? read.base.inspector : read.scenario.inspector;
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
            <SectionHeader title={changes.title} meta={changes.subtitle} />
            {scenario === undefined ? (
              <p className="forecast-scenario-base">
                {read.kind === "base" ? read.base.said : null}
              </p>
            ) : (
              <List label={changes.title}>
                {changes.rows
                  .filter(({ id }) => !isHidden(id))
                  .map((row) => (
                    <ChangeRowShown
                      key={row.id}
                      row={row}
                      onRemove={() => void remove(scenario, row)}
                    />
                  ))}
                <ListAddRow onAdd={() => setIsAdding(true)}>
                  {t("forecast.scenarios.addChange")}
                </ListAddRow>
              </List>
            )}
          </Section>
          {scenario === undefined ? null : (
            <Section>
              <SectionHeader
                title={scenario.comparison.title}
                meta={scenario.comparison.subtitle}
              />
              <div className="forecast-scenario-comparison">
                <Table
                  label={scenario.comparison.title}
                  columns={[
                    { label: scenario.comparison.head },
                    ...scenario.comparison.columns.map((label) => ({
                      label,
                      align: ColumnAlign.End,
                    })),
                  ]}
                  rows={scenario.comparison.rows.map(figureRow)}
                />
              </div>
            </Section>
          )}
          {scenario === undefined ? null : (
            <ScenarioChangeSheet
              scenarioId={scenario.id}
              isOpen={isAdding}
              onOpenChange={setIsAdding}
              onAdded={keep}
            />
          )}
        </Content>
        <Inspector label={scenario?.name ?? t("forecast.toolbar.base")} isFocusable>
          <ScenarioInspectorShown inspector={inspector} />
        </Inspector>
      </Split>
    </>
  );
}
