import {
  Button,
  ButtonSize,
  ButtonType,
  ButtonVariant,
  Field,
  FieldType,
  GripVerticalIcon,
  InlineField,
  PlusIcon,
  Trash2Icon,
} from "@comptoir/ui";
import {
  type FormEvent,
  type KeyboardEvent,
  type PointerEvent,
  type ReactElement,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { useLocation } from "react-router";
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import { LONGEST_NAME, LONGEST_STEP_TEXT } from "../typed-lengths.ts";
import { placeAtHeight } from "./place-at-height.ts";
import type { Recipe } from "./recipe-page.ts";
import {
  Shift,
  type Step,
  type StepRefusal,
  type TimeField,
  type TypedTimes,
  useRecipeSteps,
} from "./recipe-steps.ts";
import "./recipe-steps.css";
import { hasATime, StepTimePills } from "./step-time-pills.tsx";

// The button of a pointer a drag starts from: the main one, never the one that opens a menu.
const PRIMARY_BUTTON = 0;

const SHIFT_OF_A_KEY: Readonly<Record<string, Shift>> = {
  ArrowUp: Shift.Up,
  ArrowDown: Shift.Down,
};

type Steps = ReturnType<typeof useRecipeSteps>;
type PlaceOf = Parameters<Steps["move"]>[1];

/**
 * The handle a step is moved by: dragged with a pointer to another place, or moved one place with
 * the up and down arrows, which the hint it is described by says.
 */
function Handle({
  step,
  hintId,
  onShifted,
  onDropped,
}: {
  readonly step: Step;
  readonly hintId: string;
  readonly onShifted: (shift: Shift) => void;
  readonly onDropped: (clientY: number) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [isDragged, setIsDragged] = useState(false);

  function onKeyDown(event: KeyboardEvent<HTMLButtonElement>): void {
    const shift = SHIFT_OF_A_KEY[event.key];
    if (shift !== undefined) {
      event.preventDefault();
      onShifted(shift);
    }
  }
  function onPointerDown(event: PointerEvent<HTMLButtonElement>): void {
    if (event.button !== PRIMARY_BUTTON) {
      return;
    }
    event.currentTarget.setPointerCapture(event.pointerId);
    setIsDragged(true);
  }
  function onPointerUp(event: PointerEvent<HTMLButtonElement>): void {
    if (isDragged) {
      setIsDragged(false);
      onDropped(event.clientY);
    }
  }

  return (
    <button
      type="button"
      className="recipe-step-handle"
      data-step-handle={step.id}
      aria-label={t("recipes.steps.move", { number: step.number })}
      aria-describedby={hintId}
      data-dragged={isDragged ? "" : undefined}
      onKeyDown={onKeyDown}
      onPointerDown={onPointerDown}
      onPointerUp={onPointerUp}
      onPointerCancel={() => setIsDragged(false)}
    >
      <GripVerticalIcon aria-hidden />
    </button>
  );
}

/** The pills of the times of a step, or the invitation to add one when it has none. */
function Pills({ step }: { readonly step: Step }): ReactElement {
  const { t } = useTranslation();
  if (!hasATime(step)) {
    return (
      <span className="recipe-step-pill recipe-step-pill-none">{t("recipes.steps.addTime")}</span>
    );
  }
  return <StepTimePills step={step} />;
}

/** The times of a step as its form starts: the minutes and the appliance the core answered. */
function timesOf(step: Step): TypedTimes {
  return {
    workingTime: step.workingTime?.value ?? "",
    appliance: step.appliance?.name ?? "",
    applianceTime: step.appliance?.time.value ?? "",
    restingTime: step.restingTime?.value ?? "",
  };
}

/**
 * The form of the times of a step, under its text: each time in minutes as typed, the appliance
 * by its name, sent whole; a time left blank is removed. A refusal is said beside its field, the
 * focus brought to it; the form closes once the core has kept the times.
 */
function TimesForm({
  step,
  onSent,
  onClosed,
}: {
  readonly step: Step;
  readonly onSent: (typed: TypedTimes) => Promise<StepRefusal | undefined>;
  readonly onClosed: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState(() => timesOf(step));
  const [refusal, setRefusal] = useState<StepRefusal | undefined>(undefined);
  const [isSending, setIsSending] = useState(false);
  const fields = useRef<Partial<Record<TimeField, HTMLElement | null>>>({});
  const first = useRef<HTMLElement | null>(null);
  useLayoutEffect(() => {
    first.current?.focus();
  }, []);

  async function onSubmit(event: FormEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (isSending) {
      return;
    }
    setIsSending(true);
    const refused = await onSent(typed);
    setIsSending(false);
    setRefusal(refused);
    if (refused === undefined) {
      onClosed();
    } else if (refused.field !== undefined && refused.field !== "text") {
      fields.current[refused.field]?.focus();
    }
  }

  const fieldOf = (
    field: TimeField,
    label: string,
    type: FieldType,
    { placeholder, maxLength }: { readonly placeholder?: string; readonly maxLength?: number } = {},
  ) => (
    <Field
      label={label}
      type={type}
      value={typed[field]}
      {...(maxLength === undefined ? {} : { maxLength })}
      onValueChange={(value) => setTyped((kept) => ({ ...kept, [field]: value }))}
      {...(placeholder === undefined ? {} : { placeholder })}
      {...(refusal?.field === field ? { error: refusal.said } : {})}
      ref={(element) => {
        fields.current[field] = element;
        if (field === "workingTime") {
          first.current = element;
        }
      }}
    />
  );

  return (
    <form
      className="recipe-step-times-form"
      aria-label={t("recipes.steps.timesTitle", { number: step.number })}
      onSubmit={onSubmit}
      onKeyDown={(event) => {
        if (event.key === "Escape") {
          event.preventDefault();
          onClosed();
        }
      }}
    >
      <div className="recipe-step-times-fields">
        {fieldOf("workingTime", t("recipes.steps.workingTime"), FieldType.Decimal)}
        {fieldOf("appliance", t("recipes.steps.applianceName"), FieldType.Text, {
          placeholder: t("recipes.steps.applianceNamePlaceholder"),
          maxLength: LONGEST_NAME,
        })}
        {fieldOf("applianceTime", t("recipes.steps.applianceTime"), FieldType.Decimal)}
        {fieldOf("restingTime", t("recipes.steps.restingTime"), FieldType.Decimal)}
      </div>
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
 * A step: its handle, its number, its text edited in place, its times as pills, which open the
 * form that changes them, and its bin.
 */
function StepRow({
  step,
  hintId,
  steps,
  onShifted,
  onDropped,
  onRemoved,
}: {
  readonly step: Step;
  readonly hintId: string;
  readonly steps: Steps;
  readonly onShifted: (step: Step, placeOf: PlaceOf, atTheEdge: string) => void;
  readonly onDropped: (step: Step, clientY: number) => void;
  readonly onRemoved: (step: Step) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [textError, setTextError] = useState<string | undefined>(undefined);
  const [isTimed, setIsTimed] = useState(false);
  const timesButton = useRef<HTMLButtonElement>(null);
  const formId = useId();

  async function changeText(typed: string): Promise<boolean> {
    const refused = await steps.change(step, { text: typed });
    setTextError(refused?.said);
    return refused === undefined;
  }

  function closeTheTimes(): void {
    setIsTimed(false);
    timesButton.current?.focus();
  }

  return (
    <li className="recipe-step">
      <Handle
        step={step}
        hintId={hintId}
        onShifted={(shift) =>
          onShifted(
            step,
            (index, count) => {
              const place = index + 1 + shift;
              return place >= 1 && place <= count ? place : undefined;
            },
            t(shift === Shift.Up ? "recipes.steps.alreadyFirst" : "recipes.steps.alreadyLast"),
          )
        }
        onDropped={(clientY) => onDropped(step, clientY)}
      />
      <span className="recipe-step-number">{step.number}</span>
      <div className="recipe-step-body">
        <InlineField
          label={t("recipes.steps.text", { number: step.number })}
          value={step.text}
          isMultiline
          maxLength={LONGEST_STEP_TEXT}
          onCommit={changeText}
          onRevert={() => setTextError(undefined)}
          {...(textError === undefined ? {} : { error: textError })}
        />
        <button
          ref={timesButton}
          type="button"
          className="recipe-step-times"
          aria-expanded={isTimed}
          aria-controls={isTimed ? formId : undefined}
          onClick={() => setIsTimed((open) => !open)}
        >
          <span className="visually-hidden">
            {t("recipes.steps.timesOf", { number: step.number })}{" "}
          </span>
          <Pills step={step} />
        </button>
        {isTimed ? (
          <div id={formId}>
            <TimesForm
              step={step}
              onSent={(typed) => steps.change(step, typed)}
              onClosed={closeTheTimes}
            />
          </div>
        ) : null}
      </div>
      <Button
        variant={ButtonVariant.Quiet}
        size={ButtonSize.Small}
        isSquare
        data-step-remove={step.id}
        aria-label={t("recipes.steps.remove", { number: step.number })}
        onClick={() => onRemoved(step)}
      >
        <Trash2Icon aria-hidden />
      </Button>
    </li>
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
    <div ref={place} className="recipe-step recipe-step-adder">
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
    </div>
  );
}

/** Whether the focus is on nothing, as when the element that had it left the page. */
function isFocusLost(): boolean {
  return document.activeElement === null || document.activeElement === document.body;
}

/**
 * The steps of a recipe in editing (CPT-07.9), across the page under its components and its cost:
 * the heading with the totals of their times as the core writes them, each step in its order, then
 * the line that adds one. A step moves by its handle, with a pointer or the arrows, its new place
 * said. A step whose bin is pressed is hidden at once behind the banner of its removal (CPT-07.12),
 * the focus on the bin of the step that took its place, else on that of the step before it, else
 * on the line that adds one, where it goes again when the banner that had it closes; "Annuler"
 * brings the step back, the focus on its bin when the banner had it.
 */
export function RecipeSteps({ recipe }: { readonly recipe: Recipe }): ReactElement {
  const { t } = useTranslation();
  const steps = useRecipeSteps(recipe);
  const { removeLater } = usePendingRemovals();
  const { pathname } = useLocation();
  const hintId = useId();
  const section = useRef<HTMLElement>(null);
  const list = useRef<HTMLOListElement>(null);
  const [handleToFocus, setHandleToFocus] = useState<string | undefined>(undefined);
  const [removedAt, setRemovedAt] = useState<number | undefined>(undefined);
  // A step moved by the keyboard keeps the focus on its handle as soon as the steps the core
  // answered show, wherever its row went, unless the focus went elsewhere meanwhile.
  useLayoutEffect(() => {
    if (handleToFocus === undefined) {
      return;
    }
    setHandleToFocus(undefined);
    const handle = list.current?.querySelector<HTMLElement>(
      `[data-step-handle="${handleToFocus}"]`,
    );
    if (isFocusLost()) {
      handle?.focus();
    }
  }, [handleToFocus]);
  // Once a step is hidden, the focus its bin had goes to the bin now at its place, else to the
  // one before it, else to the line that adds a step.
  useLayoutEffect(() => {
    if (removedAt === undefined) {
      return;
    }
    setRemovedAt(undefined);
    const bins = Array.from(
      list.current?.querySelectorAll<HTMLElement>("[data-step-remove]") ?? [],
    );
    const next =
      bins[removedAt] ??
      bins[removedAt - 1] ??
      section.current?.querySelector<HTMLElement>(".recipe-step-adder textarea");
    if (isFocusLost()) {
      next?.focus();
    }
  }, [removedAt]);

  return (
    <section ref={section} className="recipe-steps" aria-labelledby="steps-heading">
      <h2 id="steps-heading" className="recipe-page-heading">
        <span className="recipe-page-heading-line">
          <span>
            {t("recipes.steps.title")}
            {steps.totals === null ? null : " "}
          </span>
          {steps.totals === null ? null : <small>{steps.totals}</small>}
        </span>
      </h2>
      {steps.steps.length === 0 ? (
        <p className="recipe-steps-none">{t("recipes.steps.none")}</p>
      ) : (
        <ol ref={list} className="recipe-steps-list" aria-label={t("recipes.steps.list")}>
          {steps.steps.map((step) => (
            <StepRow
              key={step.id}
              step={step}
              hintId={hintId}
              steps={steps}
              onShifted={(shifted, placeOf, atTheEdge) =>
                steps.move(shifted, placeOf, atTheEdge, () => setHandleToFocus(shifted.id))
              }
              onDropped={(dropped, clientY) => {
                const dragged = steps.steps.findIndex(({ id }) => id === dropped.id);
                const place = placeAtHeight(list.current, dragged, clientY);
                steps.move(dropped, () => place);
              }}
              onRemoved={(removed) => {
                const index = steps.steps.findIndex(({ id }) => id === removed.id);
                removeLater({
                  id: removed.id,
                  message: t("recipes.steps.removed", { number: removed.number }),
                  page: pathname,
                  send: () => steps.remove(removed),
                  focusWhenBack: () =>
                    list.current
                      ?.querySelector<HTMLElement>(`[data-step-remove="${removed.id}"]`)
                      ?.focus(),
                  focusWhenSent: () => setRemovedAt(index),
                });
                setRemovedAt(index);
              }}
            />
          ))}
        </ol>
      )}
      <p id={hintId} className="visually-hidden">
        {t("recipes.steps.moveHint")}
      </p>
      <StepAdder steps={steps} />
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
