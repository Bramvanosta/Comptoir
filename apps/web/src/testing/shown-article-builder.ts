import type {
  ArticleType,
  NoUnitPriceKind,
  ShownArticle,
  ShownUnitPrice,
} from "../api/bindings.ts";

/**
 * A unit price as the core writes it, from the whole (`9,40 € / kg`) and its day (`12 nov.
 * 2026`): the same apart, as the core writes them, the day without its year in 2026, the year of
 * the examples' today, and how many days before today it is: 30 by default, a price not old yet.
 */
export function pricedUnit(shown: string, since: string, daysOld = 30): ShownUnitPrice {
  const [amountShown = shown, referenceUnitShown = ""] = shown.split(" / ");
  return {
    outcome: "priced",
    shown,
    since,
    amountShown,
    referenceUnitShown,
    sinceBeside: since.replace(/ 2026$/u, ""),
    daysOld,
    sinceShown: `depuis le ${since.replace(/ 2026$/u, "")}`,
  };
}

/**
 * An example article as the command `listArticles` answers it, each value written by the core,
 * valid as it is: the flour, an ingredient with one offer, a bag of 25 kg from the mill, priced
 * 0,92 € per kilogram from 3 November 2026.
 * `aShownArticle().named("Citron vert").withoutAnOffer().build()`.
 */
export function aShownArticle(): ShownArticleBuilder {
  return new ShownArticleBuilder();
}

class ShownArticleBuilder {
  #article: ShownArticle = {
    id: "00000000-0000-4000-8000-0000000006a1",
    name: "Farine T55",
    type: "ingredient",
    icon: "farine",
    offerCount: 1,
    offersShown: "1 offre",
    variantCount: 0,
    variantsShown: null,
    preferredOffer: {
      supplierName: "Minoterie exemple",
      packName: "sac",
      packSize: "25 kg",
      variantName: null,
    },
    unitPrice: pricedUnit("0,92 € / kg", "3 nov. 2026"),
    allergensShown: { shown: "Gluten (blé)", tone: "plain" },
    energyShown: "349 kcal",
    toComplete: false,
  };

  withId(id: string): this {
    this.#article = { ...this.#article, id };
    return this;
  }

  named(name: string): this {
    this.#article = { ...this.#article, name };
    return this;
  }

  /** The key of its icon in the catalogue: `beurre`. */
  withIcon(icon: string): this {
    this.#article = { ...this.#article, icon };
    return this;
  }

  ofType(type: ArticleType): this {
    this.#article = { ...this.#article, type };
    return this;
  }

  /**
   * The preferred offer, its pack size written (`1 kg`), and how many offers the article has,
   * written as the core writes them (`3 offres`).
   */
  offeredBy(supplierName: string, packSize: string, packName: string | null, offerCount = 1): this {
    this.#article = {
      ...this.#article,
      offerCount,
      offersShown: `${offerCount} ${offerCount >= 2 ? "offres" : "offre"}`,
      preferredOffer: { supplierName, packName, packSize, variantName: null },
    };
    return this;
  }

  /**
   * Its variants counted as the core writes them (`3 variantes`), and the variant of its preferred
   * offer, which the detail of the offer starts with.
   */
  withVariants(variantCount: number, variantName: string): this {
    const { preferredOffer } = this.#article;
    this.#article = {
      ...this.#article,
      variantCount,
      variantsShown: `${variantCount} variantes`,
      preferredOffer: preferredOffer === null ? null : { ...preferredOffer, variantName },
    };
    return this;
  }

  /** The unit price for the reference quantity and the day of its price, written: `9,40 € / kg`. */
  pricedAt(shown: string, since: string, daysOld?: number): this {
    this.#article = { ...this.#article, unitPrice: pricedUnit(shown, since, daysOld) };
    return this;
  }

  withoutAnOffer(): this {
    this.#article = {
      ...this.#article,
      offerCount: 0,
      offersShown: "0 offre",
      preferredOffer: null,
      unitPrice: { outcome: "not_priced", reason: "no_offer" },
    };
    return this;
  }

  /** No unit price, for one of the reasons a preferred offer gives. */
  notPriced(reason: Exclude<NoUnitPriceKind, "no_offer">): this {
    this.#article = { ...this.#article, unitPrice: { outcome: "not_priced", reason } };
    return this;
  }

  build(): ShownArticle {
    return this.#article;
  }
}
