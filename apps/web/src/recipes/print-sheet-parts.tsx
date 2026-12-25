import { Segmented } from "@comptoir/ui";
import { type ReactElement, type ReactNode, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import type { PagePicture, PrinterShown } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";

/**
 * The formats of the sheet "Imprimer" of the tab Étiquette: the poster, the window labels, the
 * product labels.
 */
export const PrintFormat = {
  Poster: "poster",
  WindowLabels: "window_labels",
  ProductLabels: "product_labels",
} as const;
export type PrintFormat = (typeof PrintFormat)[keyof typeof PrintFormat];

/** The address in the page of the picture of the page the core drew, revoked once not shown. */
export function useAddressOf(picture: PagePicture | null | undefined): string | undefined {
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
export function LabelledSegmented({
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

/** "Format", the first field of the sheet: the poster, the window labels or the product labels. */
export function FormatField({
  format,
  onFormat,
}: {
  readonly format: PrintFormat;
  readonly onFormat: (format: PrintFormat) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <LabelledSegmented
      label={t("recipes.print.format")}
      options={[
        { value: PrintFormat.Poster, label: t("recipes.print.poster") },
        { value: PrintFormat.WindowLabels, label: t("recipes.print.windowLabels") },
        { value: PrintFormat.ProductLabels, label: t("recipes.print.productLabels") },
      ]}
      value={format}
      onValueChange={(chosen) =>
        onFormat(
          chosen === PrintFormat.WindowLabels || chosen === PrintFormat.ProductLabels
            ? chosen
            : PrintFormat.Poster,
        )
      }
    />
  );
}

/**
 * A page the core drew, on its paper, or what says it could not be drawn once the core answered;
 * what the page is under it, then what pages it.
 */
export function PaperPreview({
  picture,
  isAnswered,
  name,
  caption,
  children,
}: {
  readonly picture: PagePicture | null | undefined;
  /** That the core answered, so that a page not drawn is said. */
  readonly isAnswered: boolean;
  /** What the picture shows, for assistive technology. */
  readonly name: string;
  readonly caption: string | undefined;
  readonly children?: ReactNode;
}): ReactElement {
  const { t } = useTranslation();
  const address = useAddressOf(picture);
  return (
    <div className="print-sheet-preview">
      <div className="print-sheet-paper">
        {address === undefined ? (
          isAnswered ? (
            <p className="print-sheet-missing">{t("recipes.print.previewMissing")}</p>
          ) : null
        ) : (
          <img src={address} alt={name} />
        )}
      </div>
      {caption === undefined ? null : <span className="print-sheet-caption">{caption}</span>}
      {children}
    </div>
  );
}

/** What became of the last "Imprimer" or "Enregistrer en PDF", for the sheet to say it. */
export type Refusal =
  | { readonly on: "printer"; readonly message: string }
  | { readonly on: "sheet"; readonly message: string };

/** What "Imprimer" and "Enregistrer en PDF" say when the core gives no reason of its own. */
export type PrintingFailures = { readonly print: string; readonly save: string };

/**
 * "Imprimer" and "Enregistrer en PDF" of a document the core holds. "Imprimer" sends it to the
 * printer chosen with its copies and closes the sheet; a printer the system no longer lists is
 * said under "Imprimante", the printers read again. "Enregistrer en PDF" opens the save dialog of
 * the system, the sheet closing once written; cancelled or failed, the dialog has said it.
 */
export function usePrinting(
  onClose: () => void,
  onPrinterGone: () => void,
  failures: PrintingFailures,
): {
  readonly doing: "printing" | "saving" | undefined;
  readonly refusal: Refusal | undefined;
  readonly print: (document: string, on: string, copies: number) => Promise<void>;
  readonly save: (document: string) => Promise<void>;
} {
  const [doing, setDoing] = useState<"printing" | "saving" | undefined>(undefined);
  const [refusal, setRefusal] = useState<Refusal | undefined>(undefined);

  async function print(document: string, on: string, copies: number): Promise<void> {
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
      onPrinterGone();
      return;
    }
    setRefusal({
      on: "sheet",
      message: "failure" in done ? done.failure.message : failures.print,
    });
  }

  async function save(document: string): Promise<void> {
    setDoing("saving");
    setRefusal(undefined);
    const done = await sent(() => answerOrError(desktopApi.saveDocument(document)));
    setDoing(undefined);
    if ("data" in done) {
      if (done.data.outcome === "written") {
        onClose();
      }
      return;
    }
    setRefusal({ on: "sheet", message: failures.save });
  }

  return { doing, refusal, print, save };
}

/** What "Imprimante" says under it: the printer gone, or no printer on the Mac. */
export function printerErrorOf(
  refusal: Refusal | undefined,
  printers: readonly PrinterShown[] | undefined,
  noPrinter: string,
): string | undefined {
  if (refusal?.on === "printer") {
    return refusal.message;
  }
  return printers !== undefined && printers.length === 0 ? noPrinter : undefined;
}
