import {
  Button,
  ButtonSize,
  ButtonType,
  ButtonVariant,
  Field,
  FieldType,
  ListFormRow,
  Select,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type SubmitEvent, useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type * as Bindings from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import "../creation/creation.css";
import { sent } from "../api/sent.ts";
import type { CreationRefusal } from "../creation/use-creation.ts";
import { ListingStatus } from "../listing/listing.ts";
import { LONGEST_PACK_NAME } from "../typed-lengths.ts";
import type { Article } from "./article-page.ts";
import { useListedSuppliers } from "./listed-suppliers.ts";

type OfferAddition = Bindings.OfferAddition;
/** An offer as the core answers its addition. */
export type AddedOffer = Bindings.Offer;
type Unit = Bindings.Unit;
type AdditionField = "supplier" | "size" | "packName";

const UNITS: readonly Unit[] = ["gram", "kilogram", "millilitre", "litre", "piece"];
// The arguments the core names in a refusal, and the field of the form each one is.
const FIELD_OF: Readonly<Record<string, AdditionField>> = {
  supplierId: "supplier",
  packSize: "size",
  packName: "packName",
};

const isUnit = (value: string): value is Unit => UNITS.some((unit) => unit === value);

/** What a person typed and chose in the form. */
type Typed = {
  readonly supplierId: string;
  readonly size: string;
  readonly unit: Unit;
  readonly packName: string;
};

/**
 * The addition the form sends, the size and the name of the pack as they were typed, which the
 * core reads; or, when no supplier is chosen, the refusal of that choice.
 */
function additionOf(
  t: TFunction,
  typed: Typed,
  variantId: string | undefined,
): { readonly body: OfferAddition } | { readonly refusal: CreationRefusal<AdditionField> } {
  if (typed.supplierId === "") {
    return { refusal: { supplier: t("purchasing.article.supplierMissing") } };
  }
  return {
    body: {
      supplierId: typed.supplierId,
      packSize: { value: typed.size, unit: typed.unit },
      packName: typed.packName,
      ...(variantId === undefined ? {} : { variantId }),
    },
  };
}

/** What is said beside each field the core refused. */
const SAID = {
  supplier: "supplierMissing",
  size: "sizeRefused",
  packName: "packNameRefused",
} as const;

/** Why the core refused an addition, on a field or for the form. */
function refusalOf(t: TFunction, failure: Bindings.ErrorDto): CreationRefusal<AdditionField> {
  if (failure.kind === "unknown_supplier") {
    return { supplier: t("purchasing.article.supplierUnknown") };
  }
  if (failure.kind === "invalid_input") {
    const field = FIELD_OF[refusedArgument(failure.data)];
    if (field === "size" && failure.data.reason === "empty") {
      return { size: t("purchasing.article.sizeMissing") };
    }
    if (field !== undefined) {
      return { [field]: t(`purchasing.article.${SAID[field]}`) };
    }
  }
  return { form: t("purchasing.article.changeFailed") };
}

/** The first field refused, in the order of the form, which takes the focus. */
const FIELDS: readonly AdditionField[] = ["supplier", "size", "packName"];

/**
 * The form that adds an offer to the article, Prune A's `ListFormRow` at the end of the offers:
 * "Nouvelle offre", its supplier, chosen among the suppliers, the size of its pack in a unit, the
 * reference unit of the article at first, and the name of its pack, optional. A supplier not chosen is said beside its select before anything is sent; what the
 * core refuses of what was typed is said beside its field, and the first field refused takes the
 * focus; once the core has the offer, the form closes. An offer of an article with variants is
 * added to the variant it was asked from.
 */
export function OfferAdditionForm({
  article,
  variantId,
  onAdded,
  onCancel,
}: {
  readonly article: Article;
  /** The variant the offer goes into, for an article with variants. */
  readonly variantId?: string;
  /** Told the offer the core added, which the page names. */
  readonly onAdded: (added: AddedOffer) => Promise<void>;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const suppliers = useListedSuppliers();
  const [typed, setTyped] = useState<Typed>({
    supplierId: "",
    size: "",
    unit: article.referenceUnit,
    packName: "",
  });
  const [refusal, setRefusal] = useState<CreationRefusal<AdditionField>>({});
  const [isSending, setIsSending] = useState(false);
  // Read at once by a second submission: the state above is only known at the next render.
  const isUnderWay = useRef(false);
  const supplierSelect = useRef<HTMLButtonElement>(null);
  const sizeInput = useRef<HTMLElement>(null);
  const packNameInput = useRef<HTMLElement>(null);
  const headingId = useId();

  // The select of the suppliers is disabled until they are listed: it takes the focus once the
  // library has drawn it enabled.
  useEffect(() => {
    if (suppliers.status === ListingStatus.Listed) {
      requestAnimationFrame(() => supplierSelect.current?.focus());
    }
  }, [suppliers.status]);

  function focusTheFirstRefused(refused: CreationRefusal<AdditionField>): void {
    const first = FIELDS.find((field) => refused[field] !== undefined);
    const inputs = { supplier: supplierSelect, size: sizeInput, packName: packNameInput };
    if (first !== undefined) {
      inputs[first].current?.focus();
    }
  }

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const read = additionOf(t, typed, variantId);
    if ("refusal" in read) {
      setRefusal(read.refusal);
      focusTheFirstRefused(read.refusal);
      return;
    }
    if (isUnderWay.current) {
      return;
    }
    isUnderWay.current = true;
    setIsSending(true);
    const added = await sent(() => answerOrError(desktopApi.addOffer(article.id, read.body)));
    isUnderWay.current = false;
    setIsSending(false);
    if ("data" in added) {
      await onAdded(added.data);
      return;
    }
    const refused =
      "isUnreachable" in added
        ? { form: t("purchasing.article.unreachable") }
        : refusalOf(t, added.failure);
    setRefusal(refused);
    focusTheFirstRefused(refused);
  }

  const listed = suppliers.status === ListingStatus.Listed ? suppliers.listed : [];
  return (
    <ListFormRow>
      <form className="offer-addition" noValidate onSubmit={submit} aria-labelledby={headingId}>
        <p id={headingId} className="ui-label">
          {t("purchasing.article.newOffer")}
        </p>
        <Select
          label={t("purchasing.article.supplier")}
          options={listed.map(({ id, name }) => ({ value: id, label: name }))}
          placeholder={t("purchasing.article.supplierPlaceholder")}
          onValueChange={(supplierId) => setTyped({ ...typed, supplierId })}
          required
          ref={supplierSelect}
          {...(refusal.supplier === undefined ? {} : { error: refusal.supplier })}
        />
        <div className="offer-addition-pack">
          <div className="article-figure-field">
            <Field
              label={t("purchasing.article.packSize")}
              type={FieldType.Decimal}
              value={typed.size}
              onValueChange={(size) => setTyped({ ...typed, size })}
              required
              ref={sizeInput}
              {...(refusal.size === undefined ? {} : { error: refusal.size })}
            />
          </div>
          <Select
            label={t("purchasing.article.packUnit")}
            options={UNITS.map((unit) => ({
              value: unit,
              label: t(`purchasing.article.unitShort.${unit}`),
            }))}
            value={typed.unit}
            onValueChange={(unit) => isUnit(unit) && setTyped({ ...typed, unit })}
            required
          />
          <Field
            label={t("purchasing.article.packName")}
            maxLength={LONGEST_PACK_NAME}
            value={typed.packName}
            onValueChange={(packName) => setTyped({ ...typed, packName })}
            ref={packNameInput}
            {...(refusal.packName === undefined ? {} : { error: refusal.packName })}
          />
        </div>
        <p className="ui-hint">{t("purchasing.article.packNameHint")}</p>
        {suppliers.status === ListingStatus.Failed ? (
          <p className="creation-form-refusal" role="alert">
            {t("purchasing.article.suppliersFailed")}
          </p>
        ) : null}
        {suppliers.status === ListingStatus.Listed && listed.length === 0 ? (
          <p className="creation-form-refusal">{t("purchasing.article.noSupplier")}</p>
        ) : null}
        {refusal.form === undefined ? null : (
          <p className="creation-form-refusal" role="alert">
            {refusal.form}
          </p>
        )}
        <div className="article-inspector-actions">
          <Button size={ButtonSize.Small} onClick={onCancel}>
            {t("purchasing.article.cancel")}
          </Button>
          <Button
            type={ButtonType.Submit}
            size={ButtonSize.Small}
            variant={ButtonVariant.Primary}
            busy={isSending ? t("purchasing.article.adding") : undefined}
          >
            {t("purchasing.article.add")}
          </Button>
        </div>
      </form>
    </ListFormRow>
  );
}
