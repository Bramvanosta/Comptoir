import { Button, ButtonType, ButtonVariant, Field, FieldType, Select } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type SubmitEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { LONGEST_NOUN } from "../typed-lengths.ts";
import type { Recipe } from "./recipe-page.ts";
import {
  isUnit,
  PIECE,
  type TypedYield,
  UNITS,
  type YieldField,
  yieldOf,
  yieldRefusalOf,
} from "./typed-yield.ts";

/** Why a yield was refused: on its quantity, on its noun, on its unit, or for the form. */
type YieldRefusal = Partial<Record<YieldField | "unit" | "form", string>>;

/** What the form shows of a yield when it opens: the yield of the recipe as it is. */
function typedOf(t: TFunction, recipe: Recipe): TypedYield {
  return {
    quantity: recipe.yieldValue,
    unit: recipe.yieldUnit,
    noun: recipe.yieldNoun ?? t("recipes.yield.firstNoun"),
  };
}

/** What is said when the core refused a yield, or did not answer. */
function refusalOf(t: TFunction, recipe: Recipe, failure: ErrorDto): YieldRefusal {
  if (failure.kind === "recipe_used_as_a_component") {
    const uses = failure.data.usesShown;
    return { unit: t(`recipes.page.yieldKeeps.${recipe.yieldUnit}`, { uses }) };
  }
  const refused = failure.kind === "invalid_input" ? yieldRefusalOf(t, failure.data) : undefined;
  return refused ?? { form: t("recipes.page.changeFailed") };
}

const errorOf = (refusal: YieldRefusal, field: YieldField | "unit") => {
  const error = refusal[field];
  return error === undefined ? {} : { error };
};

/**
 * The form that changes the yield of a recipe, opened from its chip: a quantity in a unit, and
 * the noun of a piece in pieces. What was typed is sent as typed and the field the core refuses is
 * said on it; a change of dimension the core refuses, since other recipes hold the recipe, is said
 * on the unit with the recipes that hold it.
 */
export function YieldForm({
  recipe,
  onChanged,
  onCancel,
}: {
  readonly recipe: Recipe;
  readonly onChanged: (recipe: Recipe) => Promise<void>;
  /** Closes the popover, nothing sent. */
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState<TypedYield>(() => typedOf(t, recipe));
  const [refusal, setRefusal] = useState<YieldRefusal>({});
  const [isSending, setIsSending] = useState(false);

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (isSending) {
      return;
    }
    setIsSending(true);
    const typedYield = yieldOf(typed);
    const change = { yield: typedYield.yield, yieldNoun: typedYield.yieldNoun ?? null };
    const changed = await sent(() => answerOrError(desktopApi.changeRecipe(recipe.id, change)));
    setIsSending(false);
    if ("data" in changed) {
      await onChanged(changed.data);
      return;
    }
    setRefusal(
      "isUnreachable" in changed
        ? { form: t("recipes.page.unreachable") }
        : refusalOf(t, recipe, changed.failure),
    );
  }

  return (
    <form className="recipe-yield-form ui-fields-beside" noValidate onSubmit={submit}>
      <Field
        label={t("recipes.yield.quantity")}
        type={FieldType.Decimal}
        value={typed.quantity}
        onValueChange={(quantity) => setTyped({ ...typed, quantity })}
        required
        {...errorOf(refusal, "quantity")}
      />
      <Select
        label={t("recipes.yield.unit")}
        options={UNITS.map((unit) => ({ value: unit, label: t(`unit.${unit}`) }))}
        value={typed.unit}
        onValueChange={(unit) => isUnit(unit) && setTyped({ ...typed, unit })}
        required
        {...errorOf(refusal, "unit")}
      />
      {typed.unit === PIECE ? (
        <Field
          label={t("recipes.yield.noun")}
          hint={t("recipes.yield.nounHint")}
          value={typed.noun}
          onValueChange={(noun) => setTyped({ ...typed, noun })}
          maxLength={LONGEST_NOUN}
          required
          {...errorOf(refusal, "noun")}
        />
      ) : null}
      {refusal.form === undefined ? null : (
        <p className="recipe-page-refusal" role="alert">
          {refusal.form}
        </p>
      )}
      <div className="recipe-yield-actions">
        <Button onClick={onCancel}>{t("recipes.page.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("recipes.page.saving") : undefined}
        >
          {t("recipes.page.save")}
        </Button>
      </div>
    </form>
  );
}
