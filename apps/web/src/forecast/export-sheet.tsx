import {
  Button,
  ButtonVariant,
  CheckIcon,
  DownloadIcon,
  Segmented,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
} from "@comptoir/ui";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  ForecastExportChoice,
  ForecastPartKey,
  ShownForecastExport,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import "../creation/creation.css";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { IncompleteCalloutShown, useWhatGivesTheMissing } from "./summary-parts.tsx";

/** The only format until the PDF dossier comes (CPT-27.16, gap G-27.15-2). */
const WORKBOOK = "workbook";

/**
 * A box to check and its label, a detail under it, as the mockup draws them two a line: a native
 * checkbox, drawn as Prune A's square, so that the keyboard and assistive technology know it.
 */
function Check({
  label,
  detail,
  isChecked,
  onChange,
}: {
  readonly label: string;
  readonly detail: string | null;
  readonly isChecked: boolean;
  readonly onChange: (isChecked: boolean) => void;
}): ReactElement {
  return (
    <label className="forecast-export-check">
      <span className="forecast-export-box">
        <input
          type="checkbox"
          checked={isChecked}
          onChange={(event) => onChange(event.currentTarget.checked)}
        />
        <CheckIcon />
      </span>
      <span className="ui-row-text" data-wrapped="">
        <b>{label}</b>
        {detail === null ? null : <small>{detail}</small>}
      </span>
    </label>
  );
}

/** A list of keys with `key` in it or not, in the order of `every`. */
function toggled<Key>(
  every: readonly Key[],
  chosen: readonly Key[],
  key: Key,
  isIn: boolean,
): Key[] {
  return every.filter((one) => (one === key ? isIn : chosen.includes(one)));
}

/**
 * The form of the sheet once what it offers is read: the format, what a cost missing leaves out
 * with what gives it, the parts and the scenarios to check, "Annuler" and "Exporter". "Exporter"
 * asks the core to write the workbook: the save dialog of the system, then the dialog that says it
 * is done, as "Exporter les données"; written, the sheet closes, cancelled it stays.
 */
function ExportForm({
  shown,
  onClose,
}: {
  readonly shown: ShownForecastExport;
  readonly onClose: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const onMissing = useWhatGivesTheMissing();
  const everyPart = shown.parts.map(({ key }) => key);
  const everyScenario = shown.scenarios.map(({ id }) => id);
  const [parts, setParts] = useState<ForecastPartKey[]>(
    shown.parts.filter(({ checked }) => checked).map(({ key }) => key),
  );
  const [scenarios, setScenarios] = useState<(string | null)[]>(
    shown.scenarios.filter(({ checked }) => checked).map(({ id }) => id),
  );
  const [isExporting, setIsExporting] = useState(false);
  const [hasFailed, setHasFailed] = useState(false);

  function exportTheWorkbook(): void {
    const choice: ForecastExportChoice = { parts, scenarios };
    setIsExporting(true);
    setHasFailed(false);
    desktopApi
      .exportForecastWorkbook(choice)
      .then((exported) => {
        setIsExporting(false);
        if (exported.outcome === "written") {
          onClose();
        }
      })
      .catch(() => {
        setIsExporting(false);
        setHasFailed(true);
      });
  }

  return (
    <>
      <SheetPart>
        <Segmented
          label={t("forecast.export.format")}
          options={[{ value: WORKBOOK, label: t("forecast.export.workbook") }]}
          value={WORKBOOK}
        />
      </SheetPart>
      {shown.incomplete === null ? null : (
        <SheetPart>
          <IncompleteCalloutShown callout={shown.incomplete} onMissing={onMissing} />
        </SheetPart>
      )}
      <SheetPart label={t("forecast.export.parts")} isDivided>
        <div className="forecast-export-checks">
          {shown.parts.map((part) => (
            <Check
              key={part.key}
              label={part.label}
              detail={part.detail}
              isChecked={parts.includes(part.key)}
              onChange={(isIn) => setParts(toggled(everyPart, parts, part.key, isIn))}
            />
          ))}
        </div>
      </SheetPart>
      <SheetPart label={t("forecast.export.scenarios")} isDivided>
        <div className="forecast-export-checks">
          {shown.scenarios.map((scenario) => (
            <Check
              key={scenario.id ?? ""}
              label={scenario.name}
              detail={null}
              isChecked={scenarios.includes(scenario.id)}
              onChange={(isIn) =>
                setScenarios(toggled(everyScenario, scenarios, scenario.id, isIn))
              }
            />
          ))}
        </div>
      </SheetPart>
      {hasFailed ? (
        <SheetPart>
          <p className="creation-form-refusal" role="alert">
            {t("forecast.export.failed")}
          </p>
        </SheetPart>
      ) : null}
      <SheetActions>
        <Button onClick={onClose}>{t("forecast.export.cancel")}</Button>
        <Button
          variant={ButtonVariant.Primary}
          busy={isExporting ? t("forecast.export.exporting") : undefined}
          disabled={parts.length === 0}
          onClick={exportTheWorkbook}
        >
          {t("forecast.export.export")}
        </Button>
      </SheetActions>
    </>
  );
}

/** What the sheet shows: the form once what it offers is read, or why it could not be. */
function ExportContent({ onClose }: { readonly onClose: () => void }): ReactElement | null {
  const { t } = useTranslation();
  const asked = useAskedListing(() => desktopApi.readForecastExport(), { atOnce: "" });
  if (asked.listed === undefined) {
    return asked.hasFailed ? (
      <SheetPart>
        <ListingFailure message={t("forecast.export.loadFailed")} onRetry={asked.readAgain} />
      </SheetPart>
    ) : null;
  }
  return <ExportForm shown={asked.listed} onClose={onClose} />;
}

/**
 * "Exporter", the last button of the toolbar of Prévisionnel, and the sheet "Exporter le
 * prévisionnel" it opens (`Previsionnel-export`, CPT-27.15): the workbook for the accountant, one
 * sheet a part, the parts and the scenarios checked as the core offers them.
 */
export function ExportSheet(): ReactElement {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  return (
    <Sheet
      trigger={{ label: t("forecast.export.open"), icon: DownloadIcon }}
      title={t("forecast.export.title")}
      text={t("forecast.export.text")}
      width={SheetWidth.Export}
      open={isOpen}
      onOpenChange={setIsOpen}
    >
      {isOpen ? <ExportContent onClose={() => setIsOpen(false)} /> : null}
    </Sheet>
  );
}
