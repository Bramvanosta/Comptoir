import {
  Button,
  ButtonType,
  ButtonVariant,
  Checkbox,
  Field,
  FieldType,
  Select,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type SubmitEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto, RecipeChange } from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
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

/** The fields of the form a refusal is said on: those of the yield, its unit and the weight. */
type FormField = YieldField | "unit" | "weight";

/**
 * Why a yield was refused: on its quantity, on its noun, on its unit, on the weight of a piece
 * after baking, or for the form.
 */
type YieldRefusal = Partial<Record<FormField | "form", string>>;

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
  if (failure.kind !== "invalid_input") {
    return { form: t("recipes.page.changeFailed") };
  }
  if (refusedArgument(failure.data) === "pieceWeightAfterBaking") {
    return { weight: t("recipes.yield.weightAfterBakingRefused") };
  }
  return yieldRefusalOf(t, failure.data) ?? { form: t("recipes.page.changeFailed") };
}

/**
 * What the form sends: the yield as typed, the weight of a piece after baking when it changed for
 * a yield in pieces (in the unit its field holds it in, removed when emptied; a yield that leaves
 * pieces gives it up in the core), and the mark without nutrition values when it changed.
 */
function changeOf(
  recipe: Recipe,
  typed: TypedYield,
  weight: string,
  isWithoutValues: boolean,
): RecipeChange {
  const typedYield = yieldOf(typed);
  const kept = recipe.pieceWeightAfterBaking;
  const isWeightChanged = typed.unit === PIECE && weight !== (kept?.value ?? "");
  return {
    yield: typedYield.yield,
    yieldNoun: typedYield.yieldNoun ?? null,
    ...(isWeightChanged
      ? {
          pieceWeightAfterBaking:
            weight === "" ? null : { value: weight, unit: kept?.unit ?? "gram" },
        }
      : {}),
    ...(isWithoutValues === recipe.withoutNutritionValues
      ? {}
      : { withoutNutritionValues: isWithoutValues }),
  };
}

const errorOf = (refusal: YieldRefusal, field: FormField) => {
  const error = refusal[field];
  return error === undefined ? {} : { error };
};

/**
 * The form that changes the yield of a recipe, opened from its chip: a quantity in a unit, and
 * in pieces the noun of a piece and what a piece weighs after baking (mockup M1), then the mark
 * without nutrition values (mockup M13). What was typed is sent as typed and the field the core
 * refuses is said on it; a change of dimension the core refuses, since other recipes hold the
 * recipe, is said on the unit with the recipes that hold it.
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
  const [weight, setWeight] = useState(recipe.pieceWeightAfterBaking?.value ?? "");
  const [isWithoutValues, setIsWithoutValues] = useState(recipe.withoutNutritionValues);
  const [refusal, setRefusal] = useState<YieldRefusal>({});
  const [isSending, setIsSending] = useState(false);

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (isSending) {
      return;
    }
    setIsSending(true);
    const change = changeOf(recipe, typed, weight, isWithoutValues);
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
      <p className="recipe-yield-title" aria-hidden="true">
        {t("recipes.page.yieldTitle")}
      </p>
      <Field
        label={t("recipes.yield.quantity")}
        type={FieldType.Decimal}
        isFigure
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
      {typed.unit === PIECE ? (
        <div className="recipe-yield-weight">
          <Field
            label={t("recipes.yield.weightAfterBaking")}
            hint={t("recipes.yield.weightAfterBakingHint")}
            type={FieldType.Decimal}
            isFigure
            after={t(
              recipe.pieceWeightAfterBaking?.unit === "kilogram"
                ? "recipes.yield.kilogram"
                : "recipes.yield.gram",
            )}
            value={weight}
            onValueChange={setWeight}
            {...errorOf(refusal, "weight")}
          />
        </div>
      ) : null}
      <div className="recipe-yield-mark">
        <Checkbox
          label={t("recipes.yield.withoutValues")}
          hint={t("recipes.yield.withoutValuesHint")}
          checked={isWithoutValues}
          onCheckedChange={setIsWithoutValues}
        />
      </div>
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
