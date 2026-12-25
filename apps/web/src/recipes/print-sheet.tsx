import {
  BadgeColour,
  Button,
  ButtonVariant,
  Callout,
  CalloutTone,
  PrinterField,
  PrinterIcon,
  printerChosen,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
  StepDirection,
  Stepper,
} from "@comptoir/ui";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  PosterWritten,
  PrintColour,
  PrintedSheetWritten,
  PrinterShown,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import "../creation/creation.css";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import {
  FormatField,
  LabelledSegmented,
  PaperPreview,
  PrintFormat,
  printerErrorOf,
  usePrinting,
} from "./print-sheet-parts.tsx";
import { ProductLabelsForm } from "./product-labels.tsx";
import { type RecipeOnTheSheet, WindowLabelsForm } from "./window-labels.tsx";
import "./print-sheet.css";

/** The copies a print takes, as the core accepts them. */
const COPIES = { fewest: 1, most: 99 } as const;

/**
 * The documents a form of the sheet prints: the poster of the allergens, from the tab Étiquette
 * (CPT-26.10), and the technical sheet, from the technical sheet (CPT-26.13); how the core writes
 * each, and the words the sheet says of it.
 */
const DOCUMENTS = {
  poster: {
    write: (recipeId: string, colour: PrintColour) =>
      desktopApi.writeAllergenPoster(recipeId, colour),
    preview: "recipes.print.preview",
    loadFailed: "recipes.print.loadFailed",
    printFailed: "recipes.print.printFailed",
    saveFailed: "recipes.print.saveFailed",
  },
  sheet: {
    write: (recipeId: string, colour: PrintColour) =>
      desktopApi.writePrintedSheet(recipeId, colour),
    preview: "recipes.printedSheet.preview",
    loadFailed: "recipes.printedSheet.loadFailed",
    printFailed: "recipes.printedSheet.printFailed",
    saveFailed: "recipes.printedSheet.saveFailed",
  },
} as const satisfies Record<
  string,
  {
    readonly write: (
      recipeId: string,
      colour: PrintColour,
    ) => Promise<PosterWritten | PrintedSheetWritten>;
    readonly preview: string;
    readonly loadFailed: string;
    readonly printFailed: string;
    readonly saveFailed: string;
  }
>;
type PrintedDocument = keyof typeof DOCUMENTS;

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
  printed = "poster",
  onFormat,
  onClose,
}: {
  readonly recipeId: string;
  readonly name: string;
  /** What the form prints: the poster, or the technical sheet, whose "Format" offers it alone. */
  readonly printed?: PrintedDocument;
  readonly onFormat: (format: PrintFormat) => void;
  readonly onClose: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [colour, setColour] = useState<PrintColour>("black_and_white");
  const [printer, setPrinter] = useState<string | undefined>(undefined);
  const [copies, setCopies] = useState<number>(COPIES.fewest);
  const printers = useAskedListing<PrinterShown[]>(() => desktopApi.listPrinters());
  const texts = DOCUMENTS[printed];
  const written = useAskedListing<PosterWritten | PrintedSheetWritten>(
    () => texts.write(recipeId, colour),
    { atOnce: colour },
  );
  const { doing, refusal, print, save } = usePrinting(onClose, printers.readAgain, {
    print: t(texts.printFailed),
    save: t(texts.saveFailed),
  });
  const listed = printers.listed ?? [];
  const chosen = printerChosen(listed, printer);
  const poster = written.isAsking ? undefined : written.listed;

  if (written.listed === undefined && written.hasFailed) {
    return (
      <SheetPart>
        <ListingFailure message={t(texts.loadFailed)} onRetry={written.readAgain} />
      </SheetPart>
    );
  }
  const printerError = printerErrorOf(refusal, printers.listed, t("recipes.print.noPrinter"));
  return (
    <>
      <SheetPart>
        <div className="print-sheet">
          <PaperPreview
            picture={poster?.preview}
            isAnswered={poster !== undefined}
            name={t(texts.preview, { name })}
            caption={poster?.pageShown}
          />
          <div className="print-sheet-fields">
            {printed === "poster" ? (
              <FormatField format={PrintFormat.Poster} onFormat={onFormat} />
            ) : (
              <LabelledSegmented
                label={t("recipes.print.format")}
                options={[{ value: printed, label: t("recipes.printedSheet.format") }]}
                value={printed}
                onValueChange={() => undefined}
              />
            )}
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
              void print(poster.document, chosen, copies);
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
 * opens (`AL-R-affiche`, CPT-26.10; `AL-imprimer-vitrine`, CPT-26.11; `AL-imprimer-produit`,
 * CPT-26.12): the poster of the allergens of the recipe, one A4 page the core writes, or its window
 * labels or its product labels with those of the recipes added, printed on a printer of the system
 * or saved as a PDF. It opens on the poster.
 */
export function PrintSheet({ recipe }: { readonly recipe: RecipeOnTheSheet }): ReactElement {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  const [format, setFormat] = useState<PrintFormat>(PrintFormat.Poster);
  const close = () => setIsOpen(false);
  return (
    <Sheet
      trigger={{ label: t("recipes.print.open"), icon: PrinterIcon }}
      title={t("recipes.print.title")}
      text={recipe.name}
      badge={{ colour: BadgeColour.Amber, icon: PrinterIcon }}
      width={SheetWidth.Print}
      open={isOpen}
      onOpenChange={(open) => {
        setIsOpen(open);
        setFormat(PrintFormat.Poster);
      }}
    >
      {isOpen ? (
        format === PrintFormat.Poster ? (
          <PrintForm recipeId={recipe.id} name={recipe.name} onFormat={setFormat} onClose={close} />
        ) : format === PrintFormat.WindowLabels ? (
          <WindowLabelsForm recipe={recipe} onFormat={setFormat} onClose={close} />
        ) : (
          <ProductLabelsForm recipe={recipe} onFormat={setFormat} onClose={close} />
        )
      ) : null}
    </Sheet>
  );
}

/**
 * The sheet "Imprimer" of the technical sheet (`AL-R-fiche`, CPT-26.13), opened by "Imprimer" in
 * its toolbar, ⌘P or a page that asked for the print: the technical sheet the core writes on A4
 * pages, "Format" offering "Fiche technique" alone, printed on a printer of the system or saved as
 * a PDF. Its opening is the screen's.
 */
export function TechnicalSheetPrint({
  recipeId,
  name,
  open,
  onOpenChange,
}: {
  readonly recipeId: string;
  readonly name: string;
  readonly open: boolean;
  readonly onOpenChange: (open: boolean) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <Sheet
      trigger={{ label: t("recipes.print.open"), icon: PrinterIcon }}
      title={t("recipes.print.title")}
      text={name}
      badge={{ colour: BadgeColour.Amber, icon: PrinterIcon }}
      width={SheetWidth.Print}
      open={open}
      onOpenChange={onOpenChange}
    >
      {open ? (
        <PrintForm
          recipeId={recipeId}
          name={name}
          printed="sheet"
          onFormat={() => undefined}
          onClose={() => onOpenChange(false)}
        />
      ) : null}
    </Sheet>
  );
}
