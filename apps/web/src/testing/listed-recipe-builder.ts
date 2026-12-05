import type { NestedRecipe, Quantity, Ratio } from "../api/bindings.ts";

/**
 * A ratio as the core answers it, in lowest terms, its two whole numbers written as texts:
 * `aRatio("3", "2")` for 1,5.
 */
export function aRatio(numerator: string, denominator = "1"): Ratio {
  return { numerator, denominator };
}

/** A quantity as the core answers it: `aQuantity(aRatio("6", "5"), "kilogram")` for 1,2 kg. */
export function aQuantity(value: Ratio, unit: Quantity["unit"]): Quantity {
  return { value, unit };
}

/** A recipe as a line of another names it (`NestedRecipe`), with the category it is in. */
export type ListedRecipe = NestedRecipe & { readonly categoryId: string | null };

/**
 * An example recipe with its category, valid as it is: the tart of
 * the mockups, a batch of 12 pieces, in no category.
 * `aListedRecipe().named("Pâte sucrée").yielding(aRatio("6", "5"), "kilogram").inCategory(BASES).build()`.
 */
export function aListedRecipe(): ListedRecipeBuilder {
  return new ListedRecipeBuilder();
}

class ListedRecipeBuilder {
  #recipe: ListedRecipe = {
    id: "00000000-0000-4000-8000-0000000007a1",
    name: "Tartelette citron meringuée",
    yield: aQuantity(aRatio("12"), "piece"),
    yieldNoun: "pièces",
    categoryId: null,
    icon: "tarte",
  };

  withId(id: string): this {
    this.#recipe = { ...this.#recipe, id };
    return this;
  }

  named(name: string): this {
    this.#recipe = { ...this.#recipe, name };
    return this;
  }

  /** The yield: a ratio as the core answers it, in a unit, with the noun of a piece in pieces. */
  yielding(value: Ratio, unit: Quantity["unit"], noun: string | null = null): this {
    this.#recipe = { ...this.#recipe, yield: aQuantity(value, unit), yieldNoun: noun };
    return this;
  }

  inCategory({ id }: { readonly id: string }): this {
    this.#recipe = { ...this.#recipe, categoryId: id };
    return this;
  }

  build(): ListedRecipe {
    return this.#recipe;
  }
}
