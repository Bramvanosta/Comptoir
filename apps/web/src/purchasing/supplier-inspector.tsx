import {
  Badge,
  BadgeColour,
  BadgeSize,
  ButtonSize,
  ConfirmationDialog,
  InlineField,
  Inspector,
  Trash2Icon,
  TruckIcon,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, Link } from "react-router";
import type {
  ErrorDto,
  OfferOfSupplier,
  ShownSupplier,
  Supplier,
  SupplierChange,
  TypedRefusal,
} from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import { Path } from "../routes/paths.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";

type ChangeNotDone = Exclude<Sent<Supplier, ErrorDto>, { data: Supplier }>;

/** What changed of a supplier, as the core answered it: the name, or the note. */
export type SupplierChanged = Partial<Pick<ShownSupplier, "name" | "note">>;

/** What is said beside a field whose text the core refused, by why it refused it. */
type RefusedInput = (reason: TypedRefusal | undefined) => string;

/** What is said beside a field when the core refused its change, or did not answer. */
function refusalOf(t: TFunction, failed: ChangeNotDone, refusedInput: RefusedInput): string {
  if ("isUnreachable" in failed) {
    return t("purchasing.suppliers.unreachable");
  }
  const { failure } = failed;
  if (failure.kind === "supplier_name_already_used") {
    return failure.data.supplier === undefined
      ? t("purchasing.suppliers.nameUsedByAnother")
      : t("purchasing.suppliers.nameUsed", { name: failure.data.supplier.name });
  }
  return failure.kind === "invalid_input"
    ? refusedInput(failure.data.reason)
    : t("purchasing.suppliers.changeFailed");
}

/**
 * A field of the supplier changed where it is shown: what is typed is sent once, and the core's
 * answer shown, or its refusal said beside the field.
 */
function useFieldChange(
  supplier: ShownSupplier,
  onChanged: (id: string, changed: SupplierChanged) => void,
) {
  const { t } = useTranslation();
  const [error, setError] = useState<string | undefined>(undefined);

  async function change(
    sentChange: SupplierChange,
    refusedInput: RefusedInput,
    keep: (answered: Supplier) => SupplierChanged,
  ): Promise<boolean> {
    const changed = await sent(() =>
      answerOrError(desktopApi.changeSupplier(supplier.id, sentChange)),
    );
    if ("data" in changed) {
      setError(undefined);
      onChanged(supplier.id, keep(changed.data));
      return true;
    }
    setError(refusalOf(t, changed, refusedInput));
    return false;
  }

  return { error, setError, change };
}

/** The name of the supplier, sent as it was typed, a refusal of the core said beside it. */
function SupplierName({
  supplier,
  onChanged,
}: {
  readonly supplier: ShownSupplier;
  readonly onChanged: (id: string, changed: SupplierChanged) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { error, setError, change } = useFieldChange(supplier, onChanged);

  function rename(typed: string): Promise<boolean> {
    // Only the name is taken from the answer: a change of the note sent meanwhile keeps its own.
    return change(
      { name: typed },
      (reason) =>
        t(
          reason === "empty"
            ? "purchasing.suppliers.nameMissing"
            : "purchasing.suppliers.nameRefused",
        ),
      (answer) => ({
        name: answer.name,
      }),
    );
  }

  return (
    <div className="supplier-field">
      <p className="ui-label">{t("purchasing.suppliers.name")}</p>
      <InlineField
        label={t("purchasing.suppliers.nameOfTheSupplier")}
        value={supplier.name}
        maxLength={LONGEST_NAME}
        onCommit={rename}
        onRevert={() => setError(undefined)}
        {...(error === undefined ? {} : { error })}
      />
    </div>
  );
}

/** The note of the supplier, of several lines; emptied, it is removed. The core judges it. */
function SupplierNote({
  supplier,
  onChanged,
}: {
  readonly supplier: ShownSupplier;
  readonly onChanged: (id: string, changed: SupplierChanged) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { error, setError, change } = useFieldChange(supplier, onChanged);

  function changeNote(typed: string): Promise<boolean> {
    // Sent as typed: the core removes a note left blank.
    return change(
      { note: typed },
      () => t("purchasing.suppliers.noteRefused"),
      (answer) => ({
        note: answer.note,
      }),
    );
  }

  return (
    <div className="supplier-field">
      <p className="ui-label">{t("purchasing.suppliers.note")}</p>
      <InlineField
        label={t("purchasing.suppliers.noteOfTheSupplier")}
        value={supplier.note ?? ""}
        placeholder={t("purchasing.suppliers.noNote")}
        isMultiline
        onCommit={changeNote}
        onRevert={() => setError(undefined)}
        {...(error === undefined ? {} : { error })}
      />
    </div>
  );
}

/** Why the supplier was kept: a sentence, or the sentence and its offers, each a link to its article. */
type Refusal =
  | { readonly sentence: string }
  | { readonly sentence: string; readonly offers: readonly OfferOfSupplier[] };

/** The refusal of a deletion, said at once: its offers as the lines of their articles say them. */
function DeletionRefusal({ refusal }: { readonly refusal: Refusal }): ReactElement {
  const { t } = useTranslation();
  return (
    <div className="supplier-refusal" role="alert">
      <p>{refusal.sentence}</p>
      {"offers" in refusal ? (
        <ul>
          {refusal.offers.map((offer) => (
            <li key={offer.offerId}>
              <Link to={generatePath(Path.Article, { id: offer.articleId })}>
                {t("purchasing.suppliers.offer", {
                  article: offer.articleName,
                  pack: offer.packShown,
                })}
              </Link>
            </li>
          ))}
        </ul>
      ) : null}
    </div>
  );
}

/**
 * The button that deletes the supplier, after a question that a destructive answer only
 * confirms: once the core has deleted it, or no longer has it, it leaves the list; a supplier with
 * offers is kept, and each of them is named, with the way to its article.
 */
function SupplierDeletion({
  supplier,
  onDeleted,
}: {
  readonly supplier: ShownSupplier;
  readonly onDeleted: (supplier: ShownSupplier) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [refusal, setRefusal] = useState<Refusal | undefined>(undefined);

  async function remove(): Promise<void> {
    setRefusal(undefined);
    const deleted = await sent(() => answerOrError(desktopApi.deleteSupplier(supplier.id)));
    if ("isUnreachable" in deleted) {
      setRefusal({ sentence: t("purchasing.suppliers.unreachable") });
      return;
    }
    if ("data" in deleted || deleted.failure.kind === "unknown_supplier") {
      onDeleted(supplier);
      return;
    }
    const { failure } = deleted;
    setRefusal(
      failure.kind === "supplier_in_use"
        ? {
            sentence: t("purchasing.suppliers.inUse", {
              offers: failure.data.offersShown,
              removal: failure.data.removalShown,
            }),
            offers: failure.data.offers,
          }
        : { sentence: t("purchasing.suppliers.changeFailed") },
    );
  }

  return (
    <>
      {refusal === undefined ? null : <DeletionRefusal refusal={refusal} />}
      <div className="supplier-deletion">
        <ConfirmationDialog
          trigger={{
            label: t("purchasing.suppliers.deleteSupplier"),
            icon: Trash2Icon,
            size: ButtonSize.Small,
          }}
          title={t("purchasing.suppliers.deleteTitle")}
          sentence={t("purchasing.suppliers.deleteSentence", { name: supplier.name })}
          confirmLabel={t("purchasing.suppliers.deleteSupplier")}
          cancelLabel={t("purchasing.suppliers.cancel")}
          isDestructive
          onConfirm={() => {
            void remove();
          }}
        />
      </div>
    </>
  );
}

/**
 * The inspector of the supplier selected (CPT-25.22), its version of M1: its header, the badge of a
 * supplier, its name and its note; then "Le fournisseur", its name and its note changed where they
 * are shown, and its deletion. What is bought from it belongs to the supplier report (M3).
 */
export function SupplierInspector({
  supplier,
  onChanged,
  onDeleted,
}: {
  readonly supplier: ShownSupplier;
  readonly onChanged: (id: string, changed: SupplierChanged) => void;
  readonly onDeleted: (supplier: ShownSupplier) => void;
}): ReactElement {
  const { t } = useTranslation();
  const headingId = useId();
  return (
    <Inspector label={t("purchasing.suppliers.inspector")}>
      <div className="supplier-inspector-head">
        <Badge colour={BadgeColour.TypeFournisseur} icon={TruckIcon} size={BadgeSize.Large} />
        <div>
          <h2 className="supplier-inspector-name">{supplier.name}</h2>
          <p className="supplier-inspector-note">
            {supplier.note ?? t("purchasing.suppliers.withoutNote")}
          </p>
        </div>
      </div>
      <section className="supplier-inspector-part" aria-labelledby={headingId}>
        <h3 id={headingId} className="supplier-inspector-heading">
          {t("purchasing.suppliers.theSupplier")}
        </h3>
        <SupplierName supplier={supplier} onChanged={onChanged} />
        <SupplierNote supplier={supplier} onChanged={onChanged} />
        <SupplierDeletion supplier={supplier} onDeleted={onDeleted} />
      </section>
    </Inspector>
  );
}
