import { Button, ButtonType, ButtonVariant, Field, FieldType, Panel, Select } from "@comptoir/ui";
import {
  type ReactElement,
  type RefObject,
  type SubmitEvent,
  useEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type { CreationRefusal } from "../creation/use-creation.ts";
import "../creation/creation.css";
import { LONGEST_NAME, LONGEST_NOUN } from "../typed-lengths.ts";
import { isUnit, UNITS } from "./typed-yield.ts";
import {
  creationOf,
  type RecipeField,
  type TypedRecipe,
  useRecipeCreation,
} from "./use-recipe-creation.ts";

/** The fields of the form in their order, which the focus goes to the first refused of. */
const FIELDS: readonly RecipeField[] = ["name", "quantity", "noun"];

function firstRefused(refusal: CreationRefusal<RecipeField>): RecipeField | undefined {
  return FIELDS.find((field) => refusal[field] !== undefined);
}

const errorOf = (refusal: CreationRefusal<RecipeField>, field: RecipeField) => {
  const error = refusal[field];
  return error === undefined ? {} : { error };
};

/**
 * The form that creates a recipe by its name and its yield: a quantity in a unit, and the noun of
 * a piece when the unit is the piece, which a new recipe has as most recipes do. The focus is on
 * its name when it opens. What was typed is sent as typed: the field the core refuses, or a name
 * another recipe has, is said on it and takes the focus; any other failure is said under the form. Once created, the page of the recipe opens.
 */
export function RecipeCreationForm({ onCancel }: { readonly onCancel: () => void }): ReactElement {
  const { t } = useTranslation();
  const { refusal, isCreating, create } = useRecipeCreation();
  const [typed, setTyped] = useState<TypedRecipe>({
    name: "",
    quantity: "",
    unit: "piece",
    noun: t("recipes.yield.firstNoun"),
  });
  const inputs: Record<RecipeField, RefObject<HTMLElement | null>> = {
    name: useRef<HTMLElement>(null),
    quantity: useRef<HTMLElement>(null),
    noun: useRef<HTMLElement>(null),
  };

  useEffect(() => {
    inputs.name.current?.focus();
  }, [inputs.name]);

  function focusTheFirstRefused(refused: CreationRefusal<RecipeField>): void {
    const field = firstRefused(refused);
    if (field !== undefined) {
      inputs[field].current?.focus();
    }
  }

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    focusTheFirstRefused(await create(creationOf(typed)));
  }

  return (
    <Panel title={t("recipes.creation.title")}>
      <form className="creation-form" noValidate onSubmit={submit}>
        <Field
          label={t("recipes.creation.name")}
          value={typed.name}
          onValueChange={(name) => setTyped({ ...typed, name })}
          maxLength={LONGEST_NAME}
          required
          ref={inputs.name}
          {...errorOf(refusal, "name")}
        />
        <Field
          label={t("recipes.yield.quantity")}
          type={FieldType.Decimal}
          value={typed.quantity}
          onValueChange={(quantity) => setTyped({ ...typed, quantity })}
          required
          ref={inputs.quantity}
          {...errorOf(refusal, "quantity")}
        />
        <Select
          label={t("recipes.yield.unit")}
          options={UNITS.map((unit) => ({ value: unit, label: t(`unit.${unit}`) }))}
          value={typed.unit}
          onValueChange={(unit) => isUnit(unit) && setTyped({ ...typed, unit })}
          required
        />
        {typed.unit === "piece" ? (
          <Field
            label={t("recipes.yield.noun")}
            hint={t("recipes.yield.nounHint")}
            value={typed.noun}
            onValueChange={(noun) => setTyped({ ...typed, noun })}
            maxLength={LONGEST_NOUN}
            required
            ref={inputs.noun}
            {...errorOf(refusal, "noun")}
          />
        ) : null}
        {refusal.form === undefined ? null : (
          <p className="creation-form-refusal" role="alert">
            {refusal.form}
          </p>
        )}
        <div className="creation-form-actions">
          <Button
            type={ButtonType.Submit}
            variant={ButtonVariant.Primary}
            busy={isCreating ? t("recipes.creation.creating") : undefined}
          >
            {t("recipes.creation.create")}
          </Button>
          <Button onClick={onCancel}>{t("recipes.creation.cancel")}</Button>
        </div>
      </form>
    </Panel>
  );
}
