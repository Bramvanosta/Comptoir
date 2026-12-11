import { describe, expectTypeOf, it } from "vitest";
import type {
  commands,
  ErrorDto,
  PriceCurve,
  ShownPurchasePrices,
  ShownPurchasesOfSupplier,
  ShownSupplierReport,
  Tone,
  Toned,
} from "./bindings.ts";

// CPT-15.8 AC5: the commands of the supplier report, generated from the core. A screen sends the
// day of "Depuis" as the core offered it, or null for the day by default, and shows every word,
// count and tone the core writes.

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

describe("the commands of the supplier report", () => {
  it("CPT-15.8 AC5: the report is asked since a day or none, with a search, and answers its words", () => {
    expectTypeOf<Parameters<typeof commands.readSupplierReport>[0]>().toEqualTypeOf<
      string | null
    >();
    expectTypeOf<Parameters<typeof commands.readSupplierReport>[1]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.readSupplierReport>>().toEqualTypeOf<ShownSupplierReport>();
    expectTypeOf<ShownSupplierReport["choices"][number]["isDefault"]>().toEqualTypeOf<boolean>();
    expectTypeOf<ShownSupplierReport["changedPrices"][number]["recipes"]>().toEqualTypeOf<Toned>();
    expectTypeOf<ShownSupplierReport["changedPrices"][number]["per"]>().toEqualTypeOf<
      string | null
    >();
    expectTypeOf<Toned["tone"]>().toEqualTypeOf<Tone>();
    expectTypeOf<Tone>().toEqualTypeOf<"plain" | "good" | "bad" | "muted">();
    expectTypeOf<Failure<typeof commands.readSupplierReport>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-15.8 AC5: the purchases of a supplier are asked by its identifier and draw their curves", () => {
    expectTypeOf<Parameters<typeof commands.readPurchasesOfSupplier>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Parameters<typeof commands.readPurchasesOfSupplier>[1]>().toEqualTypeOf<
      string | null
    >();
    expectTypeOf<
      Answer<typeof commands.readPurchasesOfSupplier>
    >().toEqualTypeOf<ShownPurchasesOfSupplier>();
    expectTypeOf<PriceCurve["prices"]>().toEqualTypeOf<ShownPurchasePrices>();
    expectTypeOf<ShownPurchasesOfSupplier["unchanged"]>().toEqualTypeOf<{
      title: string;
      text: string;
    } | null>();
    expectTypeOf<Failure<typeof commands.readPurchasesOfSupplier>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-15.8 AC5: an unknown supplier and a day after today are kinds of the typed error", () => {
    expectTypeOf<"unknown_supplier" | "report_day_after_today">().toExtend<ErrorDto["kind"]>();
  });
});
