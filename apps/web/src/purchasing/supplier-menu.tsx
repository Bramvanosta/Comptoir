import {
  Button,
  ButtonType,
  ButtonVariant,
  EllipsisIcon,
  Field,
  FieldGrid,
  Menu,
  MenuItemTone,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type SubmitEvent, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath } from "react-router";
import type { ShownSupplier, Supplier, SupplierChange } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import "../creation/creation.css";
import { DeletionRefused, type Kept } from "../removal/deletion-refused.tsx";
import { Path } from "../routes/paths.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";
import {
  type Refusal,
  type RefusedInput,
  refusalOf,
  type SupplierChanged,
  useSupplierDeletion,
} from "./supplier-inspector.tsx";

/** The entries of the menu "…" of a supplier. */
const Action = { Rename: "rename", Note: "note", Delete: "delete" } as const;

/** The sheet a menu entry opened: the name, or the note. */
const Opened = { Name: "name", Note: "note" } as const;
type Opened = (typeof Opened)[keyof typeof Opened];

/** A field of the supplier as its sheet changes it: its label, its value, how it is sent and kept. */
type Edited = {
  readonly title: string;
  readonly label: string;
  readonly value: string;
  readonly placeholder?: string;
  readonly maxLength?: number;
  /** A note, whose line breaks are kept. */
  readonly isMultiline?: boolean;
  readonly changeOf: (typed: string) => SupplierChange;
  readonly refusedInput: RefusedInput;
  readonly keep: (answer: Supplier) => SupplierChanged;
};

/**
 * The form of a sheet that changes one field of the supplier, mounted as the sheet opens, its field
 * holding the value of now: sent once as typed, the sheet closes on the core's answer; a refusal is
 * said on the field, which keeps the focus.
 */
function FieldForm({
  supplier,
  edited,
  onChanged,
  onCancel,
}: {
  readonly supplier: ShownSupplier;
  readonly edited: Edited;
  readonly onChanged: (changed: SupplierChanged) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState(edited.value);
  const [error, setError] = useState<string | undefined>(undefined);
  const [isSaving, setIsSaving] = useState(false);
  // Read at once by a second submission: the state above is only known at the next render.
  const isUnderWay = useRef(false);

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (isUnderWay.current) {
      return;
    }
    isUnderWay.current = true;
    setIsSaving(true);
    const changed = await sent(() =>
      answerOrError(desktopApi.changeSupplier(supplier.id, edited.changeOf(typed))),
    );
    isUnderWay.current = false;
    setIsSaving(false);
    if ("data" in changed) {
      onChanged(edited.keep(changed.data));
      return;
    }
    setError(refusalOf(t, changed, edited.refusedInput));
  }

  return (
    <form noValidate onSubmit={submit}>
      <SheetPart>
        <FieldGrid>
          <Field
            label={edited.label}
            value={typed}
            onValueChange={setTyped}
            {...(edited.placeholder === undefined ? {} : { placeholder: edited.placeholder })}
            {...(edited.maxLength === undefined ? {} : { maxLength: edited.maxLength })}
            isMultiline={edited.isMultiline === true}
            {...(error === undefined ? {} : { error })}
          />
        </FieldGrid>
      </SheetPart>
      <SheetActions>
        <Button onClick={onCancel}>{t("purchasing.suppliers.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSaving ? t("purchasing.suppliers.saving") : undefined}
        >
          {t("purchasing.suppliers.save")}
        </Button>
      </SheetActions>
    </form>
  );
}

/** Why the supplier is kept, as the sheet of a deletion refused says it: its offers, each a way to its article. */
function keptOf(t: TFunction, refusal: Refusal): Kept {
  return {
    said: refusal.sentence,
    by:
      "offers" in refusal
        ? refusal.offers.map((offer) => ({
            key: offer.offerId,
            name: t("purchasing.suppliers.offer", {
              article: offer.articleName,
              pack: offer.packShown,
            }),
            path: generatePath(Path.Article, { id: offer.articleId }),
          }))
        : [],
  };
}

/**
 * The menu "…" of the inspector of a supplier, once Fournisseurs shows the spending (decisions.md,
 * "The choices of the tickets of M5", 14): "Renommer…" and "Modifier la note…" open the sheet of
 * the name or of the note, "Supprimer…" deletes it behind the banner that brings it back, as the
 * button of the screen of the suppliers does; a supplier the core keeps, its offers, says why in
 * the sheet of a deletion refused, each offer a way to its article.
 */
export function SupplierMenu({
  supplier,
  onChanged,
  onRemoved,
}: {
  readonly supplier: ShownSupplier;
  readonly onChanged: (id: string, changed: SupplierChanged) => void;
  readonly onRemoved: (supplier: ShownSupplier) => void;
}): ReactElement {
  const { t } = useTranslation();
  const trigger = useRef<HTMLElement>(null);
  const [opened, setOpened] = useState<Opened | undefined>(undefined);
  const { refusal, remove, clear } = useSupplierDeletion(supplier, onRemoved);
  const edits: Record<Opened, Edited> = {
    [Opened.Name]: {
      title: t("purchasing.suppliers.renaming", { name: supplier.name }),
      label: t("purchasing.suppliers.name"),
      value: supplier.name,
      maxLength: LONGEST_NAME,
      changeOf: (typed) => ({ name: typed }),
      refusedInput: (reason) =>
        t(
          reason === "empty"
            ? "purchasing.suppliers.nameMissing"
            : "purchasing.suppliers.nameRefused",
        ),
      keep: (answer) => ({ name: answer.name }),
    },
    [Opened.Note]: {
      title: t("purchasing.suppliers.noting", { name: supplier.name }),
      label: t("purchasing.suppliers.note"),
      value: supplier.note ?? "",
      placeholder: t("purchasing.suppliers.noNote"),
      isMultiline: true,
      // Sent as typed: the core removes a note left blank.
      changeOf: (typed) => ({ note: typed }),
      refusedInput: () => t("purchasing.suppliers.noteRefused"),
      keep: (answer) => ({ note: answer.note }),
    },
  };
  const edited = opened === undefined ? undefined : edits[opened];

  return (
    <>
      <Menu
        trigger={{
          label: t("purchasing.suppliers.actions", { name: supplier.name }),
          icon: EllipsisIcon,
          isLabelHidden: true,
        }}
        triggerRef={trigger}
        items={[
          { value: Action.Rename, label: t("purchasing.suppliers.rename") },
          { value: Action.Note, label: t("purchasing.suppliers.changeNote") },
          {
            value: Action.Delete,
            label: t("purchasing.suppliers.delete"),
            tone: MenuItemTone.Danger,
          },
        ]}
        onChoose={(value) => {
          if (value === Action.Rename) {
            setOpened(Opened.Name);
          } else if (value === Action.Note) {
            setOpened(Opened.Note);
          } else {
            void remove();
          }
        }}
      />
      <Sheet
        title={edited?.title ?? ""}
        width={SheetWidth.Confirmation}
        open={edited !== undefined}
        onOpenChange={(isOpen) => {
          if (!isOpen) {
            setOpened(undefined);
          }
        }}
        opener={trigger}
      >
        {edited === undefined ? null : (
          <FieldForm
            key={opened}
            supplier={supplier}
            edited={edited}
            onChanged={(changed) => {
              setOpened(undefined);
              onChanged(supplier.id, changed);
            }}
            onCancel={() => setOpened(undefined)}
          />
        )}
      </Sheet>
      <DeletionRefused
        title={t("purchasing.suppliers.cannotBeDeleted", { name: supplier.name })}
        kept={refusal === undefined ? undefined : keptOf(t, refusal)}
        opener={trigger}
        onClose={clear}
      />
    </>
  );
}
