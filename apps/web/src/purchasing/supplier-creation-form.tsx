import { Button, ButtonType, ButtonVariant, Field, Panel } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type SubmitEvent, useEffect, useRef, useState } from "react";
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
 * The form that creates a supplier by its name and, if the person wants, a note, the focus on its
 * name when it opens. The name is sent as typed; a refusal of the core, a name left empty or that
 * is no name among them, is said on the field it names, which takes the focus, any other failure
 * under the form. It is sent once, whatever the times it is asked while it is under way.
 */
export function SupplierCreationForm({
  onCreated,
  onCancel,
}: {
  readonly onCreated: (supplier: Supplier) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [name, setName] = useState("");
  const [note, setNote] = useState("");
  const [refusal, setRefusal] = useState<Refusal>({});
  const [isCreating, setIsCreating] = useState(false);
  // Read at once by a second submission: the state above is only known at the next render.
  const isUnderWay = useRef(false);
  const nameInput = useRef<HTMLElement>(null);
  const noteInput = useRef<HTMLElement>(null);

  useEffect(() => {
    nameInput.current?.focus();
  }, []);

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
    <Panel title={t("purchasing.suppliers.newSupplier")}>
      <form className="creation-form" noValidate onSubmit={submit}>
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
          optional={t("purchasing.suppliers.optional")}
          value={note}
          onValueChange={setNote}
          ref={noteInput}
          {...(refusal.note === undefined ? {} : { error: refusal.note })}
        />
        {refusal.form === undefined ? null : (
          <p className="creation-form-refusal" role="alert">
            {refusal.form}
          </p>
        )}
        <div className="creation-form-actions">
          <Button
            type={ButtonType.Submit}
            variant={ButtonVariant.Primary}
            busy={isCreating ? t("purchasing.suppliers.creating") : undefined}
          >
            {t("purchasing.suppliers.create")}
          </Button>
          <Button onClick={onCancel}>{t("purchasing.suppliers.cancel")}</Button>
        </div>
      </form>
    </Panel>
  );
}
