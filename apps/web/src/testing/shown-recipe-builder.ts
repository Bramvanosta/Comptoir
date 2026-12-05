import type { ShownRecipe } from "../api/bindings.ts";

/**
 * An example recipe as the command `listRecipes` answers it, each value written by the core,
 * valid as it is: the lemon tartlet of the mockup, 12 pieces at 0,77 € a piece, its cost complete.
 * `aShownRecipe().named("Pâte sucrée").ofBatch("1,2 kg").costing("4,61 €", "/ kg").build()`.
 */
export function aShownRecipe(): ShownRecipeBuilder {
  return new ShownRecipeBuilder();
}

class ShownRecipeBuilder {
  #recipe: ShownRecipe = {
    id: "00000000-0000-4000-8000-0000000007a1",
    name: "Tartelette citron meringuée",
    icon: "tarte",
    batchShown: "12 pièces",
    cost: { amountShown: "0,77 €", perShown: "/ pièce", missingShown: null, atLeastShown: null },
  };

  withId(id: string): this {
    this.#recipe = { ...this.#recipe, id };
    return this;
  }

  named(name: string): this {
    this.#recipe = { ...this.#recipe, name };
    return this;
  }

  /** The key of its icon in the catalogue: `tarte`, `flan`, `layers`. */
  withIcon(icon: string): this {
    this.#recipe = { ...this.#recipe, icon };
    return this;
  }

  /** The batch, written: `12 pièces`, `8 parts`, `1,2 kg`. */
  ofBatch(batchShown: string): this {
    this.#recipe = { ...this.#recipe, batchShown };
    return this;
  }

  /** The cost per unit for the reference quantity of the yield, written: `4,61 €`, `/ kg`. */
  costing(amountShown: string, perShown: string): this {
    const missingShown = this.#recipe.cost?.missingShown ?? null;
    const atLeastShown = this.#recipe.cost?.atLeastShown ?? null;
    this.#recipe = { ...this.#recipe, cost: { amountShown, perShown, missingShown, atLeastShown } };
    return this;
  }

  /** What the cost misses, written: `1 ingrédient sans prix`, and the `au moins` before it. */
  missing(missingShown: string): this {
    const { amountShown, perShown } = this.#recipe.cost ?? {
      amountShown: "0,77 €",
      perShown: "/ pièce",
    };
    this.#recipe = {
      ...this.#recipe,
      cost: { amountShown, perShown, missingShown, atLeastShown: "au moins" },
    };
    return this;
  }

  /** No cost: a recipe created between the read of the recipes and that of their costs. */
  withoutACost(): this {
    this.#recipe = { ...this.#recipe, cost: null };
    return this;
  }

  build(): ShownRecipe {
    return this.#recipe;
  }
}
