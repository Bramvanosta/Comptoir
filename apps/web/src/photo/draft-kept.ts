import type {
  DraftCreation,
  DraftLine,
  DraftLineCreation,
  DraftLineKept,
  DraftStep,
  DraftStepCreation,
  RecipeDraft,
  Unit,
} from "../api/bindings.ts";
import { ARTICLE_UNITS } from "../purchasing/article-types.ts";
import type { Chosen } from "../recipes/component-adding.ts";
import { PIECE, type TypedYield } from "../recipes/typed-yield.ts";

/**
 * What a line of the draft is a quantity of, as the person keeps it: an article with its icon, a
 * recipe with its icon and its category, an ingredient to create, with the icon the core suggests
 * for the name it read and none for a name typed, or nothing named yet.
 */
export type KeptContent =
  | {
      readonly kind: "article";
      readonly id: string;
      readonly name: string;
      readonly icon: string;
    }
  | {
      readonly kind: "recipe";
      readonly id: string;
      readonly name: string;
      readonly icon: string;
      readonly categoryId: string | null;
    }
  | { readonly kind: "new_ingredient"; readonly name: string; readonly icon?: string }
  | { readonly kind: "unknown" };

/** A line of the draft as the person keeps it: what was read, and what they made of it. */
export type KeptLine = {
  readonly read: DraftLine;
  readonly content: KeptContent;
  readonly quantity: string;
  readonly unit: Unit;
  /** Left by the person: struck through, and not sent. */
  readonly isLeft: boolean;
};

/** The draft as the person keeps it, from what the core read. */
export type KeptDraft = TypedYield & {
  readonly name: string;
  readonly categoryId: string | null;
  readonly lines: readonly KeptLine[];
};

// What a line is counted in when the core read no unit: what a new ingredient is dosed in.
const UNIT_OF_A_NEW_INGREDIENT: Unit = "gram";

function contentOf(line: DraftLine): KeptContent {
  const { content } = line;
  switch (content.kind) {
    case "new_ingredient":
      return { kind: content.kind, name: content.name, icon: content.icon };
    case "unknown":
      return { kind: "unknown" };
    default:
      return content;
  }
}

function unitOf(line: DraftLine): Unit {
  if (line.quantity !== null) {
    return line.quantity.unit;
  }
  return line.content.kind === "new_ingredient" ? line.content.unit : UNIT_OF_A_NEW_INGREDIENT;
}

/** The draft as the core read it, before the person changes anything. */
export function keptOf(draft: RecipeDraft, firstNoun: string): KeptDraft {
  const yielded = draft.yield.quantity;
  return {
    name: draft.name,
    quantity: yielded?.value ?? "",
    unit: yielded?.unit ?? PIECE,
    noun: draft.yield.noun ?? firstNoun,
    categoryId: null,
    lines: draft.lines.map((line) => ({
      read: line,
      content: contentOf(line),
      quantity: line.quantity?.value ?? "",
      unit: unitOf(line),
      isLeft: false,
    })),
  };
}

/**
 * Whether a line to review is still to review: not left, and either not named yet or without a
 * quantity. A line that was never to review never is.
 */
export function isToReview(line: KeptLine): boolean {
  return (
    line.read.toReview !== null &&
    !line.isLeft &&
    (line.content.kind === "unknown" || line.quantity.trim() === "")
  );
}

/** How many lines are still to review. */
export function toReviewLeft(draft: KeptDraft): number {
  return draft.lines.filter(isToReview).length;
}

/**
 * The line given what the person chose for it among the proposals: the article or the recipe, in
 * the unit read when it may be counted in it, otherwise in the first of its units; or the
 * ingredient to create under the name typed.
 */
export function lineChosen(line: KeptLine, chosen: Chosen): KeptLine {
  if (chosen.kind === "creation") {
    return { ...line, content: { kind: "new_ingredient", name: chosen.name } };
  }
  const units = chosen.units.length === 0 ? ARTICLE_UNITS : chosen.units;
  const unit = units.includes(line.unit) ? line.unit : (units[0] ?? line.unit);
  const { id, name, icon } = chosen;
  const content: KeptContent =
    chosen.kind === "ingredient"
      ? { kind: "article", id, name, icon }
      : { kind: "recipe", id, name, icon, categoryId: chosen.categoryId };
  return { ...line, content, unit };
}

/**
 * Whether the line is sent: not left, and not still to review. A line to review that the person
 * did not settle is left out, and the creation stays possible (Bram, 2026-12-03).
 */
export function isSent(line: KeptLine): boolean {
  return !line.isLeft && !isToReview(line) && line.content.kind !== "unknown";
}

function keptContentOf(line: KeptLine): DraftLineKept | undefined {
  const { content } = line;
  switch (content.kind) {
    case "article":
    case "recipe":
      return { kind: content.kind, id: content.id };
    case "new_ingredient":
      return { kind: "new_ingredient", name: content.name, unit: line.unit };
    default:
      return undefined;
  }
}

function stepOf(step: DraftStep): DraftStepCreation {
  return {
    text: step.text,
    ...(step.workingMinutes === null ? {} : { workingTime: String(step.workingMinutes) }),
    ...(step.appliance === null
      ? {}
      : { appliance: step.appliance.name, applianceTime: String(step.appliance.minutes) }),
  };
}

/**
 * What creates the recipe from the draft as it is kept, and for each line sent the index of the
 * line of the draft it is, which a refusal of `lines.{i}` is said on.
 */
export function creationOf(
  draft: KeptDraft,
  steps: readonly DraftStep[],
): { readonly creation: DraftCreation; readonly sentLines: readonly number[] } {
  const lines: DraftLineCreation[] = [];
  const sentLines: number[] = [];
  draft.lines.forEach((line, index) => {
    const content = keptContentOf(line);
    if (!isSent(line) || content === undefined) {
      return;
    }
    lines.push({
      content,
      quantity: { value: line.quantity, unit: line.unit },
      ...(line.read.note === null ? {} : { note: line.read.note }),
    });
    sentLines.push(index);
  });
  const yielded = { value: draft.quantity, unit: draft.unit };
  return {
    creation: {
      name: draft.name,
      yield: yielded,
      ...(draft.unit === PIECE ? { yieldNoun: draft.noun } : {}),
      ...(draft.categoryId === null ? {} : { categoryId: draft.categoryId }),
      lines,
      steps: steps.map(stepOf),
    },
    sentLines,
  };
}

/** Where a refusal of the creation is said: on a field of the recipe, on a line, or for the form. */
export type RefusedPlace =
  | { readonly on: "name" | "quantity" | "noun" }
  | { readonly on: "line"; readonly line: number; readonly field: "quantity" | "content" | "note" }
  | { readonly on: "form" };

/**
 * The place of the field a refusal names by its path (`lines.2.quantity.value`), a line given by
 * its index in the draft rather than among the lines sent.
 */
export function placeOf(field: string, sentLines: readonly number[]): RefusedPlace {
  const [first, second, third] = field.split(".");
  switch (first) {
    case "name":
      return { on: "name" };
    case "yield":
      return { on: "quantity" };
    case "yieldNoun":
      return { on: "noun" };
    case "lines": {
      const line = sentLines[Number(second)];
      if (line === undefined) {
        return { on: "form" };
      }
      const lineField = third === "quantity" || third === "note" ? third : "content";
      return { on: "line", line, field: lineField };
    }
    default:
      return { on: "form" };
  }
}
