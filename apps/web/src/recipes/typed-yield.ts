import type { TFunction } from "i18next";
import type { InvalidInput, TypedQuantity } from "../api/bindings.ts";
import { refusedArgument } from "../api/desktop-client.ts";

/** The unit of the yield of a recipe. */
export type Unit = TypedQuantity["unit"];

/** The units of a yield, in the order a form lists them. */
export const UNITS: readonly Unit[] = ["piece", "gram", "kilogram", "millilitre", "litre"];
export const isUnit = (value: string): value is Unit => UNITS.some((unit) => unit === value);
export const PIECE: Unit = "piece";

/** What a person typed and chose for the yield of a recipe. */
export type TypedYield = {
  readonly quantity: string;
  readonly unit: Unit;
  readonly noun: string;
};

/** The fields of a yield a refusal is said on. */
export type YieldField = "quantity" | "noun";

/** A yield as the core takes it: the quantity as typed, and the noun of a piece in pieces. */
export type YieldBody = { readonly yield: TypedQuantity; readonly yieldNoun?: string };

/** The yield as it was typed, the noun sent with a yield in pieces alone: no other yield has one. */
export function yieldOf(typed: TypedYield): YieldBody {
  const yielded = { value: typed.quantity, unit: typed.unit };
  return typed.unit === PIECE ? { yield: yielded, yieldNoun: typed.noun } : { yield: yielded };
}

/**
 * What is said on the field of a yield the core refused, by the field it names and why: nothing
 * typed, or something it does not take. `undefined` for a field that is not of the yield.
 */
export function yieldRefusalOf(
  t: TFunction,
  refused: InvalidInput,
): Partial<Record<YieldField, string>> | undefined {
  const isEmpty = refused.reason === "empty";
  switch (refusedArgument(refused)) {
    case "yield":
      return {
        quantity: t(isEmpty ? "recipes.yield.quantityMissing" : "recipes.yield.quantityRefused"),
      };
    case "yieldNoun":
      return { noun: t(isEmpty ? "recipes.yield.nounMissing" : "recipes.yield.nounRefused") };
    default:
      return undefined;
  }
}
