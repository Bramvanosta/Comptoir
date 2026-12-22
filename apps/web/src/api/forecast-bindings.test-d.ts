import { describe, expectTypeOf, it } from "vitest";
import type {
  CalendarMonth,
  CalendarMonthChange,
  ChargeRow,
  ChargeRowOf,
  ChargesSection,
  ChargeValueTone,
  commands,
  DatedChangeGiven,
  ErrorDto,
  ForecastChangeGiven,
  ForecastChargeAddition,
  ForecastChargeChange,
  ForecastChargeWritten,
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
  ShownForecastCharge,
  ShownForecastCharges,
  ShownForecastSale,
  ShownForecastSales,
  ShownStaffMember,
  Sidebar,
  StaffMemberAddition,
  StaffMemberChangeGiven,
  StaffMemberWritten,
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

// CPT-27.22 AC5: the charges and the staff of the forecast on the commands, generated from the
// core. Charges lists them by kind with "Toi", the staff and the helpers, in the words the core
// writes; reads, adds, changes and deletes a charge, gives it or takes from it a dated change;
// reads, adds, changes and deletes a person of the staff; each refusal is a member of the typed
// error.
describe("the commands of the charges and the staff", () => {
  it("CPT-27.22 AC5: the charges are listed by kind, each row with its words", () => {
    expectTypeOf<
      Answer<typeof commands.listForecastCharges>
    >().toEqualTypeOf<ShownForecastCharges>();
    expectTypeOf<ShownForecastCharges>().toEqualTypeOf<{
      toolbarSubtitle: string;
      eachMonth: ChargesSection;
      eachYear: ChargesSection;
      you: ChargesSection;
      staff: ChargesSection;
      sharesOfSales: ChargesSection;
      start: ChargesSection;
    }>();
    expectTypeOf<ChargeRow>().toEqualTypeOf<{
      of: ChargeRowOf;
      id: string | null;
      title: string;
      subtitle: string;
      range: string | null;
      value: string;
      valueTone: ChargeValueTone;
      note: string | null;
      vatRateShown: string | null;
    }>();
    expectTypeOf<ChargeValueTone>().toEqualTypeOf<"plain" | "warn">();
  });

  it("CPT-27.22 AC5: a charge is read, added, changed, dated and deleted", () => {
    expectTypeOf<Parameters<typeof commands.readForecastCharge>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.readForecastCharge>>().toEqualTypeOf<ShownForecastCharge>();
    expectTypeOf<
      Parameters<typeof commands.addForecastCharge>[0]
    >().toEqualTypeOf<ForecastChargeAddition>();
    expectTypeOf<
      Answer<typeof commands.addForecastCharge>
    >().toEqualTypeOf<ForecastChargeWritten>();
    expectTypeOf<
      Parameters<typeof commands.changeForecastCharge>[1]
    >().toEqualTypeOf<ForecastChargeChange>();
    expectTypeOf<
      Parameters<typeof commands.addChargeChange>[1]
    >().toEqualTypeOf<DatedChangeGiven>();
    expectTypeOf<DatedChangeGiven>().toEqualTypeOf<{ from: string; amount: string }>();
    expectTypeOf<Parameters<typeof commands.removeChargeChange>[1]>().toEqualTypeOf<string>();
    expectTypeOf<
      Answer<typeof commands.removeChargeChange>
    >().toEqualTypeOf<ForecastChargeWritten>();
    expectTypeOf<
      Answer<typeof commands.deleteForecastCharge>
    >().toEqualTypeOf<ShownForecastCharges>();
    expectTypeOf<Failure<typeof commands.addForecastCharge>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-27.22 AC5: a charge is told apart by its kind", () => {
    expectTypeOf<ShownForecastCharge["kind"]["kind"]>().toEqualTypeOf<
      "each_month" | "each_year" | "share_of_sales" | "start"
    >();
    expectTypeOf<ForecastChargeAddition["kind"]["kind"]>().toEqualTypeOf<
      "each_month" | "each_year" | "share_of_sales" | "start"
    >();
  });

  it("CPT-27.22 AC5: a person of the staff is read, added, changed and deleted", () => {
    expectTypeOf<Answer<typeof commands.readStaffMember>>().toEqualTypeOf<ShownStaffMember>();
    expectTypeOf<
      Parameters<typeof commands.addStaffMember>[0]
    >().toEqualTypeOf<StaffMemberAddition>();
    expectTypeOf<Answer<typeof commands.addStaffMember>>().toEqualTypeOf<StaffMemberWritten>();
    expectTypeOf<
      Parameters<typeof commands.changeStaffMember>[1]
    >().toEqualTypeOf<StaffMemberChangeGiven>();
    expectTypeOf<Answer<typeof commands.changeStaffMember>>().toEqualTypeOf<StaffMemberWritten>();
    expectTypeOf<
      Answer<typeof commands.deleteStaffMember>
    >().toEqualTypeOf<ShownForecastCharges>();
  });

  it("CPT-27.22 AC5: every refusal of the charges and the staff is a member of the typed error", () => {
    expectTypeOf<
      | "invalid_range"
      | "invalid_month"
      | "month_already_changed"
      | "sale_listed_twice"
      | "invalid_description"
      | "unknown_charge"
      | "unknown_change"
      | "not_a_charge_of_each_month"
      | "unknown_staff_member"
      | "invalid_vat_rate"
      | "invalid_amount"
      | "invalid_rate"
      | "name_taken"
      | "no_forecast"
      | "unknown_sale"
    >().toExtend<Kind>();
  });
});
