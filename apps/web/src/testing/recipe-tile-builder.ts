import type { ShownRecipeTile, TileOfARecipe } from "../api/bindings.ts";

/** A tile as the core writes it, without a rate nor a foot: a base's, or a test's own. */
const PLAIN_TILE: Omit<ShownRecipeTile, "recipeId"> = {
  onTheChannel: "base",
  costShown: "0,77 €",
  amountShown: "0,77 €",
  perShown: "/ pièce",
  unitShown: "pièce",
  isIncomplete: false,
  soldAtShown: null,
  marginSaid: null,
  rate: null,
  footShown: null,
  isFootAWarning: false,
  isToLookAt: false,
};

/**
 * An example recipe as the command `listRecipes` answers it (CPT-14.4), each value written by the
 * core, valid as it is: the lemon tartlet of the mockup, 12 pieces at 0,77 € a piece, its tile
 * without a rate nor a foot. `aRecipeTile().named("Pâte sucrée").ofBatch("1,2 kg").costing("4,61
 * €", "/ kg").build()`.
 */
export function aRecipeTile(): RecipeTileBuilder {
  return new RecipeTileBuilder();
}

class RecipeTileBuilder {
  #recipe: TileOfARecipe = {
    id: "00000000-0000-4000-8000-0000000007a1",
    name: "Tartelette citron meringuée",
    icon: "tarte",
    batchShown: "12 pièces",
    tile: { recipeId: "00000000-0000-4000-8000-0000000007a1", ...PLAIN_TILE },
  };

  #withTile(tile: Partial<ShownRecipeTile>): this {
    const { tile: before } = this.#recipe;
    this.#recipe = {
      ...this.#recipe,
      tile: { ...(before ?? { recipeId: this.#recipe.id, ...PLAIN_TILE }), ...tile },
    };
    return this;
  }

  withId(id: string): this {
    this.#recipe = { ...this.#recipe, id };
    return this.#recipe.tile === null ? this : this.#withTile({ recipeId: id });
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
    return this.#withTile({ amountShown, costShown: amountShown, perShown });
  }

  /**
   * What the cost misses, as the foot says it: `Au moins : Purée exemple, aucune offre`; the rate
   * reads `incomplet` and the recipe is to look at.
   */
  missing(footShown: string): this {
    return this.#withTile({
      isIncomplete: true,
      rate: { rateShown: "incomplet", state: "incomplete", rateDrawn: null, targetDrawn: null },
      footShown,
      isFootAWarning: true,
      isToLookAt: true,
    });
  }

  /** No tile: a recipe created between the read of the recipes and that of their costs. */
  withoutACost(): this {
    this.#recipe = { ...this.#recipe, tile: null };
    return this;
  }

  build(): TileOfARecipe {
    return this.#recipe;
  }
}
