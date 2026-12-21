import { describe, expectTypeOf, it } from "vitest";
import type {
  ArticleOfAnInvoiceLine,
  ArticleType,
  commands,
  ErrorDto,
  FirstOfferGiven,
  FirstOfferPriced,
  InvoiceChangeGiven,
  InvoiceFileGiven,
  InvoiceFilter,
  InvoiceLineCorrectionGiven,
  InvoiceLineLinkGiven,
  InvoicePreview,
  InvoiceRecordedAlready,
  LinePricedByAnInvoice,
  LinesRefused,
  PackNotConverting,
  PurchasingInTheSidebar,
  RefusedField,
  RefusedFile,
  ShownArticle,
  ShownInvoice,
  ShownInvoiceFields,
  ShownInvoiceFile,
  ShownInvoiceLine,
  ShownInvoiceLineChange,
  ShownInvoiceLinePrice,
  ShownInvoiceLineProposal,
  ShownInvoiceLineState,
  ShownInvoiceRead,
  ShownInvoiceRecording,
  ShownInvoiceState,
  ShownInvoiceTotal,
  ShownInvoices,
  ShownPriceSource,
  ShownPurchasePrice,
  Tone,
  Toned,
  TypedQuantity,
  Unit,
  VariantOfALinkGiven,
} from "./bindings.ts";

// CPT-29.13 AC5: the reading of the invoices, generated from the core. The window opens the panel
// of the system or gives the files dropped by their bytes, asks a reading again, and lists the
// invoices with the words the core writes; each refusal is a member of the typed error.

/** What a command answers when it does not fail. */
type Answer<Command extends (...args: never[]) => Promise<unknown>> = Extract<
  Awaited<ReturnType<Command>>,
  { status: "ok" }
>["data"];

/** What a command answers when it fails. */
type Failure<Command extends (...args: never[]) => Promise<unknown>> = Extract<
  Awaited<ReturnType<Command>>,
  { status: "error" }
>["error"];

/** The data of a kind of the typed error. */
type DataOf<Kind extends ErrorDto["kind"]> =
  Extract<ErrorDto, { kind: Kind }> extends {
    data: infer Data;
  }
    ? Data
    : never;

describe("the commands of the reading of the invoices", () => {
  it("CPT-29.13 AC5: the open panel answers the paths chosen, or none when cancelled", () => {
    expectTypeOf<Answer<typeof commands.chooseInvoiceFiles>>().toEqualTypeOf<string[] | null>();
    expectTypeOf<Failure<typeof commands.chooseInvoiceFiles>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-29.13 AC5: files are given by their paths or by their bytes and name, their invoices answered", () => {
    expectTypeOf<Parameters<typeof commands.readInvoiceFiles>[0]>().toEqualTypeOf<
      InvoiceFileGiven[]
    >();
    expectTypeOf<InvoiceFileGiven>().toEqualTypeOf<
      { kind: "path"; path: string } | { kind: "bytes"; base64: string; name: string }
    >();
    expectTypeOf<Answer<typeof commands.readInvoiceFiles>>().toEqualTypeOf<string[]>();
    expectTypeOf<Failure<typeof commands.readInvoiceFiles>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-29.13 AC5: a reading is asked again by the identifier of its invoice", () => {
    expectTypeOf<Parameters<typeof commands.retryInvoiceReading>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.retryInvoiceReading>>().toEqualTypeOf<null>();
    expectTypeOf<Failure<typeof commands.retryInvoiceReading>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-29.13 AC5: the list keeps a supplier and a search, each row with the words of the core", () => {
    expectTypeOf<Parameters<typeof commands.listInvoices>[0]>().toEqualTypeOf<InvoiceFilter>();
    expectTypeOf<InvoiceFilter["supplierId"]>().toEqualTypeOf<string | null>();
    expectTypeOf<InvoiceFilter["search"]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.listInvoices>>().toEqualTypeOf<ShownInvoices>();
    expectTypeOf<Failure<typeof commands.listInvoices>>().toEqualTypeOf<ErrorDto>();
    expectTypeOf<ShownInvoices["subtitle"]>().toEqualTypeOf<string>();
    expectTypeOf<ShownInvoices["amountHeading"]>().toEqualTypeOf<string>();
    expectTypeOf<ShownInvoices["invoices"][number]>().toEqualTypeOf<ShownInvoice>();
    expectTypeOf<ShownInvoice["state"]>().toEqualTypeOf<ShownInvoiceState>();
    expectTypeOf<ShownInvoiceState>().toEqualTypeOf<
      "to_read" | "waiting_for_the_network" | "failed" | "to_review" | "recorded"
    >();
    expectTypeOf<ShownInvoice["title"]>().toEqualTypeOf<string>();
    expectTypeOf<ShownInvoice["supplierShown"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownInvoice["dateShown"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownInvoice["linesShown"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownInvoice["amountShown"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownInvoice["stateShown"]>().toEqualTypeOf<string>();
    expectTypeOf<ShownInvoice["hintShown"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownInvoice["isAPhoto"]>().toEqualTypeOf<boolean>();
    expectTypeOf<ShownInvoice["canRetry"]>().toEqualTypeOf<boolean>();
  });

  it("CPT-29.13 AC5: each refusal is a member of the typed error, said by the core", () => {
    expectTypeOf<DataOf<"file_unreadable">>().toEqualTypeOf<RefusedFile>();
    expectTypeOf<RefusedFile["name"]>().toEqualTypeOf<string>();
    expectTypeOf<Extract<ErrorDto, { kind: "unknown_invoice" }>>().toEqualTypeOf<{
      kind: "unknown_invoice";
      message: string;
    }>();
    expectTypeOf<Extract<ErrorDto, { kind: "invoice_read_already" }>>().toEqualTypeOf<{
      kind: "invoice_read_already";
      message: string;
    }>();
  });

  it("CPT-29.13 AC1: the sidebar counts the invoices to read or to review beside Factures", () => {
    expectTypeOf<PurchasingInTheSidebar["invoicesShown"]>().toEqualTypeOf<string>();
  });
});

// CPT-29.14 AC5: an invoice reviewed, generated from the core. The window reads an invoice with
// the words the core writes, the picture of its first page, opens its file in Aperçu, changes its
// fields, corrects, links, creates and leaves its lines, and discards it; each refusal of CPT-29.1
// and CPT-29.3 is a member of the typed error.

describe("the commands of an invoice reviewed", () => {
  it("CPT-29.14 AC5: an invoice is read by its identifier, with its fields, lines, total and file", () => {
    expectTypeOf<Parameters<typeof commands.readInvoice>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.readInvoice>>().toEqualTypeOf<ShownInvoiceRead>();
    expectTypeOf<Failure<typeof commands.readInvoice>>().toEqualTypeOf<ErrorDto>();
    expectTypeOf<ShownInvoiceRead["state"]>().toEqualTypeOf<ShownInvoiceState>();
    expectTypeOf<ShownInvoiceRead["fields"]>().toEqualTypeOf<ShownInvoiceFields>();
    expectTypeOf<ShownInvoiceRead["lines"][number]>().toEqualTypeOf<ShownInvoiceLine>();
    expectTypeOf<ShownInvoiceRead["total"]>().toEqualTypeOf<ShownInvoiceTotal>();
    expectTypeOf<ShownInvoiceRead["file"]>().toEqualTypeOf<ShownInvoiceFile>();
    expectTypeOf<ShownInvoiceRead["recordHelp"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownInvoiceRead["canRecord"]>().toEqualTypeOf<boolean>();
    expectTypeOf<ShownInvoiceFields["supplierId"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownInvoiceFields["canChange"]>().toEqualTypeOf<boolean>();
    expectTypeOf<ShownInvoiceLine["state"]>().toEqualTypeOf<ShownInvoiceLineState>();
    expectTypeOf<ShownInvoiceLineState>().toEqualTypeOf<
      "linked" | "to_gain_an_offer" | "to_create" | "to_link" | "left"
    >();
    expectTypeOf<ShownInvoiceLine["price"]>().toEqualTypeOf<ShownInvoiceLinePrice>();
    expectTypeOf<ShownInvoiceLinePrice>().toEqualTypeOf<
      | { kind: "change"; before: string; after: string; tone: Tone }
      | { kind: "rate"; shown: string; tone: Tone }
      | { kind: "tagged"; tag: string; shown: string }
      | { kind: "to_link" }
    >();
    expectTypeOf<ShownInvoiceLine["said"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownInvoiceTotal["checked"]>().toEqualTypeOf<Toned>();
    expectTypeOf<ShownInvoiceFile>().toEqualTypeOf<{
      name: string;
      isAPhoto: boolean;
      readShown: string | null;
    }>();
  });

  it("CPT-29.14 AC5: a page is a picture in base 64, the file opened in Aperçu", () => {
    expectTypeOf<Parameters<typeof commands.readInvoicePreview>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Parameters<typeof commands.readInvoicePreview>[1]>().toEqualTypeOf<number>();
    expectTypeOf<Answer<typeof commands.readInvoicePreview>>().toEqualTypeOf<InvoicePreview>();
    expectTypeOf<InvoicePreview>().toEqualTypeOf<{
      mediaType: string;
      base64: string;
      page: number;
      pages: number;
      pagesShown: string;
    }>();
    expectTypeOf<Parameters<typeof commands.openInvoiceFile>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.openInvoiceFile>>().toEqualTypeOf<null>();
  });

  it("CPT-29.14 AC5: the fields and a line are changed as typed, only those given", () => {
    expectTypeOf<
      Parameters<typeof commands.changeInvoice>[1]
    >().toEqualTypeOf<InvoiceChangeGiven>();
    expectTypeOf<InvoiceChangeGiven>().toEqualTypeOf<{
      supplierId?: string;
      number?: string;
      date?: string;
      amount?: string;
    }>();
    expectTypeOf<Answer<typeof commands.changeInvoice>>().toEqualTypeOf<null>();
    expectTypeOf<
      Parameters<typeof commands.correctInvoiceLine>[2]
    >().toEqualTypeOf<InvoiceLineCorrectionGiven>();
    expectTypeOf<InvoiceLineCorrectionGiven>().toEqualTypeOf<{
      quantity?: string;
      unitPrice?: string;
      vatRate?: string;
    }>();
    expectTypeOf<Answer<typeof commands.correctInvoiceLine>>().toEqualTypeOf<null>();
  });

  it("CPT-29.14 AC5: a line is linked, created or left, and the invoice discarded", () => {
    expectTypeOf<
      Parameters<typeof commands.linkInvoiceLine>[2]
    >().toEqualTypeOf<InvoiceLineLinkGiven>();
    expectTypeOf<InvoiceLineLinkGiven>().toEqualTypeOf<
      | { kind: "offer"; offerId: string }
      | {
          kind: "article";
          articleId: string;
          packSize: TypedQuantity | null;
          variant?: VariantOfALinkGiven | null;
        }
    >();
    // The variant of the line (Recette 0.3.0-rc.2 CPT-20).
    expectTypeOf<VariantOfALinkGiven>().toEqualTypeOf<
      | { kind: "existing"; variantId: string }
      | { kind: "new"; name: string }
      | { kind: "first_variants"; ofItsOffers: string; ofTheLine: string }
    >();
    expectTypeOf<
      Parameters<typeof commands.createArticleForInvoiceLine>[2]
    >().toEqualTypeOf<ArticleOfAnInvoiceLine>();
    expectTypeOf<ArticleOfAnInvoiceLine>().toEqualTypeOf<{
      name: string;
      type: ArticleType;
      unit: Unit;
      packSize: TypedQuantity;
      packName?: string;
      note?: string;
      variant?: string;
      brand?: string;
      range?: string;
      label?: string;
    }>();
    expectTypeOf<Parameters<typeof commands.leaveInvoiceLine>>().toEqualTypeOf<
      [invoiceId: string, lineId: string, options?: Parameters<typeof commands.leaveInvoiceLine>[2]]
    >();
    expectTypeOf<Answer<typeof commands.leaveInvoiceLine>>().toEqualTypeOf<null>();
    // The mark to create put back, "Annuler" after "Créer et relier" (Recette 0.3.0-rc.2 CPT-22).
    expectTypeOf<Parameters<typeof commands.unlinkInvoiceLine>>().toEqualTypeOf<
      [
        invoiceId: string,
        lineId: string,
        options?: Parameters<typeof commands.unlinkInvoiceLine>[2],
      ]
    >();
    expectTypeOf<Answer<typeof commands.unlinkInvoiceLine>>().toEqualTypeOf<null>();
    expectTypeOf<Parameters<typeof commands.discardInvoice>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.discardInvoice>>().toEqualTypeOf<null>();
  });

  it("CPT-29.14 AC5: each refusal of CPT-29.1 and CPT-29.3 is a member of the typed error", () => {
    expectTypeOf<
      | "unknown_invoice"
      | "unknown_invoice_line"
      | "invoice_recorded"
      | "unknown_supplier"
      | "supplier_missing"
      | "unknown_offer"
      | "unknown_article"
      | "offer_of_another_supplier"
      | "pack_does_not_convert"
      | "pack_size_missing"
      | "article_name_already_used"
      | "invalid_input"
    >().toExtend<ErrorDto["kind"]>();
    expectTypeOf<DataOf<"supplier_missing">>().toEqualTypeOf<RefusedField>();
    expectTypeOf<DataOf<"offer_of_another_supplier">>().toEqualTypeOf<RefusedField>();
    expectTypeOf<DataOf<"pack_size_missing">>().toEqualTypeOf<RefusedField>();
    expectTypeOf<DataOf<"pack_does_not_convert">>().toEqualTypeOf<PackNotConverting>();
    expectTypeOf<PackNotConverting["offerId"]>().toEqualTypeOf<string | null>();
    expectTypeOf<Extract<ErrorDto, { kind: "invoice_recorded" }>>().toEqualTypeOf<{
      kind: "invoice_recorded";
      message: string;
    }>();
  });

  it("CPT-29.17 AC5: both commands typed, each refusal of CPT-29.4 in the typed error", () => {
    type ReadChange = typeof commands.readInvoiceLineChange;
    type RecordInvoice = typeof commands.recordInvoice;
    type ChangeOptions = Parameters<ReadChange>[2];
    type RecordOptions = Parameters<RecordInvoice>[1];
    type ChangeArguments = [invoiceId: string, lineId: string, options?: ChangeOptions];
    expectTypeOf<Parameters<ReadChange>>().toEqualTypeOf<ChangeArguments>();
    expectTypeOf<Answer<ReadChange>>().toEqualTypeOf<ShownInvoiceLineChange | null>();
    type RecordArguments = [invoiceId: string, options?: RecordOptions];
    expectTypeOf<Parameters<RecordInvoice>>().toEqualTypeOf<RecordArguments>();
    expectTypeOf<Answer<RecordInvoice>>().toEqualTypeOf<ShownInvoiceRecording>();
    expectTypeOf<ShownInvoiceRecording>().toEqualTypeOf<{
      write: string;
      said: string;
      articleId: string | null;
      createdArticleIds: string[];
    }>();
    expectTypeOf<Failure<RecordInvoice>>().toEqualTypeOf<ErrorDto>();
    expectTypeOf<
      | "unknown_invoice"
      | "invoice_to_read"
      | "invoice_recorded"
      | "invalid_date"
      | "supplier_missing"
      | "invoice_already_recorded"
      | "lines_to_link"
      | "line_price_missing"
      | "vat_rate_missing"
      | "offer_given_twice"
      | "date_priced_by_an_invoice"
      | "pack_does_not_convert"
      | "article_name_already_used"
      | "invalid_input"
    >().toExtend<ErrorDto["kind"]>();
    expectTypeOf<DataOf<"invalid_date">>().toEqualTypeOf<RefusedField>();
    expectTypeOf<DataOf<"invoice_already_recorded">>().toEqualTypeOf<InvoiceRecordedAlready>();
    expectTypeOf<InvoiceRecordedAlready>().toEqualTypeOf<{ invoiceId: string; day: string }>();
    expectTypeOf<DataOf<"lines_to_link">>().toEqualTypeOf<LinesRefused>();
    expectTypeOf<DataOf<"line_price_missing">>().toEqualTypeOf<LinesRefused>();
    expectTypeOf<DataOf<"vat_rate_missing">>().toEqualTypeOf<LinesRefused>();
    expectTypeOf<DataOf<"offer_given_twice">>().toEqualTypeOf<LinesRefused>();
    expectTypeOf<LinesRefused>().toEqualTypeOf<{ lineIds: string[] }>();
    expectTypeOf<DataOf<"date_priced_by_an_invoice">>().toEqualTypeOf<LinePricedByAnInvoice>();
    expectTypeOf<LinePricedByAnInvoice>().toEqualTypeOf<{ lineId: string; invoiceId: string }>();
    type NameUsed = DataOf<"article_name_already_used">;
    expectTypeOf<PackNotConverting["lineId"]>().toEqualTypeOf<string | undefined>();
    expectTypeOf<NameUsed["lineId"]>().toEqualTypeOf<string | undefined>();
    expectTypeOf<Extract<ErrorDto, { kind: "invoice_to_read" }>>().toEqualTypeOf<{
      kind: "invoice_to_read";
      message: string;
    }>();
  });

  it("CPT-29.17 AC2: a price says its invoice, and the line of an article since when", () => {
    type Priced = Extract<ShownArticle["unitPrice"], { outcome: "priced" }>;
    expectTypeOf<ShownPurchasePrice["source"]>().toEqualTypeOf<ShownPriceSource | null>();
    expectTypeOf<ShownPriceSource>().toEqualTypeOf<{
      invoiceId: string;
      title: string;
      detail: string;
      recordedBy: string | null;
      recordedWhen: string | null;
    }>();
    expectTypeOf<Priced["sinceShown"]>().toEqualTypeOf<string>();
  });

  it("CPT-2: a line to link carries what its reading proposes, and its first offer is priced before it is sent", () => {
    expectTypeOf<ShownInvoiceLine["proposal"]>().toEqualTypeOf<ShownInvoiceLineProposal | null>();
    expectTypeOf<ShownInvoiceLineProposal["kind"]>().toEqualTypeOf<
      "article" | "charge" | "discount" | null
    >();
    expectTypeOf<ShownInvoiceLineProposal["interpreted"]>().toEqualTypeOf<{
      name: boolean;
      type: boolean;
      unit: boolean;
      packSize: boolean;
      packName: boolean;
      note: boolean;
      variant: boolean;
      brand: boolean;
      range: boolean;
      label: boolean;
    }>();
    expectTypeOf<
      Parameters<typeof commands.readInvoiceLineFirstOffer>[2]
    >().toEqualTypeOf<FirstOfferGiven>();
    expectTypeOf<FirstOfferGiven>().toEqualTypeOf<{
      unit: Unit;
      packSize: TypedQuantity;
      packName: string | null;
    }>();
    expectTypeOf<
      Answer<typeof commands.readInvoiceLineFirstOffer>
    >().toEqualTypeOf<FirstOfferPriced>();
    expectTypeOf<FirstOfferPriced>().toEqualTypeOf<{
      packShown: string | null;
      priceShown: string | null;
    }>();
  });
});
