import { describe, expectTypeOf, it } from "vitest";
import type {
  commands,
  ErrorDto,
  ShownSpending,
  ShownSpendingLine,
  ShownSpendingOfSupplier,
  ShownSupplierSpending,
  SpendingMonthChoice,
  SpendingPeriodChoice,
  SpendingPeriodGiven,
} from "./bindings.ts";

// CPT-29.15 AC5: the real spending per supplier, generated from the core. Fournisseurs reads the
// spending of a period, a month chosen or the last that has invoices, and of one supplier, each
// with the words the core writes; a station without any invoice recorded answers none, and an
// unknown supplier is a member of the typed error.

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

describe("the commands of the spending", () => {
  it("CPT-29.15 AC5: the periods are a month, three months and twelve", () => {
    expectTypeOf<SpendingPeriodGiven>().toEqualTypeOf<"month" | "three_months" | "twelve_months">();
  });

  it("CPT-29.15 AC5: the spending is read for a month or none, and a period, none without an invoice", () => {
    expectTypeOf<Parameters<typeof commands.readSpending>[0]>().toEqualTypeOf<string | null>();
    expectTypeOf<
      Parameters<typeof commands.readSpending>[1]
    >().toEqualTypeOf<SpendingPeriodGiven>();
    expectTypeOf<Answer<typeof commands.readSpending>>().toEqualTypeOf<ShownSpending | null>();
    expectTypeOf<Failure<typeof commands.readSpending>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-29.15 AC5: the spending carries its choices, its words and every supplier", () => {
    expectTypeOf<ShownSpending>().toEqualTypeOf<{
      month: string;
      period: SpendingPeriodGiven;
      periods: SpendingPeriodChoice[];
      months: SpendingMonthChoice[];
      subtitle: string;
      title: string;
      meta: string;
      suppliers: ShownSupplierSpending[];
      totalHeading: string;
      totalShown: string;
    }>();
    expectTypeOf<SpendingPeriodChoice>().toEqualTypeOf<{
      period: SpendingPeriodGiven;
      shown: string;
      isChosen: boolean;
    }>();
    expectTypeOf<SpendingMonthChoice>().toEqualTypeOf<{
      month: string;
      shown: string;
      isChosen: boolean;
    }>();
    expectTypeOf<ShownSupplierSpending>().toEqualTypeOf<{
      supplierId: string;
      name: string;
      invoicesShown: string;
      hasNoInvoice: boolean;
      shareDrawn: string | null;
      shareShown: string | null;
      amountShown: string | null;
    }>();
  });

  it("CPT-29.15 AC5: one supplier is read by its identifier, a month or none, and a period", () => {
    expectTypeOf<Parameters<typeof commands.readSpendingOfSupplier>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Parameters<typeof commands.readSpendingOfSupplier>[1]>().toEqualTypeOf<
      string | null
    >();
    expectTypeOf<
      Parameters<typeof commands.readSpendingOfSupplier>[2]
    >().toEqualTypeOf<SpendingPeriodGiven>();
    expectTypeOf<
      Answer<typeof commands.readSpendingOfSupplier>
    >().toEqualTypeOf<ShownSpendingOfSupplier | null>();
    expectTypeOf<Failure<typeof commands.readSpendingOfSupplier>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-29.15 AC5: one supplier carries its figure, its months and what is bought there most", () => {
    expectTypeOf<ShownSpendingOfSupplier>().toEqualTypeOf<{
      supplierId: string;
      name: string;
      note: string | null;
      figureTitle: string;
      amountShown: string;
      unitShown: string | null;
      sentence: string;
      monthsTitle: string;
      months: ShownSpendingLine[];
      monthsTotal: ShownSpendingLine;
      boughtMostTitle: string;
      boughtMostMeta: string;
      boughtMost: ShownSpendingLine[];
      nothingBoughtShown: string | null;
    }>();
    expectTypeOf<ShownSpendingLine>().toEqualTypeOf<{
      label: string;
      detail: string | null;
      amountShown: string;
    }>();
  });

  it("CPT-29.15 AC5: an unknown supplier is a member of the typed error", () => {
    expectTypeOf<Extract<ErrorDto, { kind: "unknown_supplier" }>>().toEqualTypeOf<{
      kind: "unknown_supplier";
      message: string;
    }>();
  });
});
