import { describe, expectTypeOf, it } from "vitest";
import type {
  commands,
  ErrorDto,
  InvoiceFileGiven,
  InvoiceFilter,
  PurchasingInTheSidebar,
  RefusedFile,
  ShownInvoice,
  ShownInvoiceState,
  ShownInvoices,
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
