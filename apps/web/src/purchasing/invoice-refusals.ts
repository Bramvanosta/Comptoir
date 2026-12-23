import type { TFunction } from "i18next";
import type { ErrorDto } from "../api/bindings.ts";

/** A refusal of the core on the screen of an invoice: the field it names, if any, and what is said. */
export type InvoiceRefusal = { readonly field: string | undefined; readonly said: string };

/** The field a refusal names, as the core names the arguments of the invoice's commands. */
function fieldOf(failure: ErrorDto): string | undefined {
  if (!("data" in failure)) {
    return undefined;
  }
  const field: unknown = Reflect.get(failure.data, "field");
  return typeof field === "string" ? field : undefined;
}

/** What is said on a field the core did not read, by the field and, where it gives one, why. */
function inputRefusal(t: TFunction, field: string | undefined, reason: string | undefined): string {
  switch (field) {
    case "name":
      return reason === "empty"
        ? t("purchasing.creation.nameMissing")
        : t("purchasing.creation.nameRefused");
    case "packSize":
      return reason === "empty"
        ? t("purchasing.article.sizeMissing")
        : t("purchasing.article.sizeRefused");
    case "packName":
      return t("purchasing.article.packNameRefused");
    case "note":
      return t("purchasing.article.offerEdit.refused.note");
    case "number":
      return t("purchasing.invoice.refused.number");
    case "date":
      return t("purchasing.invoice.refused.date");
    case "amount":
      return t("purchasing.invoice.refused.amount");
    case "quantity":
      return t("purchasing.invoice.refused.quantity");
    case "unitPrice":
      return t("purchasing.invoice.refused.unitPrice");
    case "vatRate":
      return t("purchasing.invoice.refused.vatRate");
    default:
      return t("purchasing.invoice.refused.other");
  }
}

/**
 * What a pack that does not convert to the unit of its article lacks, by its dimension and the
 * article's (CPT-6, 2026-12-23): the weight of a piece between grams and pieces, the weight of a
 * litre between grams and litres; between pieces and litres no weight helps, a pack in the unit.
 */
function packRefusalOf(
  from: unknown,
  to: unknown,
):
  | "purchasing.invoice.refused.packMissesPieceWeight"
  | "purchasing.invoice.refused.packMissesLitreWeight"
  | "purchasing.invoice.refused.packDoesNotConvert" {
  const between = (one: string, other: string) =>
    (from === one && to === other) || (from === other && to === one);
  if (between("mass", "piece")) {
    return "purchasing.invoice.refused.packMissesPieceWeight";
  }
  if (between("mass", "volume")) {
    return "purchasing.invoice.refused.packMissesLitreWeight";
  }
  return "purchasing.invoice.refused.packDoesNotConvert";
}

/**
 * What the screen of an invoice says of a refusal of the core, in the interface's words, never
 * the core's message, which is written for a developer: on the field the refusal names, by its
 * kind and, for a value not read, its reason (decisions.md, "The screen of an invoice read").
 */
export function invoiceRefusalOf(t: TFunction, failure: ErrorDto): InvoiceRefusal {
  const field = fieldOf(failure);
  switch (failure.kind) {
    case "invalid_input":
      return { field, said: inputRefusal(t, field, failure.data.reason) };
    case "article_name_already_used":
      return { field: "name", said: t("purchasing.creation.nameUsedByAnother") };
    case "pack_size_missing":
      return { field: "packSize", said: t("purchasing.article.sizeMissing") };
    case "pack_does_not_convert":
      return { field, said: t(packRefusalOf(failure.data.from, failure.data.to)) };
    case "invalid_date":
      return { field: "date", said: t("purchasing.invoice.refused.date") };
    case "supplier_missing":
      return { field: "supplierId", said: t("purchasing.invoice.refused.supplierMissing") };
    case "unknown_supplier":
      return { field: "supplierId", said: t("purchasing.article.supplierUnknown") };
    case "offer_of_another_supplier":
      return { field, said: t("purchasing.invoice.refused.offerOfAnotherSupplier") };
    case "unknown_invoice":
      return { field: undefined, said: t("purchasing.invoice.refused.unknownInvoice") };
    case "unknown_invoice_line":
      return { field: undefined, said: t("purchasing.invoice.refused.unknownLine") };
    case "unknown_article":
    case "unknown_offer":
      return { field, said: t("purchasing.invoice.refused.unknownArticle") };
    case "invoice_recorded":
      return { field: undefined, said: t("purchasing.invoice.refused.recorded") };
    case "invoice_to_read":
      return { field: undefined, said: t("purchasing.invoice.refused.toRead") };
    case "invoice_already_recorded":
      return { field: undefined, said: t("purchasing.invoice.refused.alreadyRecorded") };
    case "lines_to_link":
      return { field: undefined, said: t("purchasing.invoice.refused.linesToLink") };
    case "line_price_missing":
      return { field: undefined, said: t("purchasing.invoice.refused.linePriceMissing") };
    case "vat_rate_missing":
      return { field: undefined, said: t("purchasing.invoice.refused.vatRateMissing") };
    case "offer_given_twice":
      return { field: undefined, said: t("purchasing.invoice.refused.offerGivenTwice") };
    case "date_priced_by_an_invoice":
      return { field: undefined, said: t("purchasing.invoice.refused.datePriced") };
    default:
      return { field, said: t("purchasing.invoice.refused.other") };
  }
}
