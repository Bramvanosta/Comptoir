import {
  Button,
  ButtonVariant,
  CheckIcon,
  DownloadIcon,
  Field,
  Segmented,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
  Text,
  TextSize,
  TextTone,
} from "@comptoir/ui";
import { type ReactElement, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  ForecastChangeGiven,
  ForecastExportChoice,
  ForecastExported,
  ForecastPageKey,
  ForecastPartKey,
  ShownForecastExport,
  ShownVenue,
  VenueChange,
} from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import "../creation/creation.css";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { refusalOf } from "../settings/venue-fields.tsx";
import { VenueLogo } from "../settings/venue-logo.tsx";
import { IncompleteCalloutShown, useWhatGivesTheMissing } from "./summary-parts.tsx";

/** The two formats of the export: the workbook for the accountant, the dossier for the bank. */
const Format = { Workbook: "workbook", Dossier: "dossier" } as const;
type Format = (typeof Format)[keyof typeof Format];

/** What the sheet reads: what it offers, and the venue whose logo and colour head the dossier. */
type ExportRead = { readonly shown: ShownForecastExport; readonly venue: ShownVenue };

/** What the dossier says of the project beside its presentation, in the order of the sheet. */
const FACTS = ["activity", "place", "opening", "status"] as const;
type Fact = (typeof FACTS)[number];

/** A text of the project: its presentation or one of its four facts. */
type ProjectText = "presentation" | Fact;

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
      <span className="ui-row-text">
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
 * Sends the change of a text of the project once at a time, in the order typed, so that what is
 * left last is what the forecast keeps; `settled` answers once every change sent is answered, which
 * "Exporter" waits for, so that the dossier writes what was typed.
 */
function useProjectWrites(): {
  readonly refused: ProjectText | undefined;
  readonly send: (field: ProjectText, text: string) => void;
  readonly settled: () => Promise<void>;
} {
  const [refused, setRefused] = useState<ProjectText | undefined>(undefined);
  const queue = useRef<Promise<void>>(Promise.resolve());
  function send(field: ProjectText, text: string): void {
    const given: ForecastChangeGiven = { [field]: text };
    queue.current = queue.current.then(async () => {
      const done = await sent(() => answerOrError(desktopApi.changeForecast(given)));
      setRefused("data" in done ? undefined : field);
    });
  }
  return { refused, send, settled: () => queue.current };
}

/**
 * A text of the project as typed, sent once left when it differs from what the forecast keeps,
 * which is from then on what it is compared with.
 */
function useProjectText(
  kept: string | null,
  send: (text: string) => void,
): { readonly text: string; readonly type: (text: string) => void; readonly leave: () => void } {
  const [text, setText] = useState(kept ?? "");
  const sentLast = useRef((kept ?? "").trim());
  return {
    text,
    type: setText,
    leave: () => {
      if (text.trim() !== sentLast.current) {
        sentLast.current = text.trim();
        send(text);
      }
    },
  };
}

/**
 * "Ta présentation" (`Previsionnel-export-pdf`): the text that page 2 of the dossier takes, then the
 * four facts it sets beside it, a label and a field a line, each kept once left (gap G-27.16-2).
 * Empty, the activity and the opening say what the dossier writes without them.
 */
function PresentationPart({
  shown,
  send,
  refused,
}: {
  readonly shown: ShownForecastExport["project"];
  readonly send: (field: ProjectText, text: string) => void;
  readonly refused: ProjectText | undefined;
}): ReactElement {
  const { t } = useTranslation();
  const presentation = useProjectText(shown.presentation, (text) => send("presentation", text));
  const facts: Record<Fact, ReturnType<typeof useProjectText>> = {
    activity: useProjectText(shown.activity, (text) => send("activity", text)),
    place: useProjectText(shown.place, (text) => send("place", text)),
    opening: useProjectText(shown.opening, (text) => send("opening", text)),
    status: useProjectText(shown.status, (text) => send("status", text)),
  };
  const placeholders: Record<Fact, string> = {
    activity: shown.activityByDefault,
    place: t("forecast.export.placeHint"),
    opening: shown.openingByDefault ?? "",
    status: t("forecast.export.statusHint"),
  };
  const notKept = (field: ProjectText): { error?: string } =>
    refused === field ? { error: t("forecast.export.notKept") } : {};
  return (
    <SheetPart label={t("forecast.export.presentation")} isDivided>
      <div className="forecast-export-presentation">
        <Field
          label={t("forecast.export.presentation")}
          isLabelHidden
          isMultiline
          placeholder={t("forecast.export.presentationHint")}
          value={presentation.text}
          onValueChange={presentation.type}
          onBlur={presentation.leave}
          {...notKept("presentation")}
        />
      </div>
      <div className="forecast-export-said">
        <Text tone={TextTone.Muted} size={TextSize.Small}>
          {t("forecast.export.presentationSaid")}
        </Text>
      </div>
      <div className="forecast-export-facts">
        {FACTS.map((fact) => (
          <div key={fact} className="forecast-export-fact" data-fact={fact}>
            <span aria-hidden>{t(`forecast.export.facts.${fact}`)}</span>
            <Field
              label={t(`forecast.export.facts.${fact}`)}
              isLabelHidden
              placeholder={placeholders[fact]}
              value={facts[fact].text}
              onValueChange={facts[fact].type}
              onBlur={facts[fact].leave}
              {...notKept(fact)}
            />
          </div>
        ))}
      </div>
    </SheetPart>
  );
}

/**
 * The form of the sheet once what it offers is read: the format; what a cost missing leaves out
 * with what gives it; for the workbook the parts and the scenarios to check, for the dossier its
 * head, its presentation and its pages; "Annuler" and "Exporter". The scenarios checked are one
 * choice for both. "Exporter" asks the core to write the file chosen: the save dialog of the
 * system, then the dialog that says it is done, as "Exporter les données"; written, the sheet
 * closes, cancelled it stays.
 */
function ExportForm({
  read,
  format,
  onFormat,
  onClose,
}: {
  readonly read: ExportRead;
  readonly format: Format;
  readonly onFormat: (format: Format) => void;
  readonly onClose: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const { shown } = read;
  const onMissing = useWhatGivesTheMissing();
  const [venue, setVenue] = useState(read.venue);
  const everyPart = shown.parts.map(({ key }) => key);
  const everyPage = shown.pages.map(({ key }) => key);
  const everyScenario = shown.scenarios.map(({ id }) => id);
  const [parts, setParts] = useState<ForecastPartKey[]>(
    shown.parts.filter(({ checked }) => checked).map(({ key }) => key),
  );
  const [pages, setPages] = useState<ForecastPageKey[]>(
    shown.pages.filter(({ checked }) => checked).map(({ key }) => key),
  );
  const [scenarios, setScenarios] = useState<(string | null)[]>(
    shown.scenarios.filter(({ checked }) => checked).map(({ id }) => id),
  );
  const [isExporting, setIsExporting] = useState(false);
  const [hasFailed, setHasFailed] = useState(false);
  const project = useProjectWrites();
  const isDossier = format === Format.Dossier;
  const incomplete = isDossier ? shown.incompleteInTheDossier : shown.incomplete;

  async function changeTheVenue(change: VenueChange): Promise<string | undefined> {
    const changed = await sent(() => answerOrError(desktopApi.changeVenue(change)));
    if ("data" in changed) {
      setVenue(changed.data);
      return undefined;
    }
    return refusalOf(t, changed);
  }

  async function exportTheFile(): Promise<void> {
    setIsExporting(true);
    setHasFailed(false);
    try {
      let exported: ForecastExported;
      if (isDossier) {
        await project.settled();
        exported = await desktopApi.exportForecastDossier({ pages, scenarios });
      } else {
        const choice: ForecastExportChoice = { parts, scenarios };
        exported = await desktopApi.exportForecastWorkbook(choice);
      }
      setIsExporting(false);
      if (exported.outcome === "written") {
        onClose();
      }
    } catch {
      setIsExporting(false);
      setHasFailed(true);
    }
  }

  return (
    <>
      <SheetPart>
        <Segmented
          label={t("forecast.export.format")}
          options={[
            { value: Format.Workbook, label: t("forecast.export.workbook") },
            { value: Format.Dossier, label: t("forecast.export.dossier") },
          ]}
          value={format}
          onValueChange={(chosen) =>
            onFormat(chosen === Format.Dossier ? Format.Dossier : Format.Workbook)
          }
        />
      </SheetPart>
      {incomplete === null ? null : (
        <SheetPart>
          <IncompleteCalloutShown callout={incomplete} onMissing={onMissing} />
        </SheetPart>
      )}
      {isDossier ? (
        <>
          <SheetPart label={t("forecast.export.head")} isDivided>
            <VenueLogo
              venue={venue}
              named={{
                name: venue.name ?? t("forecast.export.venueWithoutName"),
                said: t("forecast.export.headSaid"),
              }}
              onChange={changeTheVenue}
            />
          </SheetPart>
          <PresentationPart shown={shown.project} send={project.send} refused={project.refused} />
          <SheetPart label={t("forecast.export.pages")} isDivided>
            <div className="forecast-export-checks">
              {shown.pages.map((page) => (
                <Check
                  key={page.key}
                  label={page.label}
                  detail={page.detail}
                  isChecked={pages.includes(page.key)}
                  onChange={(isIn) => setPages(toggled(everyPage, pages, page.key, isIn))}
                />
              ))}
            </div>
          </SheetPart>
        </>
      ) : (
        <>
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
        </>
      )}
      {hasFailed ? (
        <SheetPart>
          <p className="creation-form-refusal" role="alert">
            {t(isDossier ? "forecast.export.dossierFailed" : "forecast.export.failed")}
          </p>
        </SheetPart>
      ) : null}
      <SheetActions>
        <Button onClick={onClose}>{t("forecast.export.cancel")}</Button>
        <Button
          variant={ButtonVariant.Primary}
          busy={isExporting ? t("forecast.export.exporting") : undefined}
          disabled={(isDossier ? pages : parts).length === 0}
          onClick={() => void exportTheFile()}
        >
          {t("forecast.export.export")}
        </Button>
      </SheetActions>
    </>
  );
}

/** What the sheet offers, then the venue whose logo and colour head the dossier. */
async function readTheExport(): Promise<ExportRead> {
  const shown = await desktopApi.readForecastExport();
  const venue = await desktopApi.readVenue();
  return { shown, venue };
}

/** What the sheet shows: the form once what it offers is read, or why it could not be. */
function ExportContent({
  format,
  onFormat,
  onClose,
}: {
  readonly format: Format;
  readonly onFormat: (format: Format) => void;
  readonly onClose: () => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const asked = useAskedListing(readTheExport, { atOnce: "" });
  if (asked.listed === undefined) {
    return asked.hasFailed ? (
      <SheetPart>
        <ListingFailure message={t("forecast.export.loadFailed")} onRetry={asked.readAgain} />
      </SheetPart>
    ) : null;
  }
  return <ExportForm read={asked.listed} format={format} onFormat={onFormat} onClose={onClose} />;
}

/**
 * "Exporter", the last button of the toolbar of Prévisionnel, and the sheet "Exporter le
 * prévisionnel" it opens: the workbook for the accountant, one sheet a part (`Previsionnel-export`,
 * CPT-27.15), or the dossier for the bank, its pages chosen (`Previsionnel-export-pdf`, CPT-27.16),
 * the text under the title saying which. It opens on the workbook.
 */
export function ExportSheet(): ReactElement {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  const [format, setFormat] = useState<Format>(Format.Workbook);
  function openOrClose(isOpened: boolean): void {
    setIsOpen(isOpened);
    if (isOpened) {
      setFormat(Format.Workbook);
    }
  }
  return (
    <Sheet
      trigger={{ label: t("forecast.export.open"), icon: DownloadIcon }}
      title={t("forecast.export.title")}
      text={t(format === Format.Dossier ? "forecast.export.dossierText" : "forecast.export.text")}
      width={SheetWidth.Export}
      open={isOpen}
      onOpenChange={openOrClose}
    >
      {isOpen ? (
        <ExportContent format={format} onFormat={setFormat} onClose={() => openOrClose(false)} />
      ) : null}
    </Sheet>
  );
}
