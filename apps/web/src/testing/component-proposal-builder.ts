import type { IngredientProposal, Ratio, RecipeProposal, Unit } from "../api/bindings.ts";
import { aQuantity, aRatio } from "./listed-recipe-builder.ts";

type Reference = "kilogram" | "litre" | "piece";

const EXAMPLE_OFFER_ID = "00000000-0000-4000-8000-0000000006b9";

/** Every unit, the gram first, as the core answers them for an article dosed in grams. */
const UNITS_OF_GRAMS: readonly Unit[] = ["gram", "kilogram", "millilitre", "litre", "piece"];

/**
 * An example ingredient as the core proposes it (`listComponentProposals`), valid as it is: the
 * lemon of the mockup, its icon the lemon, dosed in grams, 3,20 € a kilogram, written
 * `3,20 € / kg`, not in the recipe, typed in any unit, the gram first.
 * `anIngredientProposal().named("Citron vert").withoutPrice().inTheRecipe().build()`.
 */
export function anIngredientProposal(): IngredientProposalBuilder {
  return new IngredientProposalBuilder();
}

class IngredientProposalBuilder {
  #proposal: IngredientProposal = {
    kind: "ingredient",
    id: "00000000-0000-4000-8000-0000000006a7",
    name: "Citron jaune",
    type: "ingredient",
    icon: "citron",
    unit: "gram",
    unitPrice: {
      outcome: "priced",
      amount: aRatio("16", "5"),
      per: aQuantity(aRatio("1"), "kilogram"),
      offerId: EXAMPLE_OFFER_ID,
      priceDate: "2026-11-17",
    },
    unitPriceShown: "3,20\u00a0€ / kg",
    isInTheRecipe: false,
    units: [...UNITS_OF_GRAMS],
  };

  withId(id: string): this {
    this.#proposal = { ...this.#proposal, id };
    return this;
  }

  named(name: string): this {
    this.#proposal = { ...this.#proposal, name };
    return this;
  }

  /** Dosed in a unit, with the units the core answers a quantity of it may be typed in. */
  dosedIn(unit: Unit, units: readonly Unit[]): this {
    this.#proposal = { ...this.#proposal, unit, units: [...units] };
    return this;
  }

  /** Its icon, a key of the catalogue. */
  withIcon(icon: string): this {
    this.#proposal = { ...this.#proposal, icon };
    return this;
  }

  /** Without a unit price: its article has no offer. */
  withoutPrice(): this {
    this.#proposal = {
      ...this.#proposal,
      unitPrice: { outcome: "not_priced", reason: "no_offer" },
      unitPriceShown: null,
    };
    return this;
  }

  inTheRecipe(): this {
    this.#proposal = { ...this.#proposal, isInTheRecipe: true };
    return this;
  }

  build(): IngredientProposal {
    return this.#proposal;
  }
}

/**
 * An example recipe as the core proposes it (`listComponentProposals`), valid as it is: the lemon
 * curd of the mockup, a batch of 1,5 kg, in no category, 10,25 € a kilogram, written
 * `10,25 € / kg`, its cost complete, not in the recipe, typed in kilograms or grams.
 * `aRecipeProposal().inCategory(BASES).inTheRecipe().build()`.
 */
export function aRecipeProposal(): RecipeProposalBuilder {
  return new RecipeProposalBuilder();
}

class RecipeProposalBuilder {
  #proposal: RecipeProposal = {
    kind: "recipe",
    id: "00000000-0000-4000-8000-0000000007b1",
    name: "Crème citron",
    yield: aQuantity(aRatio("3", "2"), "kilogram"),
    yieldNoun: null,
    categoryId: null,
    icon: "creme",
    costPerUnit: { amount: aRatio("41", "4"), per: aQuantity(aRatio("1"), "kilogram") },
    costIsComplete: true,
    costPerUnitShown: "10,25\u00a0€ / kg",
    isInTheRecipe: false,
    units: ["kilogram", "gram"],
  };

  withId(id: string): this {
    this.#proposal = { ...this.#proposal, id };
    return this;
  }

  named(name: string): this {
    this.#proposal = { ...this.#proposal, name };
    return this;
  }

  /**
   * The yield: a ratio as the core answers it, in a unit, with the units the core answers a
   * quantity of it may be typed in, and the noun of a piece in pieces.
   */
  yielding(value: Ratio, unit: Unit, units: readonly Unit[], noun: string | null = null): this {
    this.#proposal = {
      ...this.#proposal,
      yield: aQuantity(value, unit),
      yieldNoun: noun,
      units: [...units],
    };
    return this;
  }

  inCategory({ id }: { readonly id: string }): this {
    this.#proposal = { ...this.#proposal, categoryId: id };
    return this;
  }

  /**
   * The cost per unit: an amount in euros as the core answers it, a ratio, for one of the unit,
   * and that cost as the core writes it, `10,25 € / kg`.
   */
  costing(amount: Ratio, per: Reference, shown: string): this {
    this.#proposal = {
      ...this.#proposal,
      costPerUnit: { amount, per: aQuantity(aRatio("1"), per) },
      costPerUnitShown: shown,
    };
    return this;
  }

  /** A cost that misses something, its cost per unit an at least, as the core writes it. */
  incomplete(shown: string): this {
    this.#proposal = { ...this.#proposal, costIsComplete: false, costPerUnitShown: shown };
    return this;
  }

  inTheRecipe(): this {
    this.#proposal = { ...this.#proposal, isInTheRecipe: true };
    return this;
  }

  build(): RecipeProposal {
    return this.#proposal;
  }
}
