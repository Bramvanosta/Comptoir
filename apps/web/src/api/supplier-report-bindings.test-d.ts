import { describe, expectTypeOf, it } from "vitest";
import type {
  CalloutTone,
  commands,
  ErrorDto,
  FigureShown,
  PriceCurve,
  RecipeChanged,
  RecipeIfChosen,
  ShownComparedOffer,
  ShownOfferComparison,
  ShownPriceChange,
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

// CPT-15.9 AC5: the comparison of the offers of an article and the last change of its price. A
// screen sends the article and the offer selected, and shows every word, figure and tone the core
// writes; an article without a change answers null.

describe("the commands of the comparison of offers", () => {
  it("CPT-15.9 AC5: the offers of an article are compared for an offer selected", () => {
    expectTypeOf<Parameters<typeof commands.compareOffersOfArticle>[0]>().toEqualTypeOf<string>();
    // The offer selected, or none for the cheapest that is not the preferred one (CPT-15.1).
    expectTypeOf<Parameters<typeof commands.compareOffersOfArticle>[1]>().toEqualTypeOf<
      string | null
    >();
    expectTypeOf<
      Answer<typeof commands.compareOffersOfArticle>
    >().toEqualTypeOf<ShownOfferComparison>();
    expectTypeOf<ShownOfferComparison["offers"][number]>().toEqualTypeOf<ShownComparedOffer>();
    expectTypeOf<ShownComparedOffer["difference"]>().toEqualTypeOf<Toned | null>();
    expectTypeOf<ShownOfferComparison["selectedSaid"]>().toEqualTypeOf<string>();
    expectTypeOf<
      NonNullable<ShownOfferComparison["ifChosen"]>["recipes"][number]
    >().toEqualTypeOf<RecipeIfChosen>();
    expectTypeOf<RecipeIfChosen["rate"]>().toEqualTypeOf<Toned>();
    expectTypeOf<
      NonNullable<ShownOfferComparison["ifChosen"]>["figure"]
    >().toEqualTypeOf<FigureShown | null>();
    expectTypeOf<Failure<typeof commands.compareOffersOfArticle>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-15.9 AC5: the last change of the price of an article answers what it did, or null", () => {
    expectTypeOf<
      Parameters<typeof commands.readLastPriceChangeOfArticle>[0]
    >().toEqualTypeOf<string>();
    expectTypeOf<
      Answer<typeof commands.readLastPriceChangeOfArticle>
    >().toEqualTypeOf<ShownPriceChange | null>();
    expectTypeOf<ShownPriceChange["recipes"][number]>().toEqualTypeOf<RecipeChanged>();
    expectTypeOf<ShownPriceChange["said"]>().toEqualTypeOf<string[]>();
    expectTypeOf<ShownPriceChange["tone"]>().toEqualTypeOf<CalloutTone>();
    expectTypeOf<CalloutTone>().toEqualTypeOf<"warn" | "info">();
    expectTypeOf<Failure<typeof commands.readLastPriceChangeOfArticle>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-15.9 AC5: an unknown article and an unknown offer are kinds of the typed error", () => {
    expectTypeOf<"unknown_article" | "unknown_offer">().toExtend<ErrorDto["kind"]>();
  });
});
