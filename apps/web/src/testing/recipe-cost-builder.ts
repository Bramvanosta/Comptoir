import type {
  ComponentOnItsPage,
  DatedPriceOnItsPage,
  MissingOfALine,
  MissingOnItsPage,
  RecipeCostOnItsPage,
} from "../api/bindings.ts";

type Named = { readonly id: string; readonly name: string };
type Line = RecipeCostOnItsPage["lines"][number];
type Part = RecipeCostOnItsPage["parts"][number];

/**
 * The share of a line as the core writes it: in whole percent, then where its part of the bar
 * starts and how wide it is, on a bar of 100. `["67 %", "0", "66.85"]`.
 */
export type LineShare = readonly [shown: string, drawnStart: string, drawnWidth: string];

// The identifiers of the example articles a cost misses, the last digits their place.
const EXAMPLE_ARTICLE_ID = "00000000-0000-4000-8000-000000006";

/**
 * An example material cost as the command `readRecipeCost` answers it, each value written by the
 * core, valid as it is: complete, of the tart of the mockups, 0,77 € a piece and 9,24 € the batch
 * of 12, a total that differs from the cost per unit so that a screen that shows one for the other
 * fails.
 * `aRecipeCost().of(TART).perUnit("0,77 €", "par pièce").missingAPrice("Citron vert").incomplete().build()`.
 */
export function aRecipeCost(): RecipeCostBuilder {
  return new RecipeCostBuilder();
}

class RecipeCostBuilder {
  #recipe: Named = {
    id: "00000000-0000-4000-8000-0000000007a1",
    name: "Tartelette citron meringuée",
  };
  #perUnitShown = "0,77 €";
  #perShown = "par pièce";
  #totalShown = "9,24 €";
  #atLeastShown: string | null = null;
  #isIncomplete = false;
  #sharesShown = "";
  #lines: readonly Line[] = [];
  #parts: readonly Part[] = [];
  #missing: readonly MissingOnItsPage[] = [];
  #datedPrices: readonly DatedPriceOnItsPage[] = [];
  #ingredientsWeightShown: string | null = null;

  /** The recipe costed. */
  of(recipe: Named): this {
    this.#recipe = { id: recipe.id, name: recipe.name };
    return this;
  }

  /** The cost per unit written, and the unit it is for: `0,77 €`, `par pièce`. */
  perUnit(perUnitShown: string, perShown: string): this {
    this.#perUnitShown = perUnitShown;
    this.#perShown = perShown;
    return this;
  }

  /** The cost of the batch written: `9,20 €`, `au moins 9,20 €`. */
  totalling(totalShown: string): this {
    this.#totalShown = totalShown;
    return this;
  }

  /**
   * The cost said incomplete, as the core says it when the cost misses something, with what it
   * writes before the cost per unit: `au moins`.
   */
  incomplete(atLeastShown = "au moins"): this {
    this.#isIncomplete = true;
    this.#atLeastShown = atLeastShown;
    return this;
  }

  /** The shares of the bar said for assistive technology: `Crème citron 67 %, Beurre doux 2 %`. */
  sayingTheShares(sharesShown: string): this {
    this.#sharesShown = sharesShown;
    return this;
  }

  /**
   * The line of a component priced, in the order given, its cost written; with a share, its part
   * of the bar too, after the parts given before, named by its article or its recipe.
   */
  withLine(component: ComponentOnItsPage, costShown: string, share: LineShare | null = null): this {
    this.#lines = [...this.#lines, { componentId: component.id, outcome: "priced", costShown }];
    if (share !== null) {
      const name =
        component.kind === "ingredient" ? component.ingredient.name : component.recipe.name;
      this.#parts = [...this.#parts, partOf(component.id, name, costShown, share)];
    }
    return this;
  }

  /** The other lines together, the last part of the bar: `19 autres composants`. */
  withTheOthers(name: string, costShown: string, share: LineShare): this {
    this.#parts = [...this.#parts, partOf(null, name, costShown, share)];
    return this;
  }

  /** The line of a component without a cost, in the order given, with what it misses. */
  withMissingLine(component: ComponentOnItsPage, misses: MissingOfALine = "price"): this {
    this.#lines = [...this.#lines, { componentId: component.id, outcome: "missing", misses }];
    return this;
  }

  /**
   * An article the cost misses, its name or the article itself as a component names it, and what
   * the core says of it: `aucun prix`, `poids d'un litre manquant (dans Crème citron)`.
   */
  missing(article: string | Named, saidShown: string): this {
    this.#missing = [...this.#missing, { article: this.#articleNamed(article), saidShown }];
    return this;
  }

  /**
   * A purchase price the cost is costed at, on the line of the component given: its article, its
   * day beside today (`28 juil.`), how many days before today it is, and the nested recipes down
   * to the one that holds it (`Pâte sucrée`), none for an ingredient of the recipe.
   */
  datedPrice(
    component: ComponentOnItsPage,
    article: Named,
    dayShown: string,
    daysOld: number,
    throughShown: string | null = null,
  ): this {
    this.#datedPrices = [
      ...this.#datedPrices,
      { componentId: component.id, article, throughShown, dayShown, daysOld },
    ];
    return this;
  }

  /**
   * The total weight of the ingredients written, with the components it is without:
   * `1,24 kg`, `850 g, sans 1 composant`; none unless given.
   */
  weighing(ingredientsWeightShown: string): this {
    this.#ingredientsWeightShown = ingredientsWeightShown;
    return this;
  }

  #articleNamed(article: string | Named): Named {
    if (typeof article !== "string") {
      return { id: article.id, name: article.name };
    }
    const id = `${EXAMPLE_ARTICLE_ID}${String(this.#missing.length).padStart(3, "0")}`;
    return { id, name: article };
  }

  build(): RecipeCostOnItsPage {
    return {
      recipeId: this.#recipe.id,
      totalShown: this.#totalShown,
      perUnitShown: this.#perUnitShown,
      atLeastShown: this.#atLeastShown,
      perShown: this.#perShown,
      isIncomplete: this.#isIncomplete,
      sharesShown: this.#sharesShown,
      parts: [...this.#parts],
      lines: [...this.#lines],
      missing: [...this.#missing],
      datedPrices: [...this.#datedPrices],
      ingredientsWeightShown: this.#ingredientsWeightShown,
    };
  }
}

function partOf(
  componentId: string | null,
  name: string,
  costShown: string,
  [shown, drawnStart, drawnWidth]: LineShare,
): Part {
  return { componentId, name, costShown, share: { shown, drawnStart, drawnWidth } };
}
