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
import type { Article } from "./article-page.ts";
import { useListedSuppliers } from "./listed-suppliers.ts";
import { PackFormat, PackNameField } from "./pack-fields.tsx";
import { amountRefusal, dateRefusal } from "./price-addition-form.tsx";

type OfferAddition = Bindings.OfferAddition;
/** An offer as the core answers its addition. */
export type AddedOffer = Bindings.Offer;
type Unit = Bindings.Unit;
type AdditionField = "supplier" | "size" | "packName" | "amount" | "date";

// The arguments the core names in a refusal, and the field of the form each one is.
const FIELD_OF: Readonly<Record<string, AdditionField>> = {
  supplierId: "supplier",
  packSize: "size",
  packName: "packName",
  amount: "amount",
  date: "date",
};

/** What a person typed and chose in the form. */
type Typed = {
  readonly supplierId: string;
  readonly size: string;
  readonly unit: Unit;
  readonly packName: string;
  /** The amount of its first price, empty for an offer without a price yet. */
  readonly amount: string;
  /** The day of that price; until the person types another, today as the core writes it. */
  readonly date: string | undefined;
};

/** Where the offer goes and the day its price applies from unless another is typed. */
type AdditionContext = { readonly variantId: string | undefined; readonly today: string };

/**
 * The addition the form sends, the size and the name of the pack as they were typed, which the
 * core reads, and its first price once an amount is typed, its day and its amount as typed; or,
 * when no supplier is chosen, the refusal of that choice.
 */
function additionOf(
  t: TFunction,
  typed: Typed,
  { variantId, today }: AdditionContext,
): { readonly body: OfferAddition } | { readonly refusal: CreationRefusal<AdditionField> } {
  if (typed.supplierId === "") {
    return { refusal: { supplier: t("purchasing.article.supplierMissing") } };
  }
  const isPriced = typed.amount.trim() !== "";
  return {
    body: {
      supplierId: typed.supplierId,
      packSize: { value: typed.size, unit: typed.unit },
      packName: typed.packName,
      ...(variantId === undefined ? {} : { variantId }),
      ...(isPriced ? { price: { date: typed.date ?? today, amount: typed.amount } } : {}),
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
    if (field === "amount") {
      return { amount: amountRefusal(t, failure.data.reason) };
    }
    if (field === "date") {
      return { date: dateRefusal(t, failure.data.reason) };
    }
    if (field !== undefined) {
      return { [field]: t(`purchasing.article.${SAID[field]}`) };
    }
  }
  return { form: t("purchasing.article.changeFailed") };
}

/** The first field refused, in the order of the form, which takes the focus. */
const FIELDS: readonly AdditionField[] = ["supplier", "size", "packName", "amount", "date"];

/**
 * The form that adds an offer to the article, Prune A's `ListFormRow` at the end of the offers:
 * "Nouvelle offre", its supplier, chosen among the suppliers, the format of its pack, a size in a
 * unit, the reference unit of the article at first, and its container, the name of the pack,
 * optional, then its first price, optional too: "Prix HT", the amount of the pack before tax, and
 * "Depuis le", today at the venue as the core writes it until the person types another day, sent
 * with the offer once an amount is typed, so that the core adds both in one write or neither. The
 * unit price of the article is not shown while it is typed: no command computes it for a price
 * typed, and the screen computes nothing. A supplier not chosen is said beside its select before
 * anything is sent; what the core refuses of what was typed is said beside its field, and the
 * first field refused takes the focus; once the core has the offer, the form closes. An offer of
 * an article with variants is added to the variant it was asked from.
 */
export function OfferAdditionForm({
  article,
  today,
  variantId,
  onAdded,
  onCancel,
}: {
  readonly article: Article;
  /** Today at the venue as the core writes the day of a price: `30 nov. 2026`. */
  readonly today: string;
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
    amount: "",
    date: undefined,
  });
  const [refusal, setRefusal] = useState<CreationRefusal<AdditionField>>({});
  const [isSending, setIsSending] = useState(false);
  // Read at once by a second submission: the state above is only known at the next render.
  const isUnderWay = useRef(false);
  const supplierSelect = useRef<HTMLButtonElement>(null);
  const sizeInput = useRef<HTMLElement>(null);
  const packNameInput = useRef<HTMLElement>(null);
  const amountInput = useRef<HTMLElement>(null);
  const dateInput = useRef<HTMLElement>(null);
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
    const inputs = {
      supplier: supplierSelect,
      size: sizeInput,
      packName: packNameInput,
      amount: amountInput,
      date: dateInput,
    };
    if (first !== undefined) {
      inputs[first].current?.focus();
    }
  }

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const read = additionOf(t, typed, { variantId, today });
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
          <PackFormat
            size={typed.size}
            unit={typed.unit}
            onSizeChange={(size) => setTyped({ ...typed, size })}
            onUnitChange={(unit) => setTyped({ ...typed, unit })}
            sizeRef={sizeInput}
            {...(refusal.size === undefined ? {} : { error: refusal.size })}
          />
          <PackNameField
            value={typed.packName}
            onValueChange={(packName) => setTyped({ ...typed, packName })}
            inputRef={packNameInput}
            {...(refusal.packName === undefined ? {} : { error: refusal.packName })}
          />
        </div>
        <div className="offer-addition-price">
          <div className="article-figure-field">
            <Field
              label={t("purchasing.article.price")}
              type={FieldType.Decimal}
              value={typed.amount}
              onValueChange={(amount) => setTyped({ ...typed, amount })}
              after={t("purchasing.article.prices.euro")}
              ref={amountInput}
              {...(refusal.amount === undefined ? {} : { error: refusal.amount })}
            />
          </div>
          <Field
            label={t("purchasing.article.priceSince")}
            type={FieldType.Text}
            value={typed.date ?? today}
            onValueChange={(date) => setTyped({ ...typed, date })}
            ref={dateInput}
            {...(refusal.date === undefined ? {} : { error: refusal.date })}
          />
        </div>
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
