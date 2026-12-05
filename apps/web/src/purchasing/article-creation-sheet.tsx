import {
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  FieldType,
  PlusIcon,
  Segmented,
  Select,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type RefObject, type SubmitEvent, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { FirstOfferCreation, Unit } from "../api/bindings.ts";
import type { CreationRefusal } from "../creation/use-creation.ts";
import { ListingStatus } from "../listing/listing.ts";
import { LONGEST_NAME, LONGEST_PACK_NAME } from "../typed-lengths.ts";
import { ARTICLE_TYPES, type ArticleType, TYPE_SHOWN } from "./article-types.ts";
import { useListedSuppliers } from "./listed-suppliers.ts";
import "../creation/creation.css";
import {
  ARTICLE_FIELDS,
  type ArticleCreation,
  type ArticleField,
  useArticleCreation,
} from "./use-article-creation.ts";

/** The units a new article is dosed in, as the sheet offers them: grams, pieces, litres. */
const DOSED_IN = ["gram", "piece", "litre"] as const satisfies readonly Unit[];

/** The units of the pack of a first offer, in their order. */
const PACK_UNITS: readonly Unit[] = ["gram", "kilogram", "millilitre", "litre", "piece"];

// The supplier of no first offer, chosen until another is.
const NO_SUPPLIER = "none";

const isType = (value: string): value is ArticleType =>
  ARTICLE_TYPES.some((type) => type === value);
const isUnitOf = (units: readonly Unit[], value: string): value is Unit =>
  units.some((unit) => unit === value);

/** What a person typed and chose in the sheet. */
type Typed = {
  readonly name: string;
  readonly type: ArticleType;
  readonly unit: Unit;
  readonly supplierId: string;
  readonly size: string;
  /** The unit of the pack chosen; until one is, the unit the article is dosed in. */
  readonly packUnit: Unit | undefined;
  readonly packName: string;
  readonly amount: string;
};

// What a new article is unless the person chooses otherwise: the most common, an ingredient
// weighed in grams, without an offer.
const NOTHING_TYPED: Typed = {
  name: "",
  type: "ingredient",
  unit: "gram",
  supplierId: NO_SUPPLIER,
  size: "",
  packUnit: undefined,
  packName: "",
  amount: "",
};

/**
 * The creation the sheet sends, everything as it was typed, its first offer when a supplier is
 * chosen; or, when a field of an offer was typed without a supplier, the refusal of that choice.
 */
function creationOf(
  t: TFunction,
  typed: Typed,
): { readonly creation: ArticleCreation } | { readonly refusal: CreationRefusal<ArticleField> } {
  const article = { name: typed.name, type: typed.type, unit: typed.unit };
  if (typed.supplierId === NO_SUPPLIER) {
    const isAnOfferTyped = [typed.size, typed.packName, typed.amount].some((text) => text !== "");
    return isAnOfferTyped
      ? { refusal: { supplier: t("purchasing.article.supplierMissing") } }
      : { creation: article };
  }
  const firstOffer: FirstOfferCreation = {
    supplierId: typed.supplierId,
    packSize: { value: typed.size, unit: typed.packUnit ?? typed.unit },
    ...(typed.packName === "" ? {} : { packName: typed.packName }),
    ...(typed.amount === "" ? {} : { amount: typed.amount }),
  };
  return { creation: { ...article, firstOffer } };
}

const errorOf = (refusal: CreationRefusal<ArticleField>, field: ArticleField) => {
  const error = refusal[field];
  return error === undefined ? {} : { error };
};

/** A segmented control under its label, as Prune A's `field` draws it. */
function LabelledSegmented({
  label,
  options,
  value,
  onValueChange,
}: {
  readonly label: string;
  readonly options: readonly { readonly value: string; readonly label: string }[];
  readonly value: string;
  readonly onValueChange: (value: string) => void;
}): ReactElement {
  return (
    <div className="ui-field">
      <span className="ui-label" aria-hidden="true">
        {label}
      </span>
      <Segmented label={label} options={options} value={value} onValueChange={onValueChange} />
    </div>
  );
}

type CreationFormProps = {
  readonly nameField: RefObject<HTMLElement | null>;
  readonly onCancel: () => void;
  /** Closes the sheet once the article is created, its row selected. */
  readonly onCreated: () => void;
};

/**
 * The form of the sheet, mounted as the sheet opens, so that it opens empty: the name, the type
 * and the unit the article is dosed in, then, apart, its first offer, optional: its supplier, its
 * pack (its size, its unit and its name) and its price before tax. What was typed is sent as
 * typed: the field the core refuses is said on it and takes the focus, and nothing is created;
 * any other failure is said under the fields. Once created, the article's row is selected.
 */
function CreationForm({ nameField, onCancel, onCreated }: CreationFormProps): ReactElement {
  const { t } = useTranslation();
  const { refusal, setRefusal, isCreating, create } = useArticleCreation();
  const suppliers = useListedSuppliers();
  const [typed, setTyped] = useState<Typed>(NOTHING_TYPED);
  // Read at once by a second submission: the state of the creation is only known at the next render.
  const isUnderWay = useRef(false);
  const inputs: Record<ArticleField, RefObject<HTMLElement | null>> = {
    name: nameField,
    supplier: useRef<HTMLElement>(null),
    size: useRef<HTMLElement>(null),
    packName: useRef<HTMLElement>(null),
    amount: useRef<HTMLElement>(null),
  };

  function focusTheFirstRefused(refused: CreationRefusal<ArticleField>): void {
    const first = ARTICLE_FIELDS.find((field) => refused[field] !== undefined);
    if (first !== undefined) {
      inputs[first].current?.focus();
    }
  }

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const read = creationOf(t, typed);
    if ("refusal" in read) {
      setRefusal(read.refusal);
      focusTheFirstRefused(read.refusal);
      return;
    }
    // A second submission while the first is under way sends nothing and closes nothing.
    if (isUnderWay.current) {
      return;
    }
    isUnderWay.current = true;
    const refused = await create(read.creation);
    isUnderWay.current = false;
    if (Object.keys(refused).length === 0) {
      onCreated();
      return;
    }
    focusTheFirstRefused(refused);
  }

  const listed = suppliers.status === ListingStatus.Listed ? suppliers.listed : [];
  return (
    <form className="article-creation" noValidate onSubmit={submit}>
      <SheetPart>
        <Field
          label={t("purchasing.creation.name")}
          value={typed.name}
          onValueChange={(name) => setTyped({ ...typed, name })}
          maxLength={LONGEST_NAME}
          required
          ref={inputs.name}
          {...errorOf(refusal, "name")}
        />
        <div className="article-creation-kind">
          <LabelledSegmented
            label={t("purchasing.creation.type")}
            options={ARTICLE_TYPES.map((type) => ({
              value: type,
              label: t(TYPE_SHOWN[type].label),
            }))}
            value={typed.type}
            onValueChange={(type) => isType(type) && setTyped({ ...typed, type })}
          />
          <LabelledSegmented
            label={t("purchasing.creation.unit")}
            options={DOSED_IN.map((unit) => ({
              value: unit,
              label: t(`purchasing.creation.dosedIn.${unit}`),
            }))}
            value={typed.unit}
            onValueChange={(unit) => isUnitOf(DOSED_IN, unit) && setTyped({ ...typed, unit })}
          />
        </div>
      </SheetPart>
      <SheetPart label={t("purchasing.creation.firstOffer")} isDivided>
        <div className="article-creation-offer">
          <Select
            label={t("purchasing.article.supplier")}
            options={[
              { value: NO_SUPPLIER, label: t("purchasing.creation.noSupplier") },
              ...listed.map(({ id, name }) => ({ value: id, label: name })),
            ]}
            value={typed.supplierId}
            onValueChange={(supplierId) => setTyped({ ...typed, supplierId })}
            ref={(select) => {
              inputs.supplier.current = select;
            }}
            {...errorOf(refusal, "supplier")}
          />
          <div className="article-figure-field">
            <Field
              label={t("purchasing.article.packSize")}
              type={FieldType.Decimal}
              value={typed.size}
              onValueChange={(size) => setTyped({ ...typed, size })}
              ref={inputs.size}
              {...errorOf(refusal, "size")}
            />
          </div>
          <Select
            label={t("purchasing.article.packUnit")}
            options={PACK_UNITS.map((unit) => ({
              value: unit,
              label: t(`purchasing.article.unitShort.${unit}`),
            }))}
            value={typed.packUnit ?? typed.unit}
            onValueChange={(packUnit) =>
              isUnitOf(PACK_UNITS, packUnit) && setTyped({ ...typed, packUnit })
            }
          />
          <Field
            label={t("purchasing.article.packName")}
            maxLength={LONGEST_PACK_NAME}
            value={typed.packName}
            onValueChange={(packName) => setTyped({ ...typed, packName })}
            ref={inputs.packName}
            {...errorOf(refusal, "packName")}
          />
          <div className="article-figure-field">
            <Field
              label={t("purchasing.creation.amount")}
              type={FieldType.Decimal}
              value={typed.amount}
              onValueChange={(amount) => setTyped({ ...typed, amount })}
              after={t("purchasing.article.prices.euro")}
              ref={inputs.amount}
              {...errorOf(refusal, "amount")}
            />
          </div>
        </div>
        {suppliers.status === ListingStatus.Failed ? (
          <p className="creation-form-refusal" role="alert">
            {t("purchasing.article.suppliersFailed")}
          </p>
        ) : null}
      </SheetPart>
      {refusal.form === undefined ? null : (
        <SheetPart>
          <p className="creation-form-refusal" role="alert">
            {refusal.form}
          </p>
        </SheetPart>
      )}
      <SheetActions>
        <Button onClick={onCancel}>{t("purchasing.creation.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isCreating ? t("purchasing.creation.creating") : undefined}
        >
          {t("purchasing.creation.create")}
        </Button>
      </SheetActions>
    </form>
  );
}

export type ArticleCreationSheetProps = {
  readonly isOpen: boolean;
  readonly onOpenChange: (isOpen: boolean) => void;
};

/**
 * "Nouvel article", the button of the toolbar, and the sheet it opens under the toolbar, 640
 * wide, its name focused (P-18): the article by its name, its type and its unit, and its first
 * offer if one is given, created with it in one write. Cancelled, or with Escape, the sheet closes
 * and the focus goes back to the button.
 */
export function ArticleCreationSheet({
  isOpen,
  onOpenChange,
}: ArticleCreationSheetProps): ReactElement {
  const { t } = useTranslation();
  const nameField = useRef<HTMLElement>(null);
  return (
    <Sheet
      trigger={{
        label: t("purchasing.articles.newArticle"),
        icon: PlusIcon,
        variant: ButtonVariant.Primary,
      }}
      title={t("purchasing.creation.title")}
      text={t("purchasing.creation.text")}
      width={SheetWidth.Form}
      open={isOpen}
      onOpenChange={onOpenChange}
      initialFocus={nameField}
    >
      <CreationForm
        nameField={nameField}
        onCancel={() => onOpenChange(false)}
        onCreated={() => onOpenChange(false)}
      />
    </Sheet>
  );
}
