import { describe, expectTypeOf, it } from "vitest";
import type {
  ActivityInTheSidebar,
  commands,
  ErrorDto,
  JournalActor,
  JournalSaid,
  OperationNotAccepted,
  PriceOfTheListReason,
  PriceOfTheListRefused,
  RequestAsks,
  RequestDecisionWritten,
  RequestFigure,
  RequestLine,
  RequestNotAccepted,
  RequestNotDecided,
  RequestObjectOpened,
  RequestOpens,
  RequestSection,
  RequestQuery,
  RequestStateShown,
  ShownJournalChange,
  ShownRequest,
  ShownRequestToDecide,
  ShownRequests,
  Sidebar,
} from "./bindings.ts";

// CPT-16.11 AC5: the requests to validate, generated from the core. A screen lists them by their
// states, shows what the core writes of each, and accepts or refuses one by its identifier; each
// refusal is a member of the typed error with the sentence the core writes.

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

describe("the commands of the requests to validate", () => {
  it("CPT-16.11 AC5: the requests are listed by their states, each line and the count written", () => {
    expectTypeOf<Parameters<typeof commands.listRequests>[0]>().toEqualTypeOf<RequestQuery>();
    expectTypeOf<RequestQuery["states"]>().toEqualTypeOf<RequestStateShown[] | undefined>();
    expectTypeOf<Answer<typeof commands.listRequests>>().toEqualTypeOf<ShownRequests>();
    expectTypeOf<Failure<typeof commands.listRequests>>().toEqualTypeOf<ErrorDto>();
    expectTypeOf<ShownRequests["countShown"]>().toEqualTypeOf<string>();
    expectTypeOf<ShownRequests["requests"][number]>().toEqualTypeOf<ShownRequest>();
    expectTypeOf<ShownRequest["actor"]>().toEqualTypeOf<JournalActor>();
    expectTypeOf<ShownRequest["asks"]>().toEqualTypeOf<RequestAsks>();
    expectTypeOf<ShownRequest["verbShown"]>().toEqualTypeOf<string>();
    expectTypeOf<ShownRequest["objectShown"]>().toEqualTypeOf<string>();
    expectTypeOf<ShownRequest["detailShown"]>().toEqualTypeOf<string>();
  });

  it("CPT-16.11 AC5 and CPT-16.4: a request is accepted or refused by its identifier, the write of the decision answered", () => {
    expectTypeOf<Parameters<typeof commands.acceptRequest>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.acceptRequest>>().toEqualTypeOf<RequestDecisionWritten>();
    expectTypeOf<Failure<typeof commands.acceptRequest>>().toEqualTypeOf<ErrorDto>();
    expectTypeOf<Parameters<typeof commands.refuseRequest>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.refuseRequest>>().toEqualTypeOf<RequestDecisionWritten>();
    expectTypeOf<RequestDecisionWritten["write"]>().toEqualTypeOf<string>();
  });

  it("CPT-16.11 AC5: each refusal is a member of the typed error, said by the core", () => {
    expectTypeOf<DataOf<"unknown_request">>().toEqualTypeOf<RequestNotDecided>();
    expectTypeOf<DataOf<"no_longer_waiting">>().toEqualTypeOf<RequestNotDecided>();
    expectTypeOf<DataOf<"changed_since">>().toEqualTypeOf<RequestNotDecided>();
    expectTypeOf<RequestNotDecided["said"]>().toEqualTypeOf<string>();
    expectTypeOf<DataOf<"price_of_the_list_refused">>().toEqualTypeOf<PriceOfTheListRefused>();
    expectTypeOf<PriceOfTheListRefused["reason"]>().toEqualTypeOf<PriceOfTheListReason>();
    expectTypeOf<DataOf<"not_an_assistant">>().toEqualTypeOf<RequestNotDecided>();
    expectTypeOf<DataOf<"not_a_person">>().toEqualTypeOf<RequestNotDecided>();
  });

  it("CPT-16.4: an operation refused at the acceptance is said by the core, its refusal beside", () => {
    expectTypeOf<DataOf<"operation_refused">>().toEqualTypeOf<OperationNotAccepted>();
    expectTypeOf<OperationNotAccepted["said"]>().toEqualTypeOf<string>();
    expectTypeOf<OperationNotAccepted["refused"]>().toEqualTypeOf<ErrorDto>();
  });

  it("CPT-16.11 AC1: the sidebar counts the requests waiting, the journal says a request", () => {
    expectTypeOf<Sidebar["activity"]>().toEqualTypeOf<ActivityInTheSidebar>();
    expectTypeOf<ActivityInTheSidebar["requestsShown"]>().toEqualTypeOf<string>();
    expectTypeOf<Extract<JournalSaid, "request">>().toEqualTypeOf<"request">();
    expectTypeOf<ShownJournalChange["verbShown"]>().toEqualTypeOf<string | null>();
  });

  it("CPT-16.17 AC1 to AC3: a request is read by its identifier as its inspector shows it", () => {
    expectTypeOf<Parameters<typeof commands.readRequest>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.readRequest>>().toEqualTypeOf<ShownRequestToDecide>();
    expectTypeOf<Failure<typeof commands.readRequest>>().toEqualTypeOf<ErrorDto>();
    expectTypeOf<ShownRequestToDecide["asks"]>().toEqualTypeOf<RequestAsks>();
    expectTypeOf<ShownRequestToDecide["title"]>().toEqualTypeOf<string>();
    expectTypeOf<ShownRequestToDecide["subtitle"]>().toEqualTypeOf<string>();
    expectTypeOf<ShownRequestToDecide["tags"]>().toEqualTypeOf<string[]>();
    expectTypeOf<ShownRequestToDecide["sections"][number]>().toEqualTypeOf<RequestSection>();
    expectTypeOf<ShownRequestToDecide["footnote"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownRequestToDecide["acceptShown"]>().toEqualTypeOf<string | null>();
  });

  it("CPT-16.21: the inspector draws the icon of the object, a request decided says who decided it and opens its object, and the line of a refusal names its request", () => {
    expectTypeOf<ShownRequestToDecide["icon"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownRequestToDecide["opens"]>().toEqualTypeOf<RequestOpens | null>();
    expectTypeOf<RequestOpens["label"]>().toEqualTypeOf<string>();
    expectTypeOf<RequestOpens["kind"]>().toEqualTypeOf<RequestObjectOpened>();
    expectTypeOf<RequestOpens["id"]>().toEqualTypeOf<string | null>();
    expectTypeOf<RequestObjectOpened>().toEqualTypeOf<
      | "recipe"
      | "article"
      | "supplier"
      | "channels"
      | "appliances"
      | "venue"
      | "forecastSales"
      | "forecastCharges"
      | "forecastInvestments"
      | "forecastFinancing"
      | "forecastScenarios"
    >();
    expectTypeOf<ShownJournalChange["request"]>().toEqualTypeOf<string | null>();
  });

  it("CPT-16.17 AC1 to AC3: each section has its lines, a price its value before and after", () => {
    expectTypeOf<RequestSection["title"]>().toEqualTypeOf<string>();
    expectTypeOf<RequestSection["meta"]>().toEqualTypeOf<string | null>();
    expectTypeOf<RequestSection["lines"][number]>().toEqualTypeOf<RequestLine>();
    expectTypeOf<RequestSection["figure"]>().toEqualTypeOf<RequestFigure | null>();
    expectTypeOf<RequestSection["note"]>().toEqualTypeOf<string | null>();
    expectTypeOf<RequestLine["before"]>().toEqualTypeOf<string | null>();
    expectTypeOf<RequestLine["value"]>().toEqualTypeOf<string | null>();
    expectTypeOf<RequestLine["warns"]>().toEqualTypeOf<boolean>();
    expectTypeOf<RequestFigure["value"]>().toEqualTypeOf<string>();
  });

  it("CPT-16.17 AC4: a request that can only be refused says why, with its typed refusal", () => {
    expectTypeOf<ShownRequestToDecide["notAccepted"]>().toEqualTypeOf<RequestNotAccepted | null>();
    expectTypeOf<RequestNotAccepted["said"]>().toEqualTypeOf<string>();
    expectTypeOf<RequestNotAccepted["refused"]>().toEqualTypeOf<ErrorDto>();
  });
});
