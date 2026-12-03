import type { Category } from "../api/bindings.ts";

/**
 * An example category of recipes as the core answers it, valid as it is: the tarts of the mockups,
 * gold with the citrus. `aCategory().named("Bases").coloured("lavender").withIcon("layers").build()`.
 */
export function aCategory(): CategoryBuilder {
  return new CategoryBuilder();
}

class CategoryBuilder {
  #category: Category = {
    id: "00000000-0000-4000-8000-0000000005c1",
    name: "Tartes et flans",
    colour: "gold",
    icon: "citrus",
  };

  withId(id: string): this {
    this.#category = { ...this.#category, id };
    return this;
  }

  named(name: string): this {
    this.#category = { ...this.#category, name };
    return this;
  }

  coloured(colour: Category["colour"]): this {
    this.#category = { ...this.#category, colour };
    return this;
  }

  withIcon(icon: Category["icon"]): this {
    this.#category = { ...this.#category, icon };
    return this;
  }

  build(): Category {
    return this.#category;
  }
}
