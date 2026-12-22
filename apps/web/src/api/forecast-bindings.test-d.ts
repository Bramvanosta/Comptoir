import { describe, expectTypeOf, it } from "vitest";
import type {
  AidAddition,
  AidChangeGiven,
  CalendarMonth,
  CalendarMonthChange,
  CashCalloutTone,
  ChargeRow,
  ChargeRowOf,
  ChargesSection,
  ChargeValueTone,
  commands,
  DatedChangeGiven,
  ErrorDto,
  FigureTone,
  FinancingRowOf,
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
  IncompleteCallout,
  InvestmentAddition,
  InvestmentChangeGiven,
  InvestmentWritten,
  ListedForecastSale,
  LoanAddition,
  LoanChangeGiven,
  LoanWritten,
  MarketForecastKey,
  MissingOpens,
  SaleTagTone,
  SaleWayKey,
  ScenarioChangeGiven,
  ScenarioChangeOf,
  SeasonKey,
  ShownCalendar,
  ShownFinancing,
  ShownForecast,
  ShownForecastCash,
  ShownForecastCharge,
  ShownForecastCharges,
  ShownForecastSale,
  ShownForecastSales,
  ShownForecastSummary,
  ShownForecastThreeYears,
  ShownForecastYear,
  ShownInvestment,
  ShownInvestments,
  ShownLoan,
  ShownScenario,
  ShownScenarios,
  ShownSensitivity,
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
    expectTypeOf<ForecastInTheSidebar>().toEqualTypeOf<{
      salesShown: string;
      investmentsShown: string;
      scenariosShown: string;
    }>();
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
    expectTypeOf<Answer<typeof commands.deleteStaffMember>>().toEqualTypeOf<ShownForecastCharges>();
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

// CPT-27.32 AC5: the investments and the financing of the forecast on the commands, generated
// from the core. Investissements lists them with the words the core writes, reads, adds, changes
// and deletes one; Financement reads the own contribution, the loans, the aids and the start,
// changes the own contribution, reads, adds, changes and deletes a loan, adds, changes and deletes
// an aid; each refusal is a member of the typed error.

describe("the commands of the investments and the financing", () => {
  it("CPT-27.32 AC5: the investments are listed, read, added, changed and deleted", () => {
    expectTypeOf<Answer<typeof commands.listInvestments>>().toEqualTypeOf<ShownInvestments>();
    expectTypeOf<Parameters<typeof commands.readInvestment>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.readInvestment>>().toEqualTypeOf<ShownInvestment>();
    expectTypeOf<
      Parameters<typeof commands.addInvestment>[0]
    >().toEqualTypeOf<InvestmentAddition>();
    expectTypeOf<Answer<typeof commands.addInvestment>>().toEqualTypeOf<InvestmentWritten>();
    expectTypeOf<
      Parameters<typeof commands.changeInvestment>[1]
    >().toEqualTypeOf<InvestmentChangeGiven>();
    expectTypeOf<Answer<typeof commands.changeInvestment>>().toEqualTypeOf<InvestmentWritten>();
    expectTypeOf<Answer<typeof commands.deleteInvestment>>().toEqualTypeOf<ShownInvestments>();
    expectTypeOf<Failure<typeof commands.addInvestment>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-27.32 AC5: the financing is read, its own contribution changed", () => {
    expectTypeOf<Answer<typeof commands.readFinancing>>().toEqualTypeOf<ShownFinancing>();
    expectTypeOf<Parameters<typeof commands.changeOwnContribution>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.changeOwnContribution>>().toEqualTypeOf<ShownFinancing>();
    expectTypeOf<FinancingRowOf>().toEqualTypeOf<"own_contribution" | "loan" | "aid">();
  });

  it("CPT-27.32 AC5: a loan is read, added, changed and deleted, an aid added, changed and deleted", () => {
    expectTypeOf<Answer<typeof commands.readLoan>>().toEqualTypeOf<ShownLoan>();
    expectTypeOf<Parameters<typeof commands.addLoan>[0]>().toEqualTypeOf<LoanAddition>();
    expectTypeOf<Answer<typeof commands.addLoan>>().toEqualTypeOf<LoanWritten>();
    expectTypeOf<Parameters<typeof commands.changeLoan>[1]>().toEqualTypeOf<LoanChangeGiven>();
    expectTypeOf<Answer<typeof commands.changeLoan>>().toEqualTypeOf<LoanWritten>();
    expectTypeOf<Answer<typeof commands.deleteLoan>>().toEqualTypeOf<ShownFinancing>();
    expectTypeOf<Parameters<typeof commands.addAid>[0]>().toEqualTypeOf<AidAddition>();
    expectTypeOf<Answer<typeof commands.addAid>>().toEqualTypeOf<ShownFinancing>();
    expectTypeOf<Parameters<typeof commands.changeAid>[1]>().toEqualTypeOf<AidChangeGiven>();
    expectTypeOf<Answer<typeof commands.changeAid>>().toEqualTypeOf<ShownFinancing>();
    expectTypeOf<Answer<typeof commands.deleteAid>>().toEqualTypeOf<ShownFinancing>();
  });

  it("CPT-27.32 AC5: each refusal of an investment or a financing is a member of the typed error", () => {
    expectTypeOf<"invalid_depreciation">().toExtend<Kind>();
    expectTypeOf<"unknown_investment">().toExtend<Kind>();
    expectTypeOf<"invalid_loan">().toExtend<Kind>();
    expectTypeOf<"unknown_financing">().toExtend<Kind>();
    expectTypeOf<Extract<ErrorDto, { kind: "invalid_loan" }>>().toEqualTypeOf<{
      kind: "invalid_loan";
      message: string;
      data: { field: string };
    }>();
  });

  it("CPT-27.23 AC1 to AC4: the summary, the year, the cash plan and the three years are read", () => {
    expectTypeOf<
      Answer<typeof commands.readForecastSummary>
    >().toEqualTypeOf<ShownForecastSummary>();
    expectTypeOf<Answer<typeof commands.readForecastYear>>().toEqualTypeOf<ShownForecastYear>();
    expectTypeOf<Answer<typeof commands.readForecastCash>>().toEqualTypeOf<ShownForecastCash>();
    expectTypeOf<
      Answer<typeof commands.readForecastThreeYears>
    >().toEqualTypeOf<ShownForecastThreeYears>();
    expectTypeOf<FigureTone>().toEqualTypeOf<"plain" | "good" | "warn" | "bad" | "muted">();
    expectTypeOf<CashCalloutTone>().toEqualTypeOf<"info" | "bad">();
    expectTypeOf<MissingOpens>().toEqualTypeOf<"article" | "recipe" | "settings" | "sale">();
    expectTypeOf<ShownForecastSummary["incomplete"]>().toEqualTypeOf<IncompleteCallout | null>();
  });
});

// CPT-27.24 AC5: the scenarios and the sensitivity of the forecast on the commands, generated
// from the core. The toolbar lists the scenarios; a scenario is read with what it changes and its
// comparison with the base, created, renamed and deleted, given a change or one taken away; the
// sensitivity is read; every read of the forecast takes a scenario, the base for `null`; each
// refusal is a member of the typed error.

describe("the commands of the scenarios and the sensitivity", () => {
  it("CPT-27.24 AC5: the scenarios are listed, read, created, renamed and deleted", () => {
    expectTypeOf<Answer<typeof commands.listScenarios>>().toEqualTypeOf<ShownScenarios>();
    expectTypeOf<Answer<typeof commands.readScenario>>().toEqualTypeOf<ShownScenario>();
    expectTypeOf<Parameters<typeof commands.createScenario>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.createScenario>>().toEqualTypeOf<ShownScenario>();
    expectTypeOf<Parameters<typeof commands.renameScenario>[1]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.renameScenario>>().toEqualTypeOf<ShownScenario>();
    expectTypeOf<Answer<typeof commands.deleteScenario>>().toEqualTypeOf<ShownScenarios>();
    expectTypeOf<Failure<typeof commands.createScenario>>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-27.24 AC5: a change is added to a scenario and removed from it", () => {
    expectTypeOf<
      Parameters<typeof commands.addScenarioChange>[1]
    >().toEqualTypeOf<ScenarioChangeGiven>();
    expectTypeOf<Answer<typeof commands.addScenarioChange>>().toEqualTypeOf<ShownScenario>();
    expectTypeOf<Answer<typeof commands.removeScenarioChange>>().toEqualTypeOf<ShownScenario>();
    expectTypeOf<ScenarioChangeGiven["of"]>().toEqualTypeOf<
      "every_sale" | "sale" | "charge" | "investment" | "loan" | "net_pay_aimed_for"
    >();
    expectTypeOf<ScenarioChangeOf>().toEqualTypeOf<
      "every_sale" | "sale" | "charge" | "investment" | "loan" | "net_pay_aimed_for"
    >();
  });

  it("CPT-27.24 AC5: the sensitivity is read, and each read of the forecast takes a scenario", () => {
    expectTypeOf<Answer<typeof commands.readSensitivity>>().toEqualTypeOf<ShownSensitivity>();
    expectTypeOf<Parameters<typeof commands.readForecastSummary>[0]>().toEqualTypeOf<
      string | null
    >();
    expectTypeOf<Parameters<typeof commands.readLoan>[1]>().toEqualTypeOf<string | null>();
  });

  it("CPT-27.24 AC5: each refusal of a scenario is a member of the typed error", () => {
    expectTypeOf<"unknown_scenario">().toExtend<Kind>();
    expectTypeOf<"nothing_to_change">().toExtend<Kind>();
    expectTypeOf<"already_changed">().toExtend<Kind>();
    expectTypeOf<"invalid_change">().toExtend<Kind>();
    expectTypeOf<"unknown_change">().toExtend<Kind>();
    expectTypeOf<"name_taken">().toExtend<Kind>();
  });
});
