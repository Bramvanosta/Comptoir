import {
  Badge,
  type BadgeColour,
  type Icon,
  Button,
  ButtonSize,
  ButtonVariant,
  InlineField,
  FieldType,
  MinusIcon,
  PlusIcon,
  Tag,
  TagTone,
  Trash2Icon,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, Link } from "react-router";
import type { ErrorDto, QuantityNudge } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { Path } from "../routes/paths.ts";
import { sent } from "../api/sent.ts";
import { LONGEST_NOTE } from "../typed-lengths.ts";
import type { Component, ComponentChange, RecipeCost } from "./recipe-page.ts";

type CostLine = RecipeCost["lines"][number];

/** A badge as a line draws it: its colour and its icon. */
export type BadgeShown = { readonly colour: BadgeColour; readonly icon: Icon };

/** The fields of a line a refusal is said on. */
type LineField = "quantity" | "note" | "loss";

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

/** What a line costs, as the core writes it, or why it has none: the price or the conversion it misses. */
function LineAmount({ line }: { readonly line: CostLine | undefined }): ReactElement | null {
  const { t } = useTranslation();
  if (line === undefined) {
    return null;
  }
  if (line.outcome === "priced") {
    return <span className="component-line-amount">{line.costShown}</span>;
  }
  return (
    <span className="component-line-amount">
      <Tag tone={TagTone.Warn}>
        {line.misses === "price"
          ? t("recipes.page.withoutPrice")
          : t("recipes.page.withoutConversion")}
      </Tag>
    </span>
  );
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
  readonly onChanged: (component: Component) => Promise<void>;
  /** Its bin was pressed: the line is to be hidden, and its removal sent once its banner closes. */
  readonly onRemove: (component: Component) => void;
};

/**
 * A component as a line of the recipe: its badge, its name, which links to its article or to its
 * recipe, its note and, for an ingredient, its loss, each changed in place; its quantity changed
 * in place or by minus and plus, each a nudge of its unit the core takes from the quantity it has;
 * what it costs; and its bin, which hides it at once behind the banner that undoes it (CPT-07.12).
 * Every value is the core's, written; what is typed is sent as typed, and the core's
 * refusal is said beside the field.
 */
export function ComponentLine({
  recipeId,
  component,
  costLine,
  badge,
  kind,
  onChanged,
  onRemove,
}: ComponentLineProps): ReactElement {
  const { t } = useTranslation();
  const [refusal, setRefusal] = useState<Refusal>({});
  const name = nameOfComponent(component);
  // The changes of the line, sent one after the other: a second click before the first answer
  // sends a second nudge, which the core takes from the quantity the first left.
  const changes = useRef<Promise<unknown>>(Promise.resolve());
  // Minus, and plus where the focus goes when minus is disabled under it, at the smallest quantity.
  const minus = useRef<HTMLElement>(null);
  const plus = useRef<HTMLElement>(null);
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
        if (way === "down" && !answered.canNudgeDown && document.activeElement === minus.current) {
          plus.current?.focus();
        }
      },
      () => way === "up" || canNudgeDown.current,
    );
  }

  /** Sends a field as it was typed; the core's refusal is said on it. Says whether it was made. */
  function commit(field: LineField, body: ComponentChange): Promise<boolean> {
    return change(field, () => desktopApi.changeComponent(recipeId, component.id, body));
  }

  const forgetRefusal = () => setRefusal({});
  return (
    <li className="component-line">
      <span className="component-line-badge">
        {badge === undefined ? null : <Badge colour={badge.colour} icon={badge.icon} />}
      </span>
      <span className="component-line-what">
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
        <span className="component-line-kind">
          {kind}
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
      </span>
      <span className="component-line-quantity">
        <Button
          size={ButtonSize.Small}
          isSquare
          aria-label={t("recipes.page.less", { name })}
          disabled={!component.canNudgeDown}
          ref={minus}
          onClick={() => nudge("down")}
        >
          <MinusIcon />
        </Button>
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
        <Button
          size={ButtonSize.Small}
          isSquare
          aria-label={t("recipes.page.more", { name })}
          ref={plus}
          onClick={() => nudge("up")}
        >
          <PlusIcon />
        </Button>
      </span>
      <LineAmount line={costLine} />
      <Button
        variant={ButtonVariant.Quiet}
        isSquare
        aria-label={t("recipes.page.remove", { name })}
        data-component-remove={component.id}
        onClick={() => onRemove(component)}
      >
        <Trash2Icon />
      </Button>
    </li>
  );
}
