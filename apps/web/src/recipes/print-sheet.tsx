import {
  BadgeColour,
  Button,
  ButtonVariant,
  Callout,
  CalloutTone,
  PrinterField,
  PrinterIcon,
  printerChosen,
  Segmented,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
  StepDirection,
  Stepper,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import type { PagePicture, PosterWritten, PrintColour, PrinterShown } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import "../creation/creation.css";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import "./print-sheet.css";

/** The copies a print takes, as the core accepts them. */
const COPIES = { fewest: 1, most: 99 } as const;

/** The one format of the sheet so far: the poster of the allergens (CPT-26.10). */
const POSTER = "poster";

/** The address in the page of the picture of the page the core drew, revoked once not shown. */
function useAddressOf(picture: PagePicture | null | undefined): string | undefined {
  const address = useMemo(() => {
    if (picture === null || picture === undefined) {
      return undefined;
    }
    const read = atob(picture.base64);
    const bytes = new Uint8Array(read.length);
    for (let index = 0; index < read.length; index += 1) {
      bytes[index] = read.charCodeAt(index);
    }
    return URL.createObjectURL(new Blob([bytes], { type: picture.mediaType }));
  }, [picture]);
  useEffect(
    () => () => {
      if (address !== undefined) {
        URL.revokeObjectURL(address);
      }
    },
    [address],
  );
  return address;
}

/** A segmented control under its label, as Prune A's `field` draws it. */
function LabelledSegmented({
  label,
  options,
  value,
  onValueChange,
}: {
  readonly label: string;
  readonly options: readonly { readonly value: string; readonly label: string }[];
  readonly value: string;
  readonly onValueChange: (value: string) => void;
}): ReactElement {
  return (
    <div className="ui-field">
      <span className="ui-label" aria-hidden="true">
        {label}
      </span>
      <Segmented label={label} options={options} value={value} onValueChange={onValueChange} />
    </div>
  );
}

/** The page of the poster as the core drew it, on its paper, and what the page is under it. */
function Preview({
  name,
  poster,
}: {
  readonly name: string;
  readonly poster: PosterWritten | undefined;
}): ReactElement {
  const { t } = useTranslation();
  const address = useAddressOf(poster?.preview);
  return (
    <div className="print-sheet-preview">
      <div className="print-sheet-paper">
        {address === undefined ? (
          poster === undefined ? null : (
            <p className="print-sheet-missing">{t("recipes.print.previewMissing")}</p>
          )
        ) : (
          <img src={address} alt={t("recipes.print.preview", { name })} />
        )}
      </div>
      {poster === undefined ? null : (
        <span className="print-sheet-caption">{poster.pageShown}</span>
      )}
    </div>
  );
}

/** What became of the last "Imprimer" or "Enregistrer en PDF", for the sheet to say it. */
type Refusal =
  | { readonly on: "printer"; readonly message: string }
  | { readonly on: "sheet"; readonly message: string };

/**
 * The form of the sheet: the page of the poster on the left; on the right "Format", "Imprimante",
 * "Copies", "Couleur", then what the poster prints of a recipe incomplete, as the core says it;
 * "Annuler", "Enregistrer en PDF" and "Imprimer". The poster is written again in the colour
 * chosen. "Imprimer" sends it to the printer chosen with its copies and closes the sheet;
 * "Enregistrer en PDF" opens the save dialog of the system, the sheet closing once written.
 */
function PrintForm({
  recipeId,
  name,
  onClose,
}: {
  readonly recipeId: string;
  readonly name: string;
  readonly onClose: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [colour, setColour] = useState<PrintColour>("black_and_white");
  const [printer, setPrinter] = useState<string | undefined>(undefined);
  const [copies, setCopies] = useState<number>(COPIES.fewest);
  const [doing, setDoing] = useState<"printing" | "saving" | undefined>(undefined);
  const [refusal, setRefusal] = useState<Refusal | undefined>(undefined);
  const printers = useAskedListing<PrinterShown[]>(() => desktopApi.listPrinters());
  const written = useAskedListing<PosterWritten>(
    () => desktopApi.writeAllergenPoster(recipeId, colour),
    { atOnce: colour },
  );
  const listed = printers.listed ?? [];
  const chosen = printerChosen(listed, printer);
  const poster = written.isAsking ? undefined : written.listed;

  async function print(document: string, on: string): Promise<void> {
    setDoing("printing");
    setRefusal(undefined);
    const done = await sent(() => answerOrError(desktopApi.printDocument(document, on, copies)));
    setDoing(undefined);
    if ("data" in done) {
      onClose();
      return;
    }
    if ("failure" in done && done.failure.kind === "unknown_printer") {
      setRefusal({ on: "printer", message: done.failure.message });
      printers.readAgain();
      return;
    }
    setRefusal({
      on: "sheet",
      message: "failure" in done ? done.failure.message : t("recipes.print.printFailed"),
    });
  }

  async function save(document: string): Promise<void> {
    setDoing("saving");
    setRefusal(undefined);
    const done = await sent(() => answerOrError(desktopApi.saveDocument(document)));
    setDoing(undefined);
    if ("data" in done) {
      // Written, the sheet closes; cancelled or failed, the dialog of the system has said it.
      if (done.data.outcome === "written") {
        onClose();
      }
      return;
    }
    setRefusal({ on: "sheet", message: t("recipes.print.saveFailed") });
  }

  if (written.listed === undefined && written.hasFailed) {
    return (
      <SheetPart>
        <ListingFailure message={t("recipes.print.loadFailed")} onRetry={written.readAgain} />
      </SheetPart>
    );
  }
  const printerError =
    refusal?.on === "printer"
      ? refusal.message
      : printers.listed !== undefined && listed.length === 0
        ? t("recipes.print.noPrinter")
        : undefined;
  return (
    <>
      <SheetPart>
        <div className="print-sheet">
          <Preview name={name} poster={poster} />
          <div className="print-sheet-fields">
            <LabelledSegmented
              label={t("recipes.print.format")}
              options={[{ value: POSTER, label: t("recipes.print.poster") }]}
              value={POSTER}
              onValueChange={() => undefined}
            />
            <PrinterField
              label={t("recipes.print.printer")}
              printers={listed}
              onValueChange={setPrinter}
              disabled={listed.length === 0}
              {...(chosen === undefined ? {} : { value: chosen })}
              {...(printerError === undefined ? {} : { error: printerError })}
            />
            <div className="ui-field">
              <span className="ui-label" aria-hidden="true">
                {t("recipes.print.copies")}
              </span>
              <div className="print-sheet-copies">
                <Stepper
                  label={t("recipes.print.copies")}
                  value={t("recipes.print.copiesShown", { count: copies })}
                  downLabel={t("recipes.print.fewerCopies")}
                  upLabel={t("recipes.print.moreCopies")}
                  isDownDisabled={copies <= COPIES.fewest}
                  isUpDisabled={copies >= COPIES.most}
                  onStep={(direction) =>
                    setCopies((now) =>
                      Math.min(
                        COPIES.most,
                        Math.max(COPIES.fewest, now + (direction === StepDirection.Up ? 1 : -1)),
                      ),
                    )
                  }
                />
              </div>
            </div>
            <LabelledSegmented
              label={t("recipes.print.colour")}
              options={[
                { value: "colour", label: t("recipes.print.inColour") },
                { value: "black_and_white", label: t("recipes.print.blackAndWhite") },
              ]}
              value={colour}
              onValueChange={(chosenColour) =>
                setColour(chosenColour === "colour" ? "colour" : "black_and_white")
              }
            />
            {written.listed?.said === null || written.listed?.said === undefined ? null : (
              <Callout tone={CalloutTone.Info} isCompact>
                <p>{written.listed.said}</p>
              </Callout>
            )}
            {refusal?.on === "sheet" ? (
              <p className="creation-form-refusal" role="alert">
                {refusal.message}
              </p>
            ) : null}
          </div>
        </div>
      </SheetPart>
      <SheetActions>
        <Button onClick={onClose}>{t("recipes.print.cancel")}</Button>
        <Button
          busy={doing === "saving" ? t("recipes.print.saving") : undefined}
          disabled={poster === undefined || doing !== undefined}
          onClick={() => {
            if (poster !== undefined) {
              void save(poster.document);
            }
          }}
        >
          {t("recipes.print.save")}
        </Button>
        <Button
          variant={ButtonVariant.Primary}
          busy={doing === "printing" ? t("recipes.print.printing") : undefined}
          disabled={poster === undefined || chosen === undefined || doing !== undefined}
          onClick={() => {
            if (poster !== undefined && chosen !== undefined) {
              void print(poster.document, chosen);
            }
          }}
        >
          {t("recipes.print.print")}
        </Button>
      </SheetActions>
    </>
  );
}

/**
 * "Imprimer", the last button of the toolbar of the tab Étiquette, and the sheet "Imprimer" it
 * opens (`AL-R-affiche`, CPT-26.10): the poster of the allergens of the recipe, one A4 page the
 * core writes, printed on a printer of the system or saved as a PDF.
 */
export function PrintSheet({
  recipeId,
  name,
}: {
  readonly recipeId: string;
  readonly name: string;
}): ReactElement {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  return (
    <Sheet
      trigger={{ label: t("recipes.print.open"), icon: PrinterIcon }}
      title={t("recipes.print.title")}
      text={name}
      badge={{ colour: BadgeColour.Amber, icon: PrinterIcon }}
      width={SheetWidth.Print}
      open={isOpen}
      onOpenChange={setIsOpen}
    >
      {isOpen ? (
        <PrintForm recipeId={recipeId} name={name} onClose={() => setIsOpen(false)} />
      ) : null}
    </Sheet>
  );
}
