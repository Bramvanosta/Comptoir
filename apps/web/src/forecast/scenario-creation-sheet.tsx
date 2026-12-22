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
import { type ReactElement, type RefObject, type SubmitEvent, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ShownScenario } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import "../creation/creation.css";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { useChargeWrite } from "./charge-writes.ts";

/**
 * The form of "Nouveau scénario", mounted as the sheet opens so that it opens empty: its name, sent
 * once as typed; a refusal of the name is said on its field, any other under it.
 */
function CreationForm({
  nameInput,
  onCreated,
  onCancel,
}: {
  readonly nameInput: RefObject<HTMLElement | null>;
  readonly onCreated: (created: ShownScenario) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [name, setName] = useState("");
  const { isSending, refusal, write } = useChargeWrite(onCreated);

  function submit(event: SubmitEvent<HTMLFormElement>): void {
    event.preventDefault();
    void write(() => desktopApi.createScenario(name)).then((isDone) => {
      if (!isDone) {
        nameInput.current?.focus();
      }
    });
  }

  return (
    <form noValidate onSubmit={submit}>
      <SheetPart>
        <Field
          label={t("forecast.scenarios.name")}
          value={name}
          maxLength={LONGEST_NAME}
          onValueChange={setName}
          required
          ref={nameInput}
          {...(refusal === undefined ? {} : { error: refusal.said })}
        />
      </SheetPart>
      <SheetActions>
        <Button onClick={onCancel}>{t("forecast.scenarios.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("forecast.scenarios.creating") : undefined}
        >
          {t("forecast.scenarios.create")}
        </Button>
      </SheetActions>
    </form>
  );
}

/**
 * "Nouveau scénario", the button of the toolbar of Scénarios, and the sheet it opens, which no
 * mockup draws (gap G-27.14-1): "Nom", "Annuler" and "Créer", the name focused. Created, the
 * sheet closes and its owner chooses the scenario; cancelled, or with Escape, the focus goes back
 * to the button.
 */
export function ScenarioCreationSheet({
  isOpen,
  onOpenChange,
  onCreated,
}: {
  readonly isOpen: boolean;
  readonly onOpenChange: (isOpen: boolean) => void;
  readonly onCreated: (created: ShownScenario) => void;
}): ReactElement {
  const { t } = useTranslation();
  const nameInput = useRef<HTMLElement>(null);
  return (
    <Sheet
      trigger={{ label: t("forecast.scenarios.new"), icon: PlusIcon }}
      title={t("forecast.scenarios.new")}
      text={t("forecast.scenarios.newText")}
      width={SheetWidth.Confirmation}
      open={isOpen}
      onOpenChange={onOpenChange}
      initialFocus={nameInput}
    >
      {isOpen ? (
        <CreationForm
          nameInput={nameInput}
          onCreated={(created) => {
            onOpenChange(false);
            onCreated(created);
          }}
          onCancel={() => onOpenChange(false)}
        />
      ) : null}
    </Sheet>
  );
}
