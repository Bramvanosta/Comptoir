import type { Quantity, Unit } from "../api/bindings.ts";

/** A quantity of a whole number of a unit, as the core answers it. */
export function quantityOf(value: number, unit: Unit): Quantity {
  return { value: { numerator: `${value}`, denominator: "1" }, unit };
}
