import type { ArticleOnItsPage as Article, ShownVariant, ShownWeight } from "../api/bindings.ts";

/**
 * An example article as the command `readArticle` answers it, valid as it is: the butter of the
 * mockup, an ingredient dosed in grams, its quantities typed in kilograms, without a conversion
 * and able to hold both. What the core says of an article dosed otherwise is given as it says it:
 * `anArticle().dosedIn("piece").typedIn("piece").holding(["pieceWeight"]).build()`.
 */
export function anArticle(): ArticleBuilder {
  return new ArticleBuilder();
}

class ArticleBuilder {
  #article: Article = {
    id: "00000000-0000-4000-8000-0000000007a1",
    name: "Beurre doux 82 %",
    type: "ingredient",
    icon: "beurre",
    unit: "gram",
    pieceWeight: null,
    litreWeight: null,
    referenceUnit: "kilogram",
    conversions: ["pieceWeight", "litreWeight"],
    variants: [],
    facts: null,
  };

  withId(id: string): this {
    this.#article = { ...this.#article, id };
    return this;
  }

  named(name: string): this {
    this.#article = { ...this.#article, name };
    return this;
  }

  ofType(type: Article["type"]): this {
    this.#article = { ...this.#article, type };
    return this;
  }

  dosedIn(unit: Article["unit"]): this {
    this.#article = { ...this.#article, unit };
    return this;
  }

  /** The unit the core says the quantities of the article are typed in. */
  typedIn(referenceUnit: Article["referenceUnit"]): this {
    this.#article = { ...this.#article, referenceUnit };
    return this;
  }

  /** The conversions the core says the article can hold. */
  holding(conversions: Article["conversions"]): this {
    this.#article = { ...this.#article, conversions };
    return this;
  }

  weighingAPiece(pieceWeight: ShownWeight): this {
    this.#article = { ...this.#article, pieceWeight };
    return this;
  }

  weighingALitre(litreWeight: ShownWeight): this {
    this.#article = { ...this.#article, litreWeight };
    return this;
  }

  /** Its variants, as the core orders them: the one for the article first. */
  withVariants(variants: readonly ShownVariant[]): this {
    this.#article = { ...this.#article, variants: [...variants] };
    return this;
  }

  build(): Article {
    return this.#article;
  }
}
