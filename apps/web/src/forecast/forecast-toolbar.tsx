import { Menu, ToolbarSeparator, TriggerLook } from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import type { ScenarioTab } from "../api/bindings.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { ExportSheet } from "./export-sheet.tsx";
import { scenarioToRead, useScenarioChosen } from "./scenario-chosen.tsx";

// The entry of the base in "Scénario": no scenario has it as its identifier, which is a UUID.
const THE_BASE = "base";

/**
 * "Scénario", Prune A's `PopUpButton` in the toolbar of every screen of Prévisionnel: the base,
 * then each scenario in the order it was created, the one read checked. A choice is kept for the
 * session, and every screen of the area reads it.
 */
function ScenarioPopUp({
  scenarios,
}: {
  readonly scenarios: readonly ScenarioTab[];
}): ReactElement {
  const { t } = useTranslation();
  const { scenario, choose } = useScenarioChosen();
  const read = scenarioToRead(scenario, scenarios);
  const base = t("forecast.toolbar.base");
  const shown = scenarios.find(({ id }) => id === read)?.name ?? base;
  return (
    <Menu
      trigger={{
        look: TriggerLook.PopUp,
        prefix: t("forecast.toolbar.scenario"),
        label: shown,
        name: t("forecast.toolbar.scenarioNamed", { scenario: shown }),
      }}
      items={[
        { value: THE_BASE, label: base, isChecked: read === null },
        ...scenarios.map(({ id, name }) => ({ value: id, label: name, isChecked: read === id })),
      ]}
      onChoose={(value) => choose(value === THE_BASE ? null : value)}
    />
  );
}

/**
 * The toolbar every screen of Prévisionnel shares (CPT-27.10): its title and its subtitle as the
 * core writes them, and once the scenarios are read "Scénario", then "Exporter" and its sheet
 * (CPT-27.15); "Relire" is the AI's, with milestone IA (gap G-27.10-1).
 */
export function ForecastToolbar({
  title,
  subtitle,
  scenarios,
}: {
  readonly title: string;
  readonly subtitle?: string;
  /** The scenarios beside the base; none while they are not read, or before the forecast starts. */
  readonly scenarios?: readonly ScenarioTab[];
}): ReactElement {
  return (
    <ScreenToolbar title={title} {...(subtitle === undefined ? {} : { subtitle })}>
      {scenarios === undefined ? null : (
        <>
          <ScenarioPopUp scenarios={scenarios} />
          <ToolbarSeparator />
          <ExportSheet />
        </>
      )}
    </ScreenToolbar>
  );
}
