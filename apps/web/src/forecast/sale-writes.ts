import type { TFunction } from "i18next";
import { useRef, useState } from "react";
import type {
  AmountOverTheYearShown,
  ByMarketShown,
  ErrorDto,
  ForecastSaleWritten,
  GatheringShown,
  ProductLineGiven,
  SaleWayGiven,
  VisitorsAndBasketShown,
} from "../api/bindings.ts";
import { answerOrError, refusedArgument } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";

/** Why the core refused a write of a sale: said on the field it names, or for the whole. */
export type SaleRefusal = { readonly field?: string; readonly said: string };

/** A write of a sale that did not go through: refused, or not answered. */
type NotDone = Exclude<Sent<ForecastSaleWritten, ErrorDto>, { data: ForecastSaleWritten }>;

/** The field a refusal of the core names, as the screen names it: `visitorsInWinter`. */
function fieldOf(failure: ErrorDto): string | undefined {
  if (!("data" in failure) || failure.data === null || typeof failure.data !== "object") {
    return undefined;
  }
  if (failure.kind === "invalid_input") {
    return refusedArgument(failure.data);
  }
  return "field" in failure.data && typeof failure.data.field === "string"
    ? failure.data.field
    : undefined;
}

/**
 * What the screen says of a refusal of the core, by its kind: a value below zero, nothing or no
 * number typed, shares that do not make 100 %, a name taken or not a name, a product listed twice
 * or no longer on the channel, a sale, a channel or a formula gone.
 */
function saidOf(t: TFunction, failure: ErrorDto): string {
  switch (failure.kind) {
    case "invalid_amount":
      return t("forecast.sales.refused.belowZero");
    case "invalid_input": {
      const field = refusedArgument(failure.data);
      if (field === "name") {
        return t(
          failure.data.reason === "empty"
            ? "forecast.sales.refused.nameMissing"
            : "forecast.sales.refused.nameRefused",
        );
      }
      if (field === "note") {
        return t("forecast.sales.refused.noteRefused");
      }
      return t(
        failure.data.reason === "empty"
          ? "forecast.sales.refused.valueMissing"
          : "forecast.sales.refused.notANumber",
      );
    }
    case "shares_not_whole":
      return t("forecast.sales.refused.sharesNotWhole");
    case "name_taken":
      return t("forecast.sales.refused.nameTaken");
    case "product_listed_twice":
      return t("forecast.sales.refused.listedTwice");
    case "product_not_on_the_channel":
      return t("forecast.sales.refused.notOnTheChannel");
    case "unknown_channel":
      return t("forecast.sales.refused.channelGone");
    case "unknown_formula":
      return t("forecast.sales.refused.formulaGone");
    case "unknown_sale":
      return t("forecast.sales.refused.saleGone");
    default:
      return t("forecast.sales.refused.failed");
  }
}

/** Why a write of a sale did not go through, on the field the core names when it names one. */
export function saleRefusalOf(t: TFunction, notDone: NotDone): SaleRefusal {
  if ("isUnreachable" in notDone) {
    return { said: t("forecast.sales.refused.unreachable") };
  }
  const field = fieldOf(notDone.failure);
  return {
    ...(field === undefined ? {} : { field }),
    said: saidOf(t, notDone.failure),
  };
}

/**
 * Sends a write of a sale once at a time: what the core answered, or why not. A second write
 * asked while the first is under way sends nothing.
 */
export function useSaleWrite(): {
  readonly isSending: boolean;
  readonly send: (
    write: () => Promise<ForecastSaleWritten>,
  ) => Promise<Sent<ForecastSaleWritten, ErrorDto> | undefined>;
} {
  const [isSending, setIsSending] = useState(false);
  // Read at once by a second write: the state above is only known at the next render.
  const isUnderWay = useRef(false);
  async function send(
    write: () => Promise<ForecastSaleWritten>,
  ): Promise<Sent<ForecastSaleWritten, ErrorDto> | undefined> {
    if (isUnderWay.current) {
      return undefined;
    }
    isUnderWay.current = true;
    setIsSending(true);
    const done = await sent(() => answerOrError(write()));
    isUnderWay.current = false;
    setIsSending(false);
    return done;
  }
  return { isSending, send };
}

/** The lines of a basket or a market as the core holds them, given back as typed. */
export function linesGiven(
  lines: readonly {
    readonly id: string;
    readonly product: ProductLineGiven["product"];
    readonly quantity: string;
  }[],
): ProductLineGiven[] {
  return lines.map(({ id, product, quantity }) => ({ id, product, quantity }));
}

/** A sale by visitors and a basket as the core holds it, given back as typed. */
export function visitorsGiven(way: VisitorsAndBasketShown): SaleWayGiven & {
  readonly kind: "visitors_and_basket";
} {
  return {
    kind: "visitors_and_basket",
    visitorsInWinter: way.visitorsInWinter,
    visitorsInSummer: way.visitorsInSummer,
    basket: linesGiven(way.basket),
  };
}

/** An amount over the year as the core holds it, given back as typed. */
export function amountGiven(way: AmountOverTheYearShown): SaleWayGiven & {
  readonly kind: "amount_over_the_year";
} {
  return {
    kind: "amount_over_the_year",
    amount: way.amount,
    shares: [...way.shares],
    hoursPer100Euros: way.hoursPer100Euros,
    lastYearShares: way.lastYearShares === null ? null : [...way.lastYearShares],
  };
}

/**
 * A sale by market as the core holds it, given back as typed, its one amount `null` for none and
 * its cost rate `null`, the core keeping the exact rate its field shows only to the unit.
 */
export function marketGiven(way: ByMarketShown): SaleWayGiven & { readonly kind: "by_market" } {
  return {
    kind: "by_market",
    pieces: linesGiven(way.pieces),
    oneAmount: way.oneAmount === null ? null : { amount: way.oneAmount, costRate: null },
    placement: way.placement,
    markets: [...way.markets],
  };
}

/** A gathering as the core holds it, given back as typed. */
export function gatheringGiven(way: GatheringShown): SaleWayGiven & { readonly kind: "gathering" } {
  return {
    kind: "gathering",
    pricePerPerson: way.pricePerPerson,
    peopleInWinter: way.peopleInWinter,
    peopleInSummer: way.peopleInSummer,
    formulaId: way.formulaId,
    dates: [...way.dates],
    hoursPerDate: way.hoursPerDate,
    helper:
      way.helper === null
        ? null
        : {
            name: way.helper.name,
            description: way.helper.description,
            costPerDate: way.helper.costPerDate,
          },
  };
}
