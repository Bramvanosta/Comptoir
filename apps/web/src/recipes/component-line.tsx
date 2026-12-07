import {
  type BadgeColour,
  Button,
  ButtonVariant,
  FieldType,
  type Icon,
  InlineField,
  ListRow,
  RowTone,
  StepDirection,
  Stepper,
  Trash2Icon,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import {
  type MouseEvent,
  type ReactElement,
  type ReactNode,
  type RefObject,
  useEffect,
  useEffectEvent,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { generatePath, Link } from "react-router";
import type { ErrorDto, QuantityNudge } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { Path } from "../routes/paths.ts";
import { listenToTheMenus } from "../shell/menu-events.tsx";
import { LONGEST_NOTE } from "../typed-lengths.ts";
import { MissingWeight } from "./missing-weight.tsx";
import { OfferChoice } from "./offer-choice.tsx";
import type { Component, ComponentChange, RecipeCost } from "./recipe-page.ts";

type CostLine = RecipeCost["lines"][number];

/** A badge as a line draws it: its colour and its icon. */
export type BadgeShown = { readonly colour: BadgeColour; readonly icon: Icon };

/** The fields of a line a refusal is said on. */
type LineField = "quantity" | "note" | "loss" | "offer" | "onDemand";

/** The item of the menu of a component, by its id in `src-tauri/src/menu.rs`. */
export const ComponentItem = { OnDemand: "component:on-demand" } as const;

/** The name of a component as a person knows it: the article of an ingredient, or the recipe. */
export function nameOfComponent(component: Component): string {
  return component.kind === "ingredient" ? component.ingredient.name : component.recipe.name;
}

/** The page a component links to: the page of its article, or of the recipe it nests. */
function pathOfComponent(component: Component): string {
  return component.kind === "ingredient"
    ? generatePath(Path.Article, { id: component.ingredient.id })
    : generatePath(Path.Recipe, { id: component.recipe.id });
}

/** What is said on a field of a line when the core refused its change, or did not answer. */
function refusalOf(
  t: TFunction,
  failed: { readonly failure: ErrorDto } | { readonly isUnreachable: true },
  field: LineField,
): string {
  if ("isUnreachable" in failed) {
    return t("recipes.page.unreachable");
  }
  if (failed.failure.kind !== "invalid_input") {
    return t("recipes.page.changeFailed");
  }
  return t(`recipes.page.${field}Refused`);
}

type Refusal = Partial<Record<LineField, string>>;

const errorOf = (refusal: Refusal, field: LineField) => {
  const error = refusal[field];
  return error === undefined ? {} : { error };
};

/**
 * What a line costs, as the core writes it, or why it has none, in the tone of a warning: the
 * price it misses, or the conversion, which opens the conversions of its article to type the
 * weight it lacks. Nothing while its cost is read again after it was added.
 */
function useAmountOf(
  line: CostLine | undefined,
  component: Component,
  onConverted: () => Promise<void>,
): { value?: ReactNode; valueTone?: RowTone } {
  const { t } = useTranslation();
  if (line === undefined) {
    return {};
  }
  if (line.outcome === "priced") {
    return { value: line.costShown };
  }
  if (line.misses === "price") {
    return { value: t("recipes.page.withoutPrice"), valueTone: RowTone.Warn };
  }
  return {
    value:
      component.kind === "ingredient" ? (
        <MissingWeight
          articleId={component.ingredient.id}
          name={component.ingredient.name}
          onChanged={onConverted}
        />
      ) : (
        t("recipes.page.withoutConversion")
      ),
    valueTone: RowTone.Warn,
  };
}

/** The nudge minus or plus asks for, of the size of the quantity or, with Option, the finest. */
const NUDGES: Readonly<
  Record<StepDirection, { readonly sized: QuantityNudge; readonly fine: QuantityNudge }>
> = {
  [StepDirection.Down]: { sized: "down", fine: "fine_down" },
  [StepDirection.Up]: { sized: "up", fine: "fine_up" },
};

/** The buttons minus and plus of the stepper of a line, which the line finds in it. */
function buttonsOf(stepper: HTMLElement | null): {
  minus: HTMLElement | undefined;
  plus: HTMLElement | undefined;
} {
  const buttons = Array.from(stepper?.querySelectorAll<HTMLElement>("button") ?? []);
  return { minus: buttons[0], plus: buttons[buttons.length - 1] };
}

export type ComponentLineProps = {
  readonly recipeId: string;
  readonly component: Component;
  /** Its line in the cost, none while the cost is read again after it was added. */
  readonly costLine: CostLine | undefined;
  /** Its badge: the type of its article, or the category of the recipe it nests, if any. */
  readonly badge?: BadgeShown;
  /** What it is, said under its name: the type of its article, or "Recette". */
  readonly kind: string;
  /**
   * Its price grown old, after what it is: the day of the price of an ingredient, how many prices
   * grew old down a recipe; none when no price did.
   */
  readonly aged?: string;
  /**
   * The component the last right click was on, shared by the lines: the item chosen in its menu
   * comes back to every line, and the one clicked takes it.
   */
  readonly menuOf: RefObject<string | undefined>;
  readonly onChanged: (component: Component) => Promise<void>;
  /** Its bin was pressed: the line is to be hidden, and its removal sent once its banner closes. */
  readonly onRemove: (component: Component) => void;
};

/**
 * A component as a row of the list of the recipe: its badge, its name, which links to its article
 * or to its recipe, its note and, for an ingredient, its loss, each changed in place; its quantity
 * changed in place in its stepper or by minus and plus, each a nudge of its size the core takes
 * from the quantity it has; its bin, which hides it at once behind the banner that undoes it
 * (CPT-07.12); and what it costs, or what it misses in the tone of a warning. A right click opens
 * its native menu, whose item "Sur demande, hors coût" sets the component on demand or clears it
 * (CPT-14.13): what it is then says so, as the core writes it, and its cost stays on its line.
 * Every value is the core's, written; what is typed is sent as typed, and the core's
 * refusal is said beside the field.
 */
export function ComponentLine({
  recipeId,
  component,
  costLine,
  badge,
  kind,
  aged,
  menuOf,
  onChanged,
  onRemove,
}: ComponentLineProps): ReactElement {
  const { t } = useTranslation();
  // The details of the offer the line is pinned on, on lines of their own under its subtitle: the
  // quantity and the cost then stay on the line of its name, at the top.
  const [isOfferDetailed, setIsOfferDetailed] = useState(false);
  const [refusal, setRefusal] = useState<Refusal>({});
  const name = nameOfComponent(component);
  // The changes of the line, sent one after the other: a second click before the first answer
  // sends a second nudge, which the core takes from the quantity the first left.
  const changes = useRef<Promise<unknown>>(Promise.resolve());
  // The stepper, whose minus and plus are where the focus goes when minus is disabled under it, at
  // the smallest quantity.
  const stepper = useRef<HTMLSpanElement>(null);
  const amount = useAmountOf(costLine, component, () => onChanged(component));
  // Whether minus can take a nudge, as the core last answered it: a nudge down queued behind one
  // that reached the smallest quantity is dropped, not sent to be refused.
  const canNudgeDown = useRef(component.canNudgeDown);
  useEffect(() => {
    canNudgeDown.current = component.canNudgeDown;
  }, [component.canNudgeDown]);

  /**
   * Sends a change of the line once those before it are answered, keeps what the core answered,
   * and says whether it made it.
   */
  function change(
    field: LineField,
    call: () => Promise<Component>,
    beforeKept: (answered: Component) => void = () => undefined,
    isToSend: () => boolean = () => true,
  ): Promise<boolean> {
    const made = changes.current.then(async () => {
      if (!isToSend()) {
        return false;
      }
      const changed = await sent(() => answerOrError(call()));
      if ("data" in changed) {
        setRefusal({});
        beforeKept(changed.data);
        await onChanged(changed.data);
        return true;
      }
      setRefusal({ [field]: refusalOf(t, changed, field) });
      return false;
    });
    changes.current = made.catch(() => undefined);
    return made;
  }

  function nudge(way: QuantityNudge): Promise<boolean> {
    return change(
      "quantity",
      () => desktopApi.nudgeComponentQuantity(recipeId, component.id, way),
      (answered) => {
        canNudgeDown.current = answered.canNudgeDown;
        // Only when minus still has the focus: a click elsewhere meanwhile keeps where it went.
        const { minus, plus } = buttonsOf(stepper.current);
        const isDown = way === "down" || way === "fine_down";
        if (isDown && !answered.canNudgeDown && document.activeElement === minus) {
          plus?.focus();
        }
      },
      () => way === "up" || way === "fine_up" || canNudgeDown.current,
    );
  }

  /** Sends a field as it was typed; the core's refusal is said on it. Says whether it was made. */
  function commit(field: LineField, body: ComponentChange): Promise<boolean> {
    return change(field, () => desktopApi.changeComponent(recipeId, component.id, body));
  }

  const isOnDemand = component.onDemandShown !== null;
  const choose = useEffectEvent((id: string) => {
    if (menuOf.current !== component.id) {
      return;
    }
    menuOf.current = undefined;
    if (id === ComponentItem.OnDemand) {
      void commit("onDemand", { onDemand: !isOnDemand });
    }
  });
  useEffect(() => listenToTheMenus((id) => choose(id)), []);

  function openMenu(event: MouseEvent): void {
    event.preventDefault();
    menuOf.current = component.id;
    // A menu the shell could not show leaves the line as it is.
    desktopApi.openComponentMenu({ isOnDemand }).catch(() => undefined);
  }

  const forgetRefusal = () => setRefusal({});
  const isMissing = amount.valueTone === RowTone.Warn;
  return (
    <ListRow
      {...(badge === undefined ? {} : { badge })}
      title={
        <span className="component-line-name">
          <Link to={pathOfComponent(component)}>{name}</Link>
          {component.note === null ? null : (
            <span aria-hidden="true">{t("recipes.page.noteSeparator")}</span>
          )}
          <InlineField
            label={t("recipes.page.note", { name })}
            value={component.note ?? ""}
            placeholder={t("recipes.page.notePlaceholder")}
            maxLength={LONGEST_NOTE}
            onCommit={(note) => commit("note", { note })}
            onRevert={forgetRefusal}
            {...errorOf(refusal, "note")}
          />
        </span>
      }
      subtitle={
        <span className="component-line-kind">
          {kind}
          {component.onDemandShown === null ? null : (
            <span className="component-line-on-demand">
              {t("recipes.page.lossBefore")}
              {component.onDemandShown}
            </span>
          )}
          {refusal.onDemand === undefined ? null : (
            <span className="component-line-refusal" role="alert">
              {refusal.onDemand}
            </span>
          )}
          {aged === undefined ? null : (
            <span className="component-line-aged">
              {t("recipes.page.lossBefore")}
              {aged}
            </span>
          )}
          {component.kind === "ingredient" ? (
            <OfferChoice
              articleId={component.ingredient.id}
              name={name}
              offerId={component.offerId}
              variant={component.variant}
              onChoose={(asked) => commit("offer", asked)}
              onDetailed={setIsOfferDetailed}
            />
          ) : null}
          {refusal.offer === undefined ? null : (
            <span className="component-line-refusal" role="alert">
              {refusal.offer}
            </span>
          )}
          {component.kind === "ingredient" ? (
            <span
              className="component-line-loss"
              data-empty={
                component.lossValue === null && refusal.loss === undefined ? "" : undefined
              }
            >
              {t("recipes.page.lossBefore")}
              <InlineField
                after={t("recipes.page.lossAfter")}
                label={t("recipes.page.loss", { name })}
                type={FieldType.Decimal}
                value={component.lossValue ?? ""}
                placeholder={t("recipes.page.lossPlaceholder")}
                onCommit={(loss) => commit("loss", { loss })}
                onRevert={forgetRefusal}
                {...errorOf(refusal, "loss")}
              />
            </span>
          ) : null}
        </span>
      }
      {...(isMissing || aged !== undefined ? { subtitleTone: RowTone.Warn } : {})}
      isTop={component.kind === "ingredient" && component.offerId !== null && isOfferDetailed}
      {...amount}
      onContextMenu={openMenu}
    >
      <span ref={stepper} className="component-line-stepper">
        <Stepper
          label={t("recipes.page.quantity", { name })}
          value={
            <InlineField
              label={t("recipes.page.quantity", { name })}
              type={FieldType.Decimal}
              value={component.quantity.value}
              after={component.quantity.unitShown}
              onCommit={(value) =>
                commit("quantity", { quantity: { value, unit: component.quantity.unit } })
              }
              onRevert={forgetRefusal}
              {...errorOf(refusal, "quantity")}
            />
          }
          downLabel={t("recipes.page.less", { name })}
          upLabel={t("recipes.page.more", { name })}
          isDownDisabled={!component.canNudgeDown}
          onStep={(direction, isFine) => {
            void nudge(NUDGES[direction][isFine ? "fine" : "sized"]);
          }}
        />
      </span>
      <Button
        variant={ButtonVariant.Quiet}
        isSquare
        aria-label={t("recipes.page.remove", { name })}
        data-component-remove={component.id}
        onClick={() => onRemove(component)}
      >
        <Trash2Icon />
      </Button>
    </ListRow>
  );
}
