import { Button, ButtonType, ButtonVariant, Field, FieldType, Select } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type SubmitEvent, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type * as Bindings from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import {
  LONGEST_LINK,
  LONGEST_OFFER_DETAIL,
  LONGEST_OFFER_NOTE,
  LONGEST_PACK_NAME,
} from "../typed-lengths.ts";
import type { Offer } from "./article-page.ts";

type Unit = Bindings.Unit;
type OfferChange = Bindings.OfferChange;

const UNITS: readonly Unit[] = ["gram", "kilogram", "millilitre", "litre", "piece"];
const isUnit = (value: string): value is Unit => UNITS.some((unit) => unit === value);

/** A detail of an offer, as its field and the argument of its change name it. */
const DETAILS = ["brand", "range", "label", "link", "note"] as const;
type Detail = (typeof DETAILS)[number];

/** The fields of the form, in its order: the first refused takes the focus. */
const FIELDS = ["packSize", "packName", ...DETAILS] as const;
type EditField = (typeof FIELDS)[number];
const isEditField = (field: string): field is EditField => FIELDS.some((each) => each === field);

/** What a person typed in the form. */
type Typed = Readonly<Record<EditField, string>> & { readonly unit: Unit };

/** The form as it first shows the offer: each value as a field holds it, empty for none. */
function typedOf(offer: Offer): Typed {
  const { details } = offer;
  return {
    packSize: offer.packSizeHeld.value,
    unit: offer.packSizeHeld.unit,
    packName: offer.packName ?? "",
    brand: details.brand ?? "",
    range: details.range ?? "",
    label: details.label ?? "",
    link: details.link ?? "",
    note: details.note ?? "",
  };
}

/** The change of what differs from the offer, each as it was typed: the core removes one emptied. */
function changeOf(first: Typed, typed: Typed): OfferChange {
  let change: OfferChange = {};
  if (typed.packSize !== first.packSize || typed.unit !== first.unit) {
    change = { ...change, packSize: { value: typed.packSize, unit: typed.unit } };
  }
  for (const field of ["packName", ...DETAILS] as const) {
    if (typed[field] !== first[field]) {
      change = { ...change, [field]: typed[field] };
    }
  }
  return change;
}

/** What is said beside a field the core refused. */
function refusalOf(
  t: TFunction,
  field: EditField,
  reason: Bindings.TypedRefusal | undefined,
): string {
  if (field === "packSize") {
    return t(
      reason === "empty" ? "purchasing.article.sizeMissing" : "purchasing.article.sizeRefused",
    );
  }
  if (field === "packName") {
    return t("purchasing.article.packNameRefused");
  }
  return t(`purchasing.article.offerEdit.refused.${field}`);
}

/** The refusal of the form: beside the field the core refused, or for the whole form. */
type Refusal = Partial<Record<EditField | "form", string>>;

export type OfferEditFormProps = {
  readonly offer: Offer;
  /** The offer was changed, or nothing differed: the popover closes, and the offers are read again. */
  readonly onChanged: (isChanged: boolean) => void;
  readonly onCancel: () => void;
};

/**
 * The form of an offer in its popover (mockup Offre-modifier): "Offre de" and its supplier, then,
 * each label on the left of its field, its pack (size, unit and name), its brand, its range, its
 * label as a free text, the page of its product and its note, every one optional but the size.
 * What differs is sent as typed; what the core refuses is said beside its field, which takes the
 * focus.
 */
export function OfferEditForm({ offer, onChanged, onCancel }: OfferEditFormProps): ReactElement {
  const { t } = useTranslation();
  const [first] = useState(() => typedOf(offer));
  const [typed, setTyped] = useState<Typed>(first);
  const [refusal, setRefusal] = useState<Refusal>({});
  const [isSending, setIsSending] = useState(false);
  const inputs = useRef<Partial<Record<EditField, HTMLElement | null>>>({});
  const packId = useId();

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const change = changeOf(first, typed);
    setRefusal({});
    if (Object.keys(change).length === 0) {
      onChanged(false);
      return;
    }
    setIsSending(true);
    const changed = await sent(() => answerOrError(desktopApi.changeOffer(offer.id, change)));
    setIsSending(false);
    if ("data" in changed) {
      onChanged(true);
      return;
    }
    if ("failure" in changed && changed.failure.kind === "invalid_input") {
      const field = refusedArgument(changed.failure.data);
      if (isEditField(field)) {
        setRefusal({ [field]: refusalOf(t, field, changed.failure.data.reason) });
        inputs.current[field]?.focus();
        return;
      }
    }
    setRefusal({
      form: t(
        "isUnreachable" in changed
          ? "purchasing.article.unreachable"
          : "purchasing.article.changeFailed",
      ),
    });
  }

  const set = (field: EditField) => (text: string) => setTyped({ ...typed, [field]: text });
  const held = (field: EditField) => (input: HTMLElement | null) => {
    inputs.current[field] = input;
  };
  const errorOf = (field: EditField) =>
    refusal[field] === undefined ? {} : { error: refusal[field] };
  const detail = (field: Detail, longest: number, hint?: string) => (
    <Field
      label={t(`purchasing.article.offerEdit.${field}`)}
      value={typed[field]}
      onValueChange={set(field)}
      maxLength={longest}
      ref={held(field)}
      {...(hint === undefined ? {} : { hint })}
      {...errorOf(field)}
    />
  );
  return (
    <form className="offer-edit ui-fields-beside" noValidate onSubmit={submit}>
      <p className="offer-edit-title" aria-hidden="true">
        {t("purchasing.article.offerEdit.title", { supplier: offer.supplier.name })}
      </p>
      <fieldset className="offer-edit-pack-set" aria-labelledby={packId}>
        <div className="offer-edit-pack">
          <span id={packId} className="ui-label">
            {t("purchasing.article.packName")}
          </span>
          <div className="offer-edit-pack-fields">
            <Field
              label={t("purchasing.article.packSize")}
              isLabelHidden
              type={FieldType.Decimal}
              value={typed.packSize}
              onValueChange={set("packSize")}
              required
              ref={held("packSize")}
              {...errorOf("packSize")}
            />
            <Select
              label={t("purchasing.article.packUnit")}
              isLabelHidden
              options={UNITS.map((unit) => ({
                value: unit,
                label: t(`purchasing.article.unitShort.${unit}`),
              }))}
              value={typed.unit}
              onValueChange={(unit) => isUnit(unit) && setTyped({ ...typed, unit })}
              required
            />
            <Field
              label={t("purchasing.article.offerEdit.packName")}
              isLabelHidden
              value={typed.packName}
              onValueChange={set("packName")}
              maxLength={LONGEST_PACK_NAME}
              ref={held("packName")}
              {...errorOf("packName")}
            />
          </div>
        </div>
      </fieldset>
      {detail("brand", LONGEST_OFFER_DETAIL)}
      {detail("range", LONGEST_OFFER_DETAIL)}
      {detail("label", LONGEST_OFFER_DETAIL, t("purchasing.article.offerEdit.labelHint"))}
      {detail("link", LONGEST_LINK)}
      {detail("note", LONGEST_OFFER_NOTE)}
      {refusal.form === undefined ? null : (
        <p className="article-page-refusal" role="alert">
          {refusal.form}
        </p>
      )}
      <div className="offer-edit-actions">
        <Button onClick={onCancel}>{t("purchasing.article.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("purchasing.article.saving") : undefined}
        >
          {t("purchasing.article.save")}
        </Button>
      </div>
    </form>
  );
}
