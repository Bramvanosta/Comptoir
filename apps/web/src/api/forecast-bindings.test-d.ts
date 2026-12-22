import { describe, expectTypeOf, it } from "vitest";
import type {
  CalendarMonth,
  CalendarMonthChange,
  commands,
  ErrorDto,
  ForecastChangeGiven,
  ForecastInTheSidebar,
  ForecastNotStarted,
  ForecastSaleAddition,
  ForecastSaleChange,
  ForecastSaleWritten,
  ForecastStarted,
  ListedForecastSale,
  MarketForecastKey,
  SaleTagTone,
  SaleWayKey,
  SeasonKey,
  ShownCalendar,
  ShownForecast,
  ShownForecastSale,
  ShownForecastSales,
  Sidebar,
} from "./bindings.ts";

// CPT-27.21 AC5: the forecast, its sales and its calendar on the commands, generated from the
// core. Prévisionnel reads the forecast or what it needs before it starts, starts it, lists its
// sales with the words the core writes, reads, adds, changes, switches and deletes one, and reads
// and changes a month of its calendar; each refusal is a member of the typed error.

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

/** The kinds of the typed error. */
type Kind = ErrorDto["kind"];

describe("the commands of the forecast", () => {
  it("CPT-27.21 AC5: the forecast is read, started from a month or none, and changed", () => {
    expectTypeOf<Answer<typeof commands.readForecast>>().toEqualTypeOf<ShownForecast>();
    expectTypeOf<Parameters<typeof commands.startForecast>[0]>().toEqualTypeOf<string | null>();
    expectTypeOf<Answer<typeof commands.startForecast>>().toEqualTypeOf<ShownForecast>();
    expectTypeOf<
      Parameters<typeof commands.changeForecast>[0]
    >().toEqualTypeOf<ForecastChangeGiven>();
    expectTypeOf<Answer<typeof commands.changeForecast>>().toEqualTypeOf<ShownForecast>();
    expectTypeOf<Failure<typeof commands.startForecast>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-27.21 AC5: the forecast is told apart by its state, what it needs before it starts", () => {
    expectTypeOf<ShownForecast>().toEqualTypeOf<
      ({ state: "not_started" } & ForecastNotStarted) | ({ state: "started" } & ForecastStarted)
    >();
  });

  it("CPT-27.21 AC5: the sales are listed, read, added, changed, switched and deleted", () => {
    expectTypeOf<Answer<typeof commands.listForecastSales>>().toEqualTypeOf<ShownForecastSales>();
    expectTypeOf<Parameters<typeof commands.readForecastSale>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.readForecastSale>>().toEqualTypeOf<ShownForecastSale>();
    expectTypeOf<
      Parameters<typeof commands.addForecastSale>[0]
    >().toEqualTypeOf<ForecastSaleAddition>();
    expectTypeOf<Answer<typeof commands.addForecastSale>>().toEqualTypeOf<ForecastSaleWritten>();
    expectTypeOf<
      Parameters<typeof commands.changeForecastSale>[1]
    >().toEqualTypeOf<ForecastSaleChange>();
    expectTypeOf<Answer<typeof commands.changeForecastSale>>().toEqualTypeOf<ForecastSaleWritten>();
    expectTypeOf<
      Parameters<typeof commands.switchForecastMarket>[1]
    >().toEqualTypeOf<MarketForecastKey>();
    expectTypeOf<MarketForecastKey>().toEqualTypeOf<"product_by_product" | "one_amount">();
    expectTypeOf<Answer<typeof commands.deleteForecastSale>>().toEqualTypeOf<ShownForecastSales>();
  });

  it("CPT-27.21 AC5: a sale is listed with its words, its way and its tag", () => {
    expectTypeOf<ShownForecastSales>().toEqualTypeOf<{
      toolbarSubtitle: string;
      sales: ListedForecastSale[];
    }>();
    expectTypeOf<ListedForecastSale>().toEqualTypeOf<{
      id: string;
      name: string;
      subtitle: string;
      way: SaleWayKey;
      tag: string;
      tagTone: SaleTagTone;
      turnover: string;
    }>();
  });

  it("CPT-27.21 AC5: the calendar is read and a month of it changed", () => {
    expectTypeOf<Answer<typeof commands.readCalendar>>().toEqualTypeOf<ShownCalendar>();
    expectTypeOf<Parameters<typeof commands.changeCalendarMonth>[0]>().toEqualTypeOf<string>();
    expectTypeOf<
      Parameters<typeof commands.changeCalendarMonth>[1]
    >().toEqualTypeOf<CalendarMonthChange>();
    expectTypeOf<CalendarMonthChange>().toEqualTypeOf<{
      days: string;
      season: SeasonKey | null;
    }>();
    expectTypeOf<ShownCalendar>().toEqualTypeOf<{
      months: CalendarMonth[];
      daysSaid: string;
      closedSaid: string;
    }>();
  });

  it("CPT-27.21 AC5: every refusal of the forecast is a member of the typed error", () => {
    expectTypeOf<
      | "forecast_already_started"
      | "no_forecast"
      | "invalid_rate"
      | "invalid_amount"
      | "invalid_change"
      | "invalid_days"
      | "invalid_vat_rate"
      | "month_not_in_the_year"
      | "invalid_helper"
      | "shares_not_whole"
      | "product_listed_twice"
      | "name_taken"
      | "product_not_on_the_channel"
      | "unknown_formula"
      | "unknown_sale"
      | "not_a_market"
      | "no_last_year_spread"
    >().toExtend<Kind>();
    expectTypeOf<Extract<ErrorDto, { kind: "invalid_days" }>>().toEqualTypeOf<{
      kind: "invalid_days";
      message: string;
      data: { field: string };
    }>();
  });

  it("CPT-27.21 AC1: the sidebar holds the entries of the forecast once it is started", () => {
    expectTypeOf<Sidebar["forecast"]>().toEqualTypeOf<ForecastInTheSidebar | null>();
    expectTypeOf<ForecastInTheSidebar>().toEqualTypeOf<{ salesShown: string }>();
  });
});
