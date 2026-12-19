import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonSize,
  InlineField,
  Inspector,
  Trash2Icon,
  TruckIcon,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, Link, useLocation } from "react-router";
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
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { Path } from "../routes/paths.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";

export type ChangeNotDone = Exclude<Sent<Supplier, ErrorDto>, { data: Supplier }>;

/** What changed of a supplier, as the core answered it: the name, or the note. */
export type SupplierChanged = Partial<Pick<ShownSupplier, "name" | "note">>;

/** What is said beside a field whose text the core refused, by why it refused it. */
export type RefusedInput = (reason: TypedRefusal | undefined) => string;

/** What is said beside a field when the core refused its change, or did not answer. */
export function refusalOf(t: TFunction, failed: ChangeNotDone, refusedInput: RefusedInput): string {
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
export type Refusal =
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
 * The button that deletes the supplier, behind the banner that brings it back, as the deletion of
 * an article (decisions.md, "A deletion written at once, undone from the journal"): it leaves the
 * list and the deletion is sent at once; a supplier the core kept shows again with why under the
 * banner. A supplier with offers is not hidden: the core is asked at once, keeps it, and each
 * of its offers is named, with the way to its article.
 */
function SupplierDeletion({
  supplier,
  onRemoved,
}: {
  readonly supplier: ShownSupplier;
  readonly onRemoved: (supplier: ShownSupplier) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, remove } = useSupplierDeletion(supplier, onRemoved);

  return (
    <>
      {refusal === undefined ? null : <DeletionRefusal refusal={refusal} />}
      <div className="supplier-deletion">
        <Button size={ButtonSize.Small} onClick={() => void remove()}>
          <Trash2Icon aria-hidden />
          {t("purchasing.suppliers.deleteSupplier")}
        </Button>
      </div>
    </>
  );
}

/**
 * The deletion of a supplier, as its button in the inspector and "Supprimer…" of its menu send it:
 * behind the banner that brings it back, or refused at once for a supplier with offers, why said
 * in `refusal` until it is asked again or `clear`ed.
 */
export function useSupplierDeletion(
  supplier: ShownSupplier,
  onRemoved: (supplier: ShownSupplier) => void,
) {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const { removeLater } = usePendingRemovals();
  const [refusal, setRefusal] = useState<Refusal | undefined>(undefined);

  /** Sends the deletion: nothing once it went through or the core no longer has the supplier. */
  async function send(): Promise<Refusal | undefined> {
    const deleted = await sent(() => answerOrError(desktopApi.deleteSupplier(supplier.id)));
    if ("isUnreachable" in deleted) {
      return { sentence: t("purchasing.suppliers.unreachable") };
    }
    if ("data" in deleted || deleted.failure.kind === "unknown_supplier") {
      return undefined;
    }
    const { failure } = deleted;
    return failure.kind === "supplier_in_use"
      ? {
          sentence: t("purchasing.suppliers.inUse", {
            offers: failure.data.offersShown,
            removal: failure.data.removalShown,
          }),
          offers: failure.data.offers,
        }
      : { sentence: t("purchasing.suppliers.changeFailed") };
  }

  async function remove(): Promise<void> {
    setRefusal(undefined);
    if (supplier.hasOffers) {
      setRefusal(await send());
      return;
    }
    removeLater({
      id: supplier.id,
      message: t("purchasing.suppliers.removed", { name: supplier.name }),
      page: pathname,
      send: async () => {
        const refused = await send();
        return refused === undefined
          ? undefined
          : t("purchasing.suppliers.notDeleted", { name: supplier.name, why: refused.sentence });
      },
      undo: () => undoneOrSaid(t, { kind: "supplier", id: supplier.id }),
    });
    onRemoved(supplier);
  }

  return { refusal, remove, clear: () => setRefusal(undefined) };
}

/**
 * The inspector of the supplier selected (CPT-25.22), its version of M1: its header, the badge of a
 * supplier, its name and its note; then "Le fournisseur", its name and its note changed where they
 * are shown, and its deletion. What is bought from it belongs to the supplier report (M3).
 */
export function SupplierInspector({
  supplier,
  onChanged,
  onRemoved,
}: {
  readonly supplier: ShownSupplier;
  readonly onChanged: (id: string, changed: SupplierChanged) => void;
  /** The supplier hidden behind the banner of its deletion, the list read again once it is sent. */
  readonly onRemoved: (supplier: ShownSupplier) => void;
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
        <SupplierDeletion supplier={supplier} onRemoved={onRemoved} />
      </section>
    </Inspector>
  );
}
