import {
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  FieldGrid,
  FieldGridColumns,
  FieldType,
  PlusIcon,
} from "@comptoir/ui";
import {
  type ReactElement,
  type RefObject,
  type SubmitEvent,
  useEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type { ShownAppliance } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import {
  APPLIANCE_FIELDS,
  type ApplianceField,
  applianceRefusalOf,
  firstRefused,
  type Refusal,
  useWrite,
} from "./appliance-writes.ts";
import "./appliance-creation.css";

/** An appliance just created, by its identifier and its name as the core wrote it. */
export type ApplianceCreated = { readonly id: string; readonly name: string };

/**
 * What the core says of the energy of a step for the power and the utilisation typed, the step's
 * time given in minutes as its field holds them; nothing while no power is typed, or when the core
 * refuses what was typed or cannot be reached.
 */
function useEnergyOfTheStep(power: string, utilisation: string, minutes: string): string | null {
  const [said, setSaid] = useState<string | null>(null);
  useEffect(() => {
    if (power.trim() === "") {
      setSaid(null);
      return;
    }
    let isLatest = true;
    desktopApi.checkApplianceEnergy({ power, utilisation, time: minutes }).then(
      (energy) => {
        if (isLatest) {
          setSaid(energy.said);
        }
      },
      () => {
        if (isLatest) {
          setSaid(null);
        }
      },
    );
    return () => {
      isLatest = false;
    };
  }, [power, utilisation, minutes]);
  return said;
}

/**
 * The form that creates the appliance of a name the venue does not have, in a popover
 * (`Recette-etape-creer-appareil`): the name to create on the selected ground, its power and its
 * utilisation typed, 100 % until another is, the energy of the step as the core writes it, then
 * "Annuler" or "Créer". A refusal is said on its field, the focus brought to it; the name, which
 * is not typed here, is said for the form. The reading of a photo (CPT-11.11) and the steps of a
 * recipe (CPT-11.7) open it.
 */
export function ApplianceCreationForm({
  name,
  minutes,
  powerField,
  onCreated,
  onCancel,
}: {
  readonly name: string;
  /** The time of the step, in minutes as its field holds them (`35`). */
  readonly minutes: string;
  /** The field of the power, which takes the focus as the popover opens. */
  readonly powerField: RefObject<HTMLElement | null>;
  readonly onCreated: (created: ApplianceCreated) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [power, setPower] = useState("");
  const [utilisation, setUtilisation] = useState<string>(() =>
    t("profitability.appliances.utilisationGiven"),
  );
  const [refusal, setRefusal] = useState<Refusal<ApplianceField>>({});
  const { isSending, send } = useWrite();
  const said = useEnergyOfTheStep(power, utilisation, minutes);
  const utilisationField = useRef<HTMLElement>(null);

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    // The popover is drawn in a portal, under the form that holds its owner for React (the draft
    // of a photo, the times of a step): its submission stops here, and never sends that form.
    event.stopPropagation();
    let created: ShownAppliance | undefined;
    const done = await send(async () => {
      created = await desktopApi.createAppliance({ name, power, utilisation });
      return created;
    });
    if (done === undefined) {
      return;
    }
    if ("data" in done && created !== undefined) {
      onCreated({ id: created.id, name: created.name });
      return;
    }
    if (!("data" in done)) {
      const refused = applianceRefusalOf(t, done);
      // The name is the one the step holds, which the person does not type here: said for the form.
      const said = refused.name === undefined ? refused : { form: refused.name };
      setRefusal(said);
      const first = firstRefused(said, APPLIANCE_FIELDS);
      (first === "utilisation" ? utilisationField : powerField).current?.focus();
    }
  }

  return (
    <form className="appliance-creation" noValidate onSubmit={submit}>
      <div className="appliance-creation-name">
        <PlusIcon aria-hidden />
        <span className="ui-row-text">
          <b>{t("profitability.applianceCreation.title", { name })}</b>
          <small>{t("profitability.applianceCreation.none")}</small>
        </span>
      </div>
      <FieldGrid columns={FieldGridColumns.Two}>
        <Field
          label={t("profitability.appliances.power")}
          placeholder={t("profitability.appliances.powerPlaceholder")}
          type={FieldType.Decimal}
          value={power}
          onValueChange={setPower}
          ref={powerField}
          {...(refusal.power === undefined ? {} : { error: refusal.power })}
        />
        <Field
          label={t("profitability.appliances.utilisation")}
          type={FieldType.Decimal}
          value={utilisation}
          onValueChange={setUtilisation}
          ref={utilisationField}
          {...(refusal.utilisation === undefined ? {} : { error: refusal.utilisation })}
        />
      </FieldGrid>
      {said === null ? null : <p className="appliance-creation-energy">{said}</p>}
      {refusal.form === undefined ? null : (
        <p className="appliance-creation-refusal" role="alert">
          {refusal.form}
        </p>
      )}
      <div className="appliance-creation-actions">
        <Button onClick={onCancel}>{t("profitability.applianceCreation.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("profitability.applianceCreation.creating") : undefined}
        >
          {t("profitability.applianceCreation.create")}
        </Button>
      </div>
    </form>
  );
}
