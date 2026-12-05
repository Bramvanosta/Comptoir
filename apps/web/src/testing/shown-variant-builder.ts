import type { ShownVariant, ShownWeight } from "../api/bindings.ts";

/**
 * An example variant of an article as the commands of its page answer it, each value written by
 * the core, valid as it is: the dark chocolate at 64 %, the variant for the article, with two
 * offers, at 13,95 € per kilogram, weighing as its article.
 * `aShownVariant().withId(SEVENTY).named("70 %").notForTheArticle().offering(1).pricedAt("19,40 € / kg").build()`.
 */
export function aShownVariant(): ShownVariantBuilder {
  return new ShownVariantBuilder();
}

class ShownVariantBuilder {
  #variant: ShownVariant = {
    id: "00000000-0000-4000-8000-0000000009a1",
    name: "64 %",
    offerCount: 2,
    offersShown: "2 offres",
    isForTheArticle: true,
    pieceWeight: null,
    litreWeight: null,
    unitPrice: "13,95 € / kg",
  };

  withId(id: string): this {
    this.#variant = { ...this.#variant, id };
    return this;
  }

  named(name: string): this {
    this.#variant = { ...this.#variant, name };
    return this;
  }

  notForTheArticle(): this {
    this.#variant = { ...this.#variant, isForTheArticle: false };
    return this;
  }

  /** How many offers it has, written as the core writes them: `aucune offre`, `1 offre`. */
  offering(offerCount: number): this {
    const offersShown =
      offerCount === 0 ? "aucune offre" : `${offerCount} ${offerCount >= 2 ? "offres" : "offre"}`;
    this.#variant = {
      ...this.#variant,
      offerCount,
      offersShown,
      ...(offerCount === 0 ? { unitPrice: null } : {}),
    };
    return this;
  }

  /** The unit price of the article at its preferred offer, written, `null` for none. */
  pricedAt(unitPrice: string | null): this {
    this.#variant = { ...this.#variant, unitPrice };
    return this;
  }

  weighingALitre(litreWeight: ShownWeight): this {
    this.#variant = { ...this.#variant, litreWeight };
    return this;
  }

  build(): ShownVariant {
    return this.#variant;
  }
}
