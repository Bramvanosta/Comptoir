import {
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  PlusIcon,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type RefObject, type SubmitEvent, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto, ShownChannel } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import "../creation/creation.css";
import { LONGEST_NAME } from "../typed-lengths.ts";

/** Why the core refused the creation: said on the name when it is refused, for the form otherwise. */
type Refusal = { readonly name?: string; readonly form?: string };

function refusalOf(t: TFunction, failure: ErrorDto): Refusal {
  if (failure.kind === "channel_name_already_used") {
    return { name: t("profitability.channels.nameUsed") };
  }
  if (failure.kind === "invalid_input" && failure.data.field === "name") {
    return {
      name: t(
        failure.data.reason === "empty"
          ? "profitability.channels.nameMissing"
          : "profitability.channels.nameRefused",
      ),
    };
  }
  return { form: t("profitability.channels.changeFailed") };
}

/**
 * The form of the sheet, mounted as the sheet opens, so that it opens empty: the name, sent as
 * typed, once whatever the times it is asked while it is under way. A refusal of the name is said
 * on its field, which takes the focus, any other failure under it.
 */
function CreationForm({
  nameInput,
  onCreated,
  onCancel,
}: {
  readonly nameInput: RefObject<HTMLElement | null>;
  readonly onCreated: (channel: ShownChannel) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [name, setName] = useState("");
  const [refusal, setRefusal] = useState<Refusal>({});
  const [isCreating, setIsCreating] = useState(false);
  // Read at once by a second submission: the state above is only known at the next render.
  const isUnderWay = useRef(false);

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (isUnderWay.current) {
      return;
    }
    isUnderWay.current = true;
    setIsCreating(true);
    const created = await sent(() => answerOrError(desktopApi.createChannel({ name })));
    isUnderWay.current = false;
    setIsCreating(false);
    if ("data" in created) {
      onCreated(created.data);
      return;
    }
    const refused: Refusal =
      "isUnreachable" in created
        ? { form: t("profitability.channels.unreachable") }
        : refusalOf(t, created.failure);
    setRefusal(refused);
    if (refused.name !== undefined) {
      nameInput.current?.focus();
    }
  }

  return (
    <form noValidate onSubmit={submit}>
      <SheetPart>
        <Field
          label={t("profitability.channels.creation.name")}
          value={name}
          maxLength={LONGEST_NAME}
          onValueChange={setName}
          required
          ref={nameInput}
          {...(refusal.name === undefined ? {} : { error: refusal.name })}
        />
      </SheetPart>
      {refusal.form === undefined ? null : (
        <SheetPart>
          <p className="creation-form-refusal" role="alert">
            {refusal.form}
          </p>
        </SheetPart>
      )}
      <SheetActions>
        <Button onClick={onCancel}>{t("profitability.channels.creation.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isCreating ? t("profitability.channels.creation.creating") : undefined}
        >
          {t("profitability.channels.creation.create")}
        </Button>
      </SheetActions>
    </form>
  );
}

/**
 * "Nouveau canal", the button of the toolbar, and the sheet it opens under the toolbar, its name
 * focused (`Rentabilite-canal-nouveau`). Created, the sheet closes and its owner chooses the
 * channel; cancelled, or with Escape, the focus goes back to the button. Its owner holds whether it
 * is open, so that the empty state of a station without a channel opens it too.
 */
export function ChannelCreationSheet({
  isOpen,
  onOpenChange: setIsOpen,
  onCreated,
}: {
  readonly isOpen: boolean;
  readonly onOpenChange: (isOpen: boolean) => void;
  readonly onCreated: (channel: ShownChannel) => void;
}): ReactElement {
  const { t } = useTranslation();
  const nameInput = useRef<HTMLElement>(null);
  return (
    <Sheet
      trigger={{ label: t("profitability.channels.newChannel"), icon: PlusIcon }}
      title={t("profitability.channels.newChannel")}
      width={SheetWidth.Confirmation}
      open={isOpen}
      onOpenChange={setIsOpen}
      initialFocus={nameInput}
    >
      <CreationForm
        nameInput={nameInput}
        onCreated={(channel) => {
          setIsOpen(false);
          onCreated(channel);
        }}
        onCancel={() => setIsOpen(false)}
      />
    </Sheet>
  );
}
