import {
  Button,
  ButtonSize,
  ButtonType,
  ButtonVariant,
  Callout,
  Field,
  FieldType,
  InlineField,
  Kbd,
  List,
  ListFormRow,
  PlusIcon,
  StepMove,
  StepRow,
  Tag,
  TagTone,
} from "@comptoir/ui";
import { type FormEvent, type ReactElement, useId, useLayoutEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useLocation } from "react-router";
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import type { StepCostOnItsPage, StepCostsOnItsPage, TypedStepChange } from "../api/bindings.ts";
import { LONGEST_STEP_TEXT } from "../typed-lengths.ts";
import { placeAtHeight } from "./place-at-height.ts";
import {
  Shift,
  type Step,
  type StepRefusal,
  type TimeField,
  type TypedTimes,
  type useRecipeSteps,
} from "./recipe-steps.ts";
import "./recipe-steps.css";
import { useMenuItem } from "../shell/menu-events.tsx";
import { MenuItem } from "../shell/menu-items.ts";
import { type ApplianceChoice, CHOOSING, CLOSED, StepAppliance } from "./step-appliance.tsx";
import { hasATime, StepTimeTags } from "./step-time-pills.tsx";

/** An appliance of the venue chosen for a step, by its identifier and its name. */
type ShownApplianceChosen = { readonly id: string; readonly name: string };

/** The steps of the recipe as the page keeps them, and what changes them. */
export type Steps = ReturnType<typeof useRecipeSteps>;
type PlaceOf = Parameters<Steps["move"]>[1];

/**
 * The grips and the bins of the steps by the identifier of their step, which the focus is given
 * to once a step moved or one was hidden.
 */
type ControlsOfTheSteps = {
  readonly grips: Map<string, HTMLElement>;
  readonly bins: Map<string, HTMLElement>;
  readonly keep: (kept: Map<string, HTMLElement>, id: string, element: HTMLElement | null) => void;
};

function keep(kept: Map<string, HTMLElement>, id: string, element: HTMLElement | null): void {
  if (element === null) {
    kept.delete(id);
  } else {
    kept.set(id, element);
  }
}

/** The tags of the times of a step and their costs, or the invitation to add one when it has none. */
function Pills({
  step,
  cost,
}: {
  readonly step: Step;
  readonly cost: StepCostOnItsPage | undefined;
}): ReactElement {
  const { t } = useTranslation();
  if (!hasATime(step)) {
    return <Tag tone={TagTone.Outline}>{t("recipes.steps.addTime")}</Tag>;
  }
  return <StepTimeTags step={step} cost={cost} />;
}

/** The times of a step as its form starts: the minutes the core answered. */
function timesOf(step: Step): TypedTimes {
  return {
    workingTime: step.workingTime?.value ?? "",
    applianceTime: step.appliance?.time.value ?? "",
    restingTime: step.restingTime?.value ?? "",
  };
}

/** Whether a time was left blank, which removes it. */
const isBlank = (typed: string): boolean => typed.trim() === "";

/**
 * A field of minutes of the form of a step: its value as typed, "min" after it, its refusal under
 * it, and its input kept for the focus a refusal brings.
 */
function MinutesField({
  label,
  isLabelHidden = false,
  value,
  onValueChange,
  error,
  fieldRef,
}: {
  readonly label: string;
  readonly isLabelHidden?: boolean;
  readonly value: string;
  readonly onValueChange: (value: string) => void;
  readonly error: string | undefined;
  readonly fieldRef: (element: HTMLElement | null) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <Field
      label={label}
      isLabelHidden={isLabelHidden}
      type={FieldType.Decimal}
      value={value}
      after={t("recipes.steps.minutes")}
      onValueChange={onValueChange}
      {...(error === undefined ? {} : { error })}
      ref={fieldRef}
    />
  );
}

/**
 * The form of the times of a step, in the place of its tags (`Recette-edition`): the working time,
 * the appliance and its duration, the resting time, each time in minutes as typed. The appliance
 * is chosen in its pop-up (CPT-11.7) and sent as it is chosen, with the duration typed when the
 * step had none, or kept until the times are sent when no duration is typed yet. The times are
 * sent whole; a time left blank is removed, the appliance with its duration. Under the fields, the
 * line of the computation of its energy, or the callout of an appliance the venue does not have,
 * both the core's. A refusal is said beside its field, the focus brought to it; the form closes
 * once the core has kept the times.
 */
function TimesForm({
  step,
  cost,
  onSent,
  onClosed,
}: {
  readonly step: Step;
  readonly cost: StepCostOnItsPage | undefined;
  readonly onSent: (typed: TypedStepChange) => Promise<StepRefusal | undefined>;
  readonly onClosed: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState(() => timesOf(step));
  // An appliance chosen while no duration is typed, sent with the times.
  const [pending, setPending] = useState<ShownApplianceChosen | undefined>(undefined);
  const [choice, setChoice] = useState<ApplianceChoice>(CLOSED);
  const [refusal, setRefusal] = useState<StepRefusal | undefined>(undefined);
  const [isSending, setIsSending] = useState(false);
  const fields = useRef<Partial<Record<TimeField, HTMLElement | null>>>({});
  const applianceGroup = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    fields.current.workingTime?.focus();
  }, []);
  const unknown = cost?.unknownAppliance ?? null;

  function sayRefusal(refused: StepRefusal | undefined): void {
    setRefusal(refused);
    if (refused?.field === "appliance") {
      applianceGroup.current?.querySelector<HTMLElement>(".ui-select")?.focus();
    } else if (refused?.field !== undefined && refused.field !== "text") {
      fields.current[refused.field]?.focus();
    }
  }

  async function onSubmit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (isSending) {
      return;
    }
    setIsSending(true);
    const isApplianceRemoved =
      pending === undefined && step.appliance !== null && isBlank(typed.applianceTime);
    const refused = await onSent({
      ...typed,
      ...(pending === undefined ? {} : { applianceId: pending.id }),
      ...(isApplianceRemoved ? { appliance: "" } : {}),
    });
    setIsSending(false);
    sayRefusal(refused);
    if (refused === undefined) {
      onClosed();
    }
  }

  async function choose(applianceId: string, name: string): Promise<void> {
    if (step.appliance === null && isBlank(typed.applianceTime)) {
      setPending({ id: applianceId, name });
      fields.current.applianceTime?.focus();
      return;
    }
    setPending(undefined);
    const refused = await onSent({
      applianceId,
      ...(isBlank(typed.applianceTime) ? {} : { applianceTime: typed.applianceTime }),
    });
    sayRefusal(refused);
  }

  const errorOf = (field: TimeField) => (refusal?.field === field ? refusal.said : undefined);
  const keep = (field: TimeField) => (element: HTMLElement | null) => {
    fields.current[field] = element;
  };
  const change = (field: keyof TypedTimes) => (value: string) =>
    setTyped((kept) => ({ ...kept, [field]: value }));

  return (
    <form
      className="recipe-step-times-form"
      aria-label={t("recipes.steps.timesTitle", { number: step.number })}
      onSubmit={onSubmit}
      onKeyDown={(event) => {
        // The popover of the appliance is drawn in a portal, under this form for React: its own
        // Escape closes it alone.
        if (
          event.key === "Escape" &&
          event.target instanceof Node &&
          event.currentTarget.contains(event.target)
        ) {
          event.preventDefault();
          onClosed();
        }
      }}
    >
      <div className="recipe-step-times-fields">
        <MinutesField
          label={t("recipes.steps.workingTime")}
          value={typed.workingTime}
          onValueChange={change("workingTime")}
          error={errorOf("workingTime")}
          fieldRef={keep("workingTime")}
        />
        <fieldset className="ui-field recipe-step-appliance-field">
          <legend className="ui-label">{t("recipes.steps.applianceAndTime")}</legend>
          <div ref={applianceGroup} className="recipe-step-appliance">
            <div className="recipe-step-appliance-choice">
              <StepAppliance
                number={step.number}
                name={pending?.name ?? step.appliance?.name ?? null}
                isUnknown={pending === undefined && unknown !== null}
                minutes={isBlank(typed.applianceTime) ? "" : typed.applianceTime}
                choice={choice}
                onChoiceChange={setChoice}
                onChosen={(id, name) => void choose(id, name)}
              />
            </div>
            <div className="recipe-step-appliance-time">
              <MinutesField
                label={t("recipes.steps.applianceTime")}
                isLabelHidden
                value={typed.applianceTime}
                onValueChange={change("applianceTime")}
                error={errorOf("applianceTime")}
                fieldRef={keep("applianceTime")}
              />
            </div>
          </div>
          {refusal?.field === "appliance" ? (
            <p className="recipe-step-appliance-refusal" role="alert">
              {refusal.said}
            </p>
          ) : null}
        </fieldset>
        <MinutesField
          label={t("recipes.steps.restingTime")}
          value={typed.restingTime}
          onValueChange={change("restingTime")}
          error={errorOf("restingTime")}
          fieldRef={keep("restingTime")}
        />
      </div>
      {cost?.energyLine == null || pending !== undefined ? null : (
        <p className="recipe-step-energy">{cost.energyLine}</p>
      )}
      {unknown === null || pending !== undefined ? null : (
        <Callout isCompact>
          <p>{unknown.said}</p>
          <div className="recipe-step-unknown-actions">
            <Button size={ButtonSize.Small} onClick={() => setChoice(CHOOSING)}>
              {t("recipes.steps.chooseAppliance")}
            </Button>
            <Button
              size={ButtonSize.Small}
              variant={ButtonVariant.Primary}
              onClick={() => setChoice({ kind: "creating", name: unknown.name })}
            >
              {unknown.createShown}
            </Button>
          </div>
        </Callout>
      )}
      <p className="recipe-step-times-hint">{t("recipes.steps.timesHint")}</p>
      <p className="recipe-steps-refusal" aria-live="polite">
        {refusal !== undefined && refusal.field === undefined ? refusal.said : ""}
      </p>
      <div className="recipe-step-times-actions">
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          size={ButtonSize.Small}
          busy={isSending ? t("recipes.steps.saving") : undefined}
        >
          {t("recipes.steps.save")}
        </Button>
        <Button size={ButtonSize.Small} onClick={onClosed}>
          {t("recipes.steps.cancel")}
        </Button>
      </div>
    </form>
  );
}

/**
 * A step, Prune A's `StepRow`: its grip, its number, its text edited in place, its times and their
 * costs as tags, which open the form that changes them in their place, the step selected, and its
 * bin.
 */
function StepOfTheRecipe({
  step,
  cost,
  hintId,
  steps,
  onShifted,
  onDropped,
  onRemoved,
  refs,
}: {
  readonly step: Step;
  readonly cost: StepCostOnItsPage | undefined;
  readonly hintId: string;
  readonly steps: Steps;
  readonly onShifted: (step: Step, placeOf: PlaceOf, atTheEdge: string) => void;
  readonly onDropped: (step: Step, clientY: number) => void;
  readonly onRemoved: (step: Step) => void;
  readonly refs: ControlsOfTheSteps;
}): ReactElement {
  const { t } = useTranslation();
  const [textError, setTextError] = useState<string | undefined>(undefined);
  const [isTimed, setIsTimed] = useState(false);
  const [isFocusBack, setIsFocusBack] = useState(false);
  const timesButton = useRef<HTMLButtonElement>(null);
  // The tags are drawn again once the form closes: the focus goes back to them then.
  useLayoutEffect(() => {
    if (isFocusBack) {
      setIsFocusBack(false);
      timesButton.current?.focus();
    }
  }, [isFocusBack]);

  async function changeText(typed: string): Promise<boolean> {
    const refused = await steps.change(step, { text: typed });
    setTextError(refused?.said);
    return refused === undefined;
  }

  function closeTheTimes(): void {
    setIsTimed(false);
    setIsFocusBack(true);
  }

  return (
    <StepRow
      number={step.number}
      isSelected={isTimed}
      text={
        <InlineField
          label={t("recipes.steps.text", { number: step.number })}
          value={step.text}
          isMultiline
          maxLength={LONGEST_STEP_TEXT}
          onCommit={changeText}
          onRevert={() => setTextError(undefined)}
          {...(textError === undefined ? {} : { error: textError })}
        />
      }
      moveLabel={t("recipes.steps.move", { number: step.number })}
      moveHintId={hintId}
      onMove={(move) => {
        const shift = move === StepMove.Up ? Shift.Up : Shift.Down;
        onShifted(
          step,
          (index, count) => {
            const place = index + 1 + shift;
            return place >= 1 && place <= count ? place : undefined;
          },
          t(shift === Shift.Up ? "recipes.steps.alreadyFirst" : "recipes.steps.alreadyLast"),
        );
      }}
      onDrop={(clientY) => onDropped(step, clientY)}
      gripRef={(element) => refs.keep(refs.grips, step.id, element)}
      deleteRef={(element) => refs.keep(refs.bins, step.id, element)}
      deleteLabel={t("recipes.steps.remove", { number: step.number })}
      onDelete={() => onRemoved(step)}
      addTimeLabel={t("recipes.steps.addTime")}
    >
      {isTimed ? (
        <TimesForm
          step={step}
          cost={cost}
          onSent={(typed) => steps.change(step, typed)}
          onClosed={closeTheTimes}
        />
      ) : (
        <div className="recipe-step-times-place">
          <button
            ref={timesButton}
            type="button"
            className="recipe-step-times"
            aria-expanded={false}
            onClick={() => setIsTimed(true)}
          >
            <span className="visually-hidden">
              {t("recipes.steps.timesOf", { number: step.number })}{" "}
            </span>
            <span className="ui-tags">
              <Pills step={step} cost={cost} />
            </span>
          </button>
        </div>
      )}
    </StepRow>
  );
}

/**
 * The line that adds a step, last: its text typed in place, sent with Control or Command and Enter,
 * or when the focus leaves it; a field left empty sends nothing. Once added, the field is empty
 * again and keeps the focus, for the next step.
 */
function StepAdder({ steps }: { readonly steps: Steps }): ReactElement {
  const { t } = useTranslation();
  const [added, setAdded] = useState(0);
  const [error, setError] = useState<string | undefined>(undefined);
  const place = useRef<HTMLDivElement>(null);
  const isFocusKept = useRef(false);
  // The field added again takes the focus the one it replaces had.
  useLayoutEffect(() => {
    if (isFocusKept.current) {
      isFocusKept.current = false;
      place.current?.querySelector("textarea")?.focus();
    }
  });

  // "Ajouter une étape" (⇧⌘E) in the menu Recette brings the focus to the field.
  useMenuItem(MenuItem.AddStep, () => place.current?.querySelector("textarea")?.focus());

  async function add(typed: string): Promise<boolean> {
    if (typed === "") {
      return true;
    }
    const refused = await steps.add(typed);
    setError(refused?.said);
    if (refused === undefined) {
      isFocusKept.current = place.current?.contains(document.activeElement) === true;
      setAdded((count) => count + 1);
    }
    return refused === undefined;
  }

  return (
    <ListFormRow>
      <div ref={place} className="recipe-step-adder">
        <PlusIcon aria-hidden className="recipe-step-adder-mark" />
        <InlineField
          key={added}
          label={t("recipes.steps.add")}
          placeholder={t("recipes.steps.add")}
          value=""
          isMultiline
          maxLength={LONGEST_STEP_TEXT}
          onCommit={add}
          onRevert={() => setError(undefined)}
          {...(error === undefined ? {} : { error })}
        />
        <Kbd>{t("recipes.steps.addKeys")}</Kbd>
      </div>
    </ListFormRow>
  );
}

/** Whether the focus is on nothing, as when the element that had it left the page. */
function isFocusLost(): boolean {
  return document.activeElement === null || document.activeElement === document.body;
}

/**
 * The steps of a recipe in editing (CPT-07.9), under its components: the heading with their count,
 * the number of the last one as the core writes it, then a `List` of `StepRow`s in their order and
 * the line that adds one. A step moves by its grip, with a pointer or the arrows, its new place
 * said. A step whose bin is pressed is hidden at once behind the banner of its removal (CPT-07.12),
 * the focus on the bin of the step that took its place, else on that of the step before it, else
 * on the line that adds one, where it goes again when the banner that had it closes; "Annuler"
 * brings the step back, the focus on its bin when the banner had it. The totals of their times
 * are in the inspector. What the steps cost is the core's (CPT-11.7): the heading says their count
 * and each total with its cost, and each step its labour and its energy, once read; until then,
 * the heading says the number of the last step.
 */
export function RecipeSteps({
  steps,
  costs,
}: {
  readonly steps: Steps;
  /** What the steps cost as the core last answered it, none until it is read. */
  readonly costs: StepCostsOnItsPage | undefined;
}): ReactElement {
  const { t } = useTranslation();
  const { removeLater } = usePendingRemovals();
  const { pathname } = useLocation();
  const hintId = useId();
  const section = useRef<HTMLElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const controls = useRef<ControlsOfTheSteps>({ grips: new Map(), bins: new Map(), keep });
  const [gripToFocus, setGripToFocus] = useState<string | undefined>(undefined);
  const [removedAt, setRemovedAt] = useState<number | undefined>(undefined);
  // A step moved by the keyboard keeps the focus on its grip as soon as the steps the core
  // answered show, wherever its row went, unless the focus went elsewhere meanwhile.
  useLayoutEffect(() => {
    if (gripToFocus === undefined) {
      return;
    }
    setGripToFocus(undefined);
    if (isFocusLost()) {
      controls.current.grips.get(gripToFocus)?.focus();
    }
  }, [gripToFocus]);
  // Once a step is hidden, the focus its bin had goes to the bin now at its place, else to the
  // one before it, else to the line that adds a step.
  useLayoutEffect(() => {
    if (removedAt === undefined) {
      return;
    }
    setRemovedAt(undefined);
    const bins = steps.steps.flatMap(({ id }) => controls.current.bins.get(id) ?? []);
    const next =
      bins[removedAt] ??
      bins[removedAt - 1] ??
      section.current?.querySelector<HTMLElement>(".recipe-step-adder textarea");
    if (isFocusLost()) {
      next?.focus();
    }
  }, [removedAt, steps.steps]);
  const last = steps.steps[steps.steps.length - 1];
  const costOf = new Map((costs?.steps ?? []).map((cost) => [cost.id, cost]));
  const meta = last === undefined ? undefined : costs === undefined ? last.number : costs.heading;

  return (
    <section ref={section} className="recipe-steps" aria-labelledby="steps-heading">
      <h2 id="steps-heading" className="recipe-page-heading">
        <span className="recipe-page-heading-line">
          <span>
            {t("recipes.steps.title")}
            {meta === undefined ? null : " "}
          </span>
          {meta === undefined ? null : <small>{meta}</small>}
        </span>
      </h2>
      {steps.steps.length === 0 ? (
        <p className="recipe-steps-none">{t("recipes.steps.none")}</p>
      ) : null}
      <div ref={list}>
        <List label={t("recipes.steps.list")}>
          {steps.steps.map((step) => (
            <StepOfTheRecipe
              key={step.id}
              step={step}
              cost={costOf.get(step.id)}
              hintId={hintId}
              steps={steps}
              refs={controls.current}
              onShifted={(shifted, placeOf, atTheEdge) =>
                steps.move(shifted, placeOf, atTheEdge, () => setGripToFocus(shifted.id))
              }
              onDropped={(dropped, clientY) => {
                const dragged = steps.steps.findIndex(({ id }) => id === dropped.id);
                // The line that adds a step is the last row of the list, and no step goes after it.
                const place = Math.min(
                  placeAtHeight(list.current?.querySelector("ul") ?? null, dragged, clientY),
                  steps.steps.length,
                );
                steps.move(dropped, () => place);
              }}
              onRemoved={(removed) => {
                const index = steps.steps.findIndex(({ id }) => id === removed.id);
                removeLater({
                  id: removed.id,
                  message: t("recipes.steps.removed", { number: removed.number }),
                  page: pathname,
                  send: () => steps.remove(removed),
                  undo: () => steps.bringBack(removed),
                  focusWhenBack: () => controls.current.bins.get(removed.id)?.focus(),
                  focusWhenSent: () => setRemovedAt(index),
                });
                setRemovedAt(index);
              }}
            />
          ))}
          <StepAdder steps={steps} />
        </List>
      </div>
      <p id={hintId} className="visually-hidden">
        {t("recipes.steps.moveHint")}
      </p>
      {/* There before anything is said, so that what it then says is announced. */}
      <p className="visually-hidden" aria-live="polite">
        {steps.said}
      </p>
      <p className="recipe-steps-refusal" role="status">
        {steps.isStale ? t("recipes.page.recipeStale") : (steps.refusal ?? "")}
      </p>
    </section>
  );
}
