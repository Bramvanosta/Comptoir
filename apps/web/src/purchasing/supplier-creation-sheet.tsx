import {
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  FieldGrid,
  PlusIcon,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import {
  type ReactElement,
  type RefObject,
  type SubmitEvent,
  useEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto, Supplier, SupplierCreation } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import type { CreationRefusal } from "../creation/use-creation.ts";
import "../creation/creation.css";
import { LONGEST_NAME } from "../typed-lengths.ts";

type Refusal = CreationRefusal<"name" | "note">;

/** Why the core refused the creation: said on the name or the note when one is refused, for the form otherwise. */
function refusalOf(t: TFunction, failure: ErrorDto): Refusal {
  if (failure.kind === "supplier_name_already_used") {
    return {
      name:
        failure.data.supplier === undefined
          ? t("purchasing.suppliers.nameUsedByAnother")
          : t("purchasing.suppliers.nameUsed", { name: failure.data.supplier.name }),
    };
  }
  if (failure.kind === "invalid_input") {
    if (failure.data.field === "name") {
      return {
        name: t(
          failure.data.reason === "empty"
            ? "purchasing.suppliers.nameMissing"
            : "purchasing.suppliers.nameRefused",
        ),
      };
    }
    if (failure.data.field === "note") {
      return { note: t("purchasing.suppliers.noteRefused") };
    }
  }
  return { form: t("purchasing.suppliers.unexpected") };
}

/**
 * The form of the sheet, mounted as the sheet opens, so that it opens empty, or on the name read on
 * an invoice, selected so that typing replaces it: the name, then a note if the person wants one. The name is sent as typed; a refusal of the core, a name left empty or
 * that is no name among them, is said on the field it names, which takes the focus, any other
 * failure under the fields. It is sent once, whatever the times it is asked while it is under way.
 */
function CreationForm({
  nameInput,
  nameRead,
  onCreated,
  onCancel,
}: {
  readonly nameInput: RefObject<HTMLElement | null>;
  readonly nameRead: string | undefined;
  readonly onCreated: (supplier: Supplier) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [name, setName] = useState(nameRead ?? "");
  const [note, setNote] = useState("");
  const [refusal, setRefusal] = useState<Refusal>({});
  const [isCreating, setIsCreating] = useState(false);
  // Read at once by a second submission: the state above is only known at the next render.
  const isUnderWay = useRef(false);
  const noteInput = useRef<HTMLElement>(null);
  const isNameRead = nameRead !== undefined;

  // The name read, selected as the sheet opens: the effects of the form run before the sheet's,
  // whose focus on the name keeps the selection.
  useEffect(() => {
    if (isNameRead && nameInput.current instanceof HTMLInputElement) {
      nameInput.current.select();
    }
  }, [isNameRead, nameInput]);

  async function create(creation: SupplierCreation): Promise<void> {
    isUnderWay.current = true;
    setIsCreating(true);
    const created = await sent(() => answerOrError(desktopApi.createSupplier(creation)));
    isUnderWay.current = false;
    setIsCreating(false);
    if ("data" in created) {
      onCreated(created.data);
      return;
    }
    const refused: Refusal =
      "isUnreachable" in created
        ? { form: t("purchasing.suppliers.unreachable") }
        : refusalOf(t, created.failure);
    setRefusal(refused);
    if (refused.name !== undefined) {
      nameInput.current?.focus();
    } else if (refused.note !== undefined) {
      noteInput.current?.focus();
    }
  }

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (isUnderWay.current) {
      return;
    }
    // Sent as typed: the core takes a blank note as none.
    await create({ name, note });
  }

  return (
    <form noValidate onSubmit={submit}>
      <SheetPart>
        <FieldGrid>
          <Field
            label={t("purchasing.suppliers.name")}
            value={name}
            maxLength={LONGEST_NAME}
            onValueChange={setName}
            required
            ref={nameInput}
            {...(refusal.name === undefined ? {} : { error: refusal.name })}
          />
          <Field
            label={t("purchasing.suppliers.note")}
            placeholder={t("purchasing.suppliers.optionalNote")}
            value={note}
            onValueChange={setNote}
            ref={noteInput}
            {...(refusal.note === undefined ? {} : { error: refusal.note })}
          />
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
        <Button onClick={onCancel}>{t("purchasing.suppliers.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isCreating ? t("purchasing.suppliers.creating") : undefined}
        >
          {t("purchasing.suppliers.create")}
        </Button>
      </SheetActions>
    </form>
  );
}

export type SupplierCreationSheetProps = {
  readonly isOpen: boolean;
  readonly onOpenChange: (isOpen: boolean) => void;
  readonly onCreated: (supplier: Supplier) => void;
  /**
   * The control of the page the sheet is opened from, without a button of its own: the pop-up of
   * the supplier of an invoice, whose "Nouveau fournisseur" opens it (CPT-29.7).
   */
  readonly opener?: RefObject<HTMLElement | null>;
  /**
   * The name the reading of an invoice read and no supplier of the station has: the sheet opens on
   * it, selected, to keep or to change before the supplier is created (acceptance of 0.3.0-rc.3,
   * CPT-28).
   */
  readonly nameRead?: string;
};

/**
 * "Nouveau fournisseur", the button of the toolbar, and the sheet it opens under the toolbar, its
 * name focused, empty or the name read on an invoice: the supplier by its name and, if the person
 * wants, a note. Created, the sheet
 * closes on the supplier; cancelled, or with Escape, the focus goes back to the button, or to the
 * control it was opened from.
 */
export function SupplierCreationSheet({
  isOpen,
  onOpenChange,
  onCreated,
  opener,
  nameRead,
}: SupplierCreationSheetProps): ReactElement {
  const { t } = useTranslation();
  const nameInput = useRef<HTMLElement>(null);
  return (
    <Sheet
      {...(opener === undefined
        ? {
            trigger: {
              label: t("purchasing.suppliers.newSupplier"),
              icon: PlusIcon,
              variant: ButtonVariant.Primary,
            },
          }
        : { opener })}
      title={t("purchasing.suppliers.newSupplier")}
      width={SheetWidth.Confirmation}
      open={isOpen}
      onOpenChange={onOpenChange}
      initialFocus={nameInput}
    >
      <CreationForm
        nameInput={nameInput}
        nameRead={nameRead}
        onCreated={(supplier) => {
          onOpenChange(false);
          onCreated(supplier);
        }}
        onCancel={() => onOpenChange(false)}
      />
    </Sheet>
  );
}
