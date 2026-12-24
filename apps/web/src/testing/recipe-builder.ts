import type {
  ArticleType,
  ComponentOnItsPage,
  NestedRecipe as NestedByTheCore,
  RecipeOnItsPage,
  StepOnItsPage,
  Unit,
} from "../api/bindings.ts";

type Named = { readonly id: string; readonly name: string };
/** An article as a component names it: its identifier, its name and the unit it is dosed in. */
export type ArticleOfAComponent = Named & { readonly unit: Unit; readonly icon?: string };
/** A recipe as a component nests it: its identifier, its name and its yield. */
export type NestedRecipe = Named &
  Pick<NestedByTheCore, "yield" | "yieldNoun"> &
  Partial<Pick<NestedByTheCore, "icon">>;

/**
 * The quantity of a line as the core writes it: its value, its unit and the unit written for that
 * value, `["600", "gram", "g"]`, `["1", "piece", "pièce"]`.
 */
export type LineQuantity = readonly [value: string, unit: Unit, unitShown: string];

// The identifiers of the example components, the last digits their place in the recipe.
const EXAMPLE_COMPONENT_ID = "00000000-0000-4000-8000-0000000008";

/**
 * What a line may carry beside its quantity, as the core answers it: a note, for an ingredient a
 * loss written and the type of its article (an ingredient unless told otherwise), for a nested
 * recipe its category (none unless told otherwise), and whether minus can take a nudge, which it
 * can unless told otherwise.
 */
type Extras = {
  readonly note?: string;
  readonly lossValue?: string;
  /** The offer the ingredient is pinned on, none for the preferred one. */
  readonly offerId?: string;
  /** The variant of its article the ingredient asks for, by its name, none for any. */
  readonly variant?: Named;
  readonly type?: ArticleType;
  readonly category?: { readonly id: string };
  readonly canNudgeDown?: boolean;
  /** Said when the component is on demand, out of the cost: `sur demande, hors coût`. */
  readonly onDemandShown?: string;
};

/**
 * An example recipe as the command `readRecipe` answers it, each value written by the core, valid
 * as it is: the tart of the mockups, a batch of 12 pieces, in no category, without a component.
 * Its components are added in their order, each with an identifier of its place.
 * `aRecipe().inCategory(TARTS).withIngredient(BUTTER, ["20", "gram", "g"], { note: "pour les moules" }).build()`.
 */
export function aRecipe(): RecipeBuilder {
  return new RecipeBuilder();
}

class RecipeBuilder {
  #recipe: RecipeOnItsPage = {
    id: "00000000-0000-4000-8000-0000000007a1",
    name: "Tartelette citron meringuée",
    yieldValue: "12",
    yieldUnit: "piece",
    yieldNoun: "pièces",
    batchShown: "12 pièces",
    pieceWeightAfterBaking: null,
    withoutNutritionValues: false,
    categoryId: null,
    icon: "tarte",
    componentsShown: "0",
    components: [],
    steps: [],
    stepTotals: null,
  };

  withId(id: string): this {
    this.#recipe = { ...this.#recipe, id };
    return this;
  }

  named(name: string): this {
    this.#recipe = { ...this.#recipe, name };
    return this;
  }

  /**
   * The yield as the core writes it: its value, its unit, the batch written and the noun of a
   * piece in pieces. `yielding("1,5", "kilogram", "1,5 kg")`.
   */
  yielding(
    yieldValue: string,
    yieldUnit: Unit,
    batchShown: string,
    noun: string | null = null,
  ): this {
    this.#recipe = { ...this.#recipe, yieldValue, yieldUnit, batchShown, yieldNoun: noun };
    return this;
  }

  /**
   * What a piece weighs after baking, in grams, as its field holds it, and the batch the core
   * writes with it. `weighing("70", "10 pièces de 70 g")`.
   */
  weighing(value: string, batchShown: string): this {
    this.#recipe = {
      ...this.#recipe,
      pieceWeightAfterBaking: { value, unit: "gram" },
      batchShown,
    };
    return this;
  }

  /** Marked without nutrition values, as an infusion is. */
  withoutNutritionValues(): this {
    this.#recipe = { ...this.#recipe, withoutNutritionValues: true };
    return this;
  }

  inCategory({ id }: { readonly id: string }): this {
    this.#recipe = { ...this.#recipe, categoryId: id };
    return this;
  }

  /** An ingredient last: the article, its quantity written, a note, a loss written. */
  withIngredient(article: ArticleOfAComponent, quantity: LineQuantity, extras: Extras = {}): this {
    return this.#with({
      id: this.#nextComponentId(),
      kind: "ingredient",
      ingredient: {
        id: article.id,
        name: article.name,
        unit: article.unit,
        icon: article.icon ?? "wheat",
      },
      type: extras.type ?? "ingredient",
      quantity: lineQuantity(quantity),
      canNudgeDown: extras.canNudgeDown ?? true,
      note: extras.note ?? null,
      lossValue: extras.lossValue ?? null,
      offerId: extras.offerId ?? null,
      variant: extras.variant ?? null,
      onDemandShown: extras.onDemandShown ?? null,
    });
  }

  /** A nested recipe last, with its quantity written, and a note. */
  withRecipe(recipe: NestedRecipe, quantity: LineQuantity, extras: Extras = {}): this {
    return this.#with({
      id: this.#nextComponentId(),
      kind: "recipe",
      recipe: {
        id: recipe.id,
        name: recipe.name,
        yield: recipe.yield,
        yieldNoun: recipe.yieldNoun,
        icon: recipe.icon ?? "chef-hat",
      },
      categoryId: extras.category?.id ?? null,
      quantity: lineQuantity(quantity),
      canNudgeDown: extras.canNudgeDown ?? true,
      note: extras.note ?? null,
      onDemandShown: extras.onDemandShown ?? null,
    });
  }

  #nextComponentId(): string {
    return `${EXAMPLE_COMPONENT_ID}${String(this.#recipe.components.length + 1).padStart(2, "0")}`;
  }

  #with(component: ComponentOnItsPage): this {
    this.#recipe = { ...this.#recipe, components: [...this.#recipe.components, component] };
    return this;
  }

  /** How many components the heading counts, written: `5`. */
  counting(componentsShown: string): this {
    this.#recipe = { ...this.#recipe, componentsShown };
    return this;
  }

  /**
   * The steps, in their order, each as the core writes it: `aStep("1", "Abaisser la pâte.")`; and
   * the totals the heading says, written: `40 min de travail, 2 h de repos`, none without a time.
   */
  withSteps(steps: readonly StepOnItsPage[], stepTotals: string | null = null): this {
    this.#recipe = { ...this.#recipe, steps: [...steps], stepTotals };
    return this;
  }

  build(): RecipeOnItsPage {
    return this.#recipe;
  }
}

function lineQuantity([value, unit, unitShown]: LineQuantity) {
  return { value, unit, unitShown };
}

/**
 * A line as the core answers it once a nudge or a change was taken: the same line with the
 * quantity written given, and whether minus can take another nudge.
 */
export function nudgedTo(
  line: ComponentOnItsPage,
  quantity: LineQuantity,
  canNudgeDown = true,
): ComponentOnItsPage {
  return { ...line, quantity: lineQuantity(quantity), canNudgeDown };
}

// The identifiers of the example steps, the last digits the order they were written in.
const EXAMPLE_STEP_ID = "00000000-0000-4000-8000-0000000009";

/** A time of a step as the core writes it: its minutes as the field holds them, and written. */
export type StepTime = readonly [value: string, shown: string];

/** What a step may have beside its text, each time as the core writes it. */
type StepTimes = {
  readonly workingTime?: StepTime;
  readonly appliance?: readonly [name: string, time: StepTime];
  readonly restingTime?: StepTime;
};

const timeOf = ([value, shown]: StepTime) => ({ value, shown });

/**
 * An example step as the core answers it, its identifier `…09` and the two digits given, its
 * number written, its text and its times, none unless given:
 * `aStep("01", "1", "Abaisser la pâte.", { workingTime: ["15", "15 min"] })`.
 */
export function aStep(
  idEnd: string,
  number: string,
  text: string,
  { workingTime, appliance, restingTime }: StepTimes = {},
): StepOnItsPage {
  return {
    id: `${EXAMPLE_STEP_ID}${idEnd}`,
    number,
    text,
    workingTime: workingTime === undefined ? null : timeOf(workingTime),
    appliance: appliance === undefined ? null : { name: appliance[0], time: timeOf(appliance[1]) },
    restingTime: restingTime === undefined ? null : timeOf(restingTime),
  };
}
