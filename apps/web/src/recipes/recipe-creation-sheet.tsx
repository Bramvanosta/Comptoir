import {
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  FieldGrid,
  FieldGridColumns,
  FieldType,
  PlusIcon,
  Select,
  Sheet,
  SheetActions,
  SheetPart,
} from "@comptoir/ui";
import { type ReactElement, type RefObject, type SubmitEvent, useRef, useState } from "react";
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

type CreationFormProps = {
  /** The category the list shows, which the recipe is created in: none for every recipe. */
  readonly categoryId: string | undefined;
  readonly nameField: RefObject<HTMLElement | null>;
  readonly onCancel: () => void;
};

/**
 * The form of the sheet, mounted as the sheet opens, so that it opens empty: the name, then the
 * yield, a quantity in a unit and the noun of a piece when the unit is the piece, which a new
 * recipe has as most recipes do. What was typed is sent as typed: the field the core refuses, or a
 * name another recipe has, is said on it and takes the focus; any other failure is said under the
 * fields. Once created, the page of the recipe opens.
 */
function CreationForm({ categoryId, nameField, onCancel }: CreationFormProps): ReactElement {
  const { t } = useTranslation();
  const { refusal, isCreating, create } = useRecipeCreation();
  const [typed, setTyped] = useState<TypedRecipe>({
    name: "",
    quantity: "",
    unit: "piece",
    noun: t("recipes.yield.firstNoun"),
  });
  const inputs: Record<RecipeField, RefObject<HTMLElement | null>> = {
    name: nameField,
    quantity: useRef<HTMLElement>(null),
    noun: useRef<HTMLElement>(null),
  };

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const sent = creationOf(typed);
    const field = firstRefused(
      await create(categoryId === undefined ? sent : { ...sent, categoryId }),
    );
    if (field !== undefined) {
      inputs[field].current?.focus();
    }
  }

  return (
    <form noValidate onSubmit={submit}>
      <SheetPart>
        <Field
          label={t("recipes.creation.name")}
          value={typed.name}
          onValueChange={(name) => setTyped({ ...typed, name })}
          maxLength={LONGEST_NAME}
          required
          ref={inputs.name}
          {...errorOf(refusal, "name")}
        />
      </SheetPart>
      <SheetPart>
        <FieldGrid columns={FieldGridColumns.Three}>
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
        </FieldGrid>
      </SheetPart>
      {refusal.form === undefined ? null : (
        <SheetPart>
          <p className="creation-form-refusal" role="alert">
            {refusal.form}
          </p>
        </SheetPart>
      )}
      <SheetActions>
        <Button onClick={onCancel}>{t("recipes.creation.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isCreating ? t("recipes.creation.creating") : undefined}
        >
          {t("recipes.creation.create")}
        </Button>
      </SheetActions>
    </form>
  );
}

export type RecipeCreationSheetProps = {
  /** The control that opens the sheet, a menu's button: the sheet then draws no trigger. */
  readonly opener?: RefObject<HTMLElement | null>;
  readonly isOpen: boolean;
  readonly onOpenChange: (isOpen: boolean) => void;
  /** The category the list shows, which the recipe is created in: none for every recipe. */
  readonly categoryId: string | undefined;
};

/**
 * "Nouvelle recette", the button of the toolbar, and the sheet it opens under the toolbar, its
 * name focused: the recipe by its name and its yield. Cancelled, or with Escape, the sheet closes
 * and the focus goes back to the button, or to the control that opened it.
 */
export function RecipeCreationSheet({
  opener,
  isOpen,
  onOpenChange,
  categoryId,
}: RecipeCreationSheetProps): ReactElement {
  const { t } = useTranslation();
  const nameField = useRef<HTMLElement>(null);
  return (
    <Sheet
      {...(opener === undefined
        ? {
            trigger: {
              label: t("recipes.list.newRecipe"),
              icon: PlusIcon,
              variant: ButtonVariant.Primary,
            },
          }
        : { opener })}
      title={t("recipes.creation.title")}
      text={t("recipes.creation.text")}
      open={isOpen}
      onOpenChange={onOpenChange}
      initialFocus={nameField}
    >
      <CreationForm
        categoryId={categoryId}
        nameField={nameField}
        onCancel={() => onOpenChange(false)}
      />
    </Sheet>
  );
}
