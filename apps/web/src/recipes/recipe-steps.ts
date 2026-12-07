import type { TFunction } from "i18next";
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type * as Bindings from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import { useIsDrawn, usePendingRemovals } from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { useInTurn } from "./category-writes.ts";
import type { Recipe } from "./recipe-page.ts";

/** A step as the page of its recipe shows it: its number, its text and its times, written. */
export type Step = Bindings.StepOnItsPage;

/**
 * The times of a step as they were typed in its form, each sent as it is; its appliance is chosen
 * among the venue's in its pop-up (CPT-11.7), sent as it is chosen.
 */
export type TypedTimes = Required<
  Pick<Bindings.TypedStepChange, "workingTime" | "applianceTime" | "restingTime">
>;

/** A field of the form of the times of a step, the pop-up of its appliance included. */
export type TimeField = keyof TypedTimes | "appliance";

/** What is said of a write of a step that did not go through: on a field of it, or on none. */
export type StepRefusal = { readonly field?: TimeField | "text"; readonly said: string };

/** Which way the keyboard moves a step: one place up, or one place down. */
export const Shift = { Up: -1, Down: 1 } as const;
export type Shift = (typeof Shift)[keyof typeof Shift];

type Failed = Exclude<Sent<unknown, Bindings.ErrorDto>, { data: unknown }>;

const TIME_FIELDS: readonly string[] = [
  "workingTime",
  "appliance",
  "applianceTime",
  "restingTime",
] satisfies readonly TimeField[];

function isATimeField(field: string): field is TimeField {
  return TIME_FIELDS.includes(field);
}

/** What the catalog says of a text typed in `field` the core refused, by the field and why. */
function saidOfTheTyped(t: TFunction, field: TimeField | "text", data: Bindings.InvalidInput) {
  const isEmpty = data.reason === "empty";
  switch (field) {
    case "text":
      return t(isEmpty ? "recipes.steps.textMissing" : "recipes.steps.textRefused");
    case "appliance":
      return t(isEmpty ? "recipes.steps.applianceMissing" : "recipes.steps.applianceRefused");
    case "applianceTime":
      return t(isEmpty ? "recipes.steps.applianceTimeMissing" : "recipes.steps.timeRefused");
    default:
      return t("recipes.steps.timeRefused");
  }
}

/** What is said of a write of a step the core refused, or that did not reach it. */
export function refusalOfAStep(t: TFunction, failed: Failed): StepRefusal {
  if ("isUnreachable" in failed) {
    return { said: t("recipes.page.unreachable") };
  }
  const { failure } = failed;
  if (failure.kind === "invalid_input") {
    const field = refusedArgument(failure.data);
    if (field === "text" || isATimeField(field)) {
      return { field, said: saidOfTheTyped(t, field, failure.data) };
    }
  }
  if (failure.kind === "unknown_step") {
    return { said: t("recipes.steps.unknown") };
  }
  return { said: t("recipes.page.changeFailed") };
}

/**
 * The steps of a recipe on its page and their writes: an addition, a change of the text or of the
 * times, a move and a removal, each given to one turn and sent once the one before has ended, the
 * steps being one order. A write keeps what the core answered, then reads the recipe again, in its
 * turn, for the steps and their totals as the core writes them: the page never sums a time. When
 * that read fails, what the write answered stays and the section says the recipe could not be read
 * again. A step whose removal waits for its banner is hidden (CPT-07.12): the steps shown leave it
 * out, numbered as the core last wrote them, and a move is judged on the steps shown.
 */
export function useRecipeSteps(recipe: Recipe) {
  const { t } = useTranslation();
  const [steps, setSteps] = useState<readonly Step[]>(recipe.steps);
  const [totals, setTotals] = useState(recipe.stepTotals);
  const [isStale, setIsStale] = useState(false);
  // How many appliances of the venue were given to a step: what the costs of the steps are read
  // again after, an appliance created for a name and linked to it changing nothing the recipe
  // says.
  const [linked, setLinked] = useState(0);
  // What the live region says, and whether it is said again: a text said twice in a row ends on a
  // no-break space the second time, so that the region changes and a screen reader says it again.
  const [said, setSaid] = useState({ text: "", isAgain: false });
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  const inTurn = useInTurn();
  const { isHidden } = usePendingRemovals();
  // The steps as the core last answered them, which a write waiting its turn is judged on, and
  // which of them are hidden then.
  const latest = useRef<readonly Step[]>(steps);
  const hidden = useRef(isHidden);
  useEffect(() => {
    hidden.current = isHidden;
  }, [isHidden]);
  const recipeId = recipe.id;
  const isDrawn = useIsDrawn();

  function say(text: string): void {
    setSaid((kept) => ({ text, isAgain: kept.text === text && !kept.isAgain }));
  }

  function keep(answered: readonly Step[]): void {
    latest.current = answered;
    setSteps(answered);
  }

  async function readAgain(): Promise<void> {
    const read = await desktopApi.readRecipe(recipeId).catch(() => undefined);
    setIsStale(read === undefined);
    if (read !== undefined) {
      keep(read.steps);
      setTotals(read.stepTotals);
    }
  }

  function keepTheStep(step: Step): void {
    keep(latest.current.map((kept) => (kept.id === step.id ? step : kept)));
  }

  /** Adds a step of the text typed, last; says why it was refused, or nothing once it is added. */
  function add(typed: string): Promise<StepRefusal | undefined> {
    return inTurn(async () => {
      const added = await sent(() => answerOrError(desktopApi.addStep(recipeId, { text: typed })));
      if (!("data" in added)) {
        return refusalOfAStep(t, added);
      }
      keep([...latest.current, added.data]);
      await readAgain();
      return undefined;
    });
  }

  /** Sends what was typed of a step, its text or its times; says why it was refused, if it was. */
  function change(step: Step, typed: Bindings.TypedStepChange): Promise<StepRefusal | undefined> {
    return inTurn(async () => {
      const changed = await sent(() =>
        answerOrError(desktopApi.changeStep(recipeId, step.id, typed)),
      );
      if (!("data" in changed)) {
        return refusalOfAStep(t, changed);
      }
      keepTheStep(changed.data);
      await readAgain();
      if (typed.applianceId !== undefined) {
        setLinked((count) => count + 1);
      }
      return undefined;
    });
  }

  /**
   * Moves a step to the place `placeOf` gives from where it is, from 1, and says where it is then,
   * by the number the core wrote; at the edge of the order, says so and sends nothing. `onKept`
   * runs once the steps the core answered are kept, before the recipe is read again.
   */
  function move(
    step: Step,
    placeOf: (index: number, count: number) => number | undefined,
    atTheEdge?: string,
    onKept?: () => void,
  ): Promise<void> {
    return inTurn(async () => {
      const order = latest.current.filter(({ id }) => !hidden.current(id));
      const index = order.findIndex(({ id }) => id === step.id);
      const shownPosition = placeOf(index, order.length);
      if (shownPosition === undefined && atTheEdge !== undefined) {
        say(atTheEdge);
      }
      if (index < 0 || shownPosition === undefined || shownPosition === index + 1) {
        return;
      }
      // The place of the step shown at that place among every step the core has, a hidden one
      // included.
      const atThePlace = order[shownPosition - 1]?.id;
      const position = latest.current.findIndex(({ id }) => id === atThePlace) + 1;
      const moved = await sent(() =>
        answerOrError(desktopApi.moveStep(recipeId, step.id, { position })),
      );
      if (!("data" in moved)) {
        setRefusal(refusalOfAStep(t, moved).said);
        return;
      }
      setRefusal(undefined);
      keep(moved.data.steps);
      onKept?.();
      const now = moved.data.steps.find(({ id }) => id === step.id);
      if (now !== undefined) {
        say(t("recipes.steps.moved", { number: now.number }));
      }
      await readAgain();
    });
  }

  /**
   * Sends the removal of a step at once: the steps the core answered are kept, numbered as
   * it wrote them, then the recipe is read again for the totals. A step the core no longer has is
   * removed all the same; otherwise, says why the removal did not go through.
   */
  function remove(step: Step): Promise<string | undefined> {
    return inTurn(async () => {
      const removed = await sent(() => answerOrError(desktopApi.removeStep(recipeId, step.id)));
      if ("data" in removed) {
        keep(removed.data.steps);
      } else if (!("failure" in removed && removed.failure.kind === "unknown_step")) {
        const why = refusalOfAStep(t, removed).said;
        return t("recipes.steps.notRemoved", { number: step.number, why });
      }
      // A removal sent once the page was left reads nothing again.
      if (isDrawn.current) {
        await readAgain();
      }
      return undefined;
    });
  }

  /**
   * Brings back a step removed, from the change journal, at its place, then reads the recipe again
   * for the steps as the core numbers them and the totals; says why it could not come back, if so.
   */
  function bringBack(step: Step): Promise<string | undefined> {
    return inTurn(async () => {
      const said = await undoneOrSaid(t, { kind: "step", id: step.id });
      if (said === undefined && isDrawn.current) {
        await readAgain();
      }
      return said;
    });
  }

  return {
    steps: steps.filter(({ id }) => !isHidden(id)),
    totals,
    linked,
    isStale,
    said: said.isAgain ? `${said.text}\u00a0` : said.text,
    refusal,
    add,
    change,
    move,
    remove,
    bringBack,
  };
}
