import {
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  FieldGrid,
  FieldGridColumns,
  FieldType,
  Line,
  Menu,
  PlusIcon,
  Popover,
  SparklesIcon,
  Tag,
  TagTone,
  TriggerLook,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import {
  type ReactElement,
  type ReactNode,
  type RefObject,
  type SubmitEvent,
  useCallback,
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
} from "../profitability/appliance-writes.ts";
import { type ApplianceChosen, type KeptStep, namesAnUnknownAppliance } from "./draft-kept.ts";

/**
 * The mark of what the reading proposed in the place of what the sheet writes: the sparkles,
 * named "Interprété par l'IA" for assistive technology. A value taken as written has none.
 */
export function InterpretedMark(): ReactElement {
  const { t } = useTranslation();
  return (
    <span
      className="draft-interpreted"
      role="img"
      aria-label={t("recipes.photo.draft.interpreted")}
    >
      <SparklesIcon />
    </span>
  );
}

/**
 * The appliances of the venue, read once the draft names one it does not have, and again once
 * one is created from the draft; none until then, or when nothing asks them.
 */
export function useAppliances(isAsked: boolean): {
  readonly appliances: readonly ShownAppliance[];
  readonly readAgain: () => void;
} {
  const [appliances, setAppliances] = useState<readonly ShownAppliance[]>([]);
  const isShown = useRef(true);
  const read = useCallback(() => {
    desktopApi.listAppliances().then(
      (listed) => {
        if (isShown.current) {
          setAppliances(listed);
        }
      },
      () => undefined,
    );
  }, []);
  useEffect(() => {
    isShown.current = true;
    if (isAsked) {
      read();
    }
    return () => {
      isShown.current = false;
    };
  }, [isAsked, read]);
  return { appliances, readAgain: read };
}

/** What the core says of the energy of the step for the power and the utilisation typed. */
function useEnergyOfTheStep(power: string, utilisation: string, minutes: number): string | null {
  const [said, setSaid] = useState<string | null>(null);
  useEffect(() => {
    if (power.trim() === "") {
      setSaid(null);
      return;
    }
    let isLatest = true;
    desktopApi.checkApplianceEnergy({ power, utilisation, time: String(minutes) }).then(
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
 * The popover that creates the appliance of a name the venue does not have (the popover of a
 * step, `Recette-etape-creer-appareil`): the name to create, its power and its utilisation typed,
 * 100 % until another is, the energy of the step as the core writes it, then "Annuler" or
 * "Créer". A refusal is said on its field; once created, the step uses the appliance.
 */
function ApplianceCreationForm({
  name,
  minutes,
  powerField,
  onCreated,
  onCancel,
}: {
  readonly name: string;
  readonly minutes: number;
  readonly powerField: RefObject<HTMLElement | null>;
  readonly onCreated: (created: ApplianceChosen) => void;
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
    // The popover is drawn in a portal, under the form of the draft for React: its submission
    // stops here, and never creates the recipe.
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
      // The name is the one read, which the person does not type here: said for the form.
      const said = refused.name === undefined ? refused : { form: refused.name };
      setRefusal(said);
      const first = firstRefused(said, APPLIANCE_FIELDS);
      (first === "utilisation" ? utilisationField : powerField).current?.focus();
    }
  }

  return (
    <form className="draft-appliance-creation" noValidate onSubmit={submit}>
      <div className="draft-appliance-creation-name">
        <PlusIcon aria-hidden />
        <span className="ui-row-text">
          <b>{t("recipes.photo.draft.applianceCreation.title", { name })}</b>
          <small>{t("recipes.photo.draft.applianceCreation.none")}</small>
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
      {said === null ? null : <p className="draft-appliance-energy">{said}</p>}
      {refusal.form === undefined ? null : (
        <p className="draft-refusal" role="alert">
          {refusal.form}
        </p>
      )}
      <div className="draft-appliance-actions">
        <Button onClick={onCancel}>{t("recipes.photo.draft.applianceCreation.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("recipes.photo.draft.applianceCreation.creating") : undefined}
        >
          {t("recipes.photo.draft.applianceCreation.create")}
        </Button>
      </div>
    </form>
  );
}

/** What the menu of a name the venue does not have tells, beside the appliances' identifiers. */
const CREATE = "create";
const KEEP = "keep";
const OF_AN_APPLIANCE = "appliance:";

/** A time of a step as its line writes it: `Repos 1 h 15`, `Four ventilé 20 min`. */
function timesOf(t: TFunction, { read }: KeptStep): readonly string[] {
  return [
    read.workingShown === null ? null : t("recipes.steps.working", { time: read.workingShown }),
    read.restingShown === null ? null : t("recipes.steps.resting", { time: read.restingShown }),
  ].filter((time) => time !== null);
}

/**
 * The appliance of a step whose name the venue does not have (`Photo-appareils`): "aucun
 * appareil de ce nom" in orange while no appliance is chosen, then the name and its time, which
 * open the menu that links it (`Photo-appareil-relier`): the appliances of the venue with their
 * power, then "Créer l'appareil « nom »…", which opens its popover, and "Garder « nom » sans
 * appareil", which keeps the mark.
 */
function UnknownAppliance({
  step,
  appliances,
  onChange,
  onCreated,
}: {
  readonly step: KeptStep;
  readonly appliances: readonly ShownAppliance[];
  readonly onChange: (step: KeptStep) => void;
  readonly onCreated: () => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const [isCreating, setIsCreating] = useState(false);
  const trigger = useRef<HTMLElement>(null);
  const powerField = useRef<HTMLElement>(null);
  const { appliance } = step.read;
  if (appliance === null) {
    return null;
  }
  const name = appliance.name;
  const label = t("recipes.steps.appliance", {
    name: step.chosen?.name ?? name,
    time: appliance.timeShown,
  });
  return (
    <span className="draft-step-appliance">
      {step.chosen === null ? (
        <Tag tone={TagTone.Warn}>{t("recipes.photo.draft.noApplianceOfThatName")}</Tag>
      ) : null}
      <Menu
        trigger={{
          look: TriggerLook.Text,
          label,
          name: t("recipes.photo.draft.applianceOfTheStep", { appliance: label }),
        }}
        triggerRef={trigger}
        isAlignedOnTheStart
        items={[
          ...appliances.map((one) => ({
            value: `${OF_AN_APPLIANCE}${one.id}`,
            label: one.name,
            figure: one.power,
          })),
          {
            value: CREATE,
            label: t("recipes.photo.draft.createAppliance", { name }),
            isSeparated: true,
          },
          { value: KEEP, label: t("recipes.photo.draft.keepName", { name }) },
        ]}
        onChoose={(value) => {
          if (value === CREATE) {
            // Once the menu is gone and the focus is back on its name: the sheet the draft is in
            // holds the focus, and gives it to itself as the menu leaves, which would close a
            // popover opened in the same turn.
            setTimeout(() => setIsCreating(true), 0);
            return;
          }
          if (value === KEEP) {
            onChange({ ...step, chosen: null });
            return;
          }
          const chosen = appliances.find((one) => `${OF_AN_APPLIANCE}${one.id}` === value);
          if (chosen !== undefined) {
            onChange({ ...step, chosen: { id: chosen.id, name: chosen.name } });
          }
        }}
      />
      <Popover
        anchor={trigger}
        label={t("recipes.photo.draft.applianceCreation.title", { name })}
        open={isCreating}
        onOpenChange={setIsCreating}
        initialFocus={powerField}
      >
        <ApplianceCreationForm
          name={name}
          minutes={appliance.minutes}
          powerField={powerField}
          onCreated={(created) => {
            setIsCreating(false);
            onChange({ ...step, chosen: created });
            onCreated();
          }}
          onCancel={() => setIsCreating(false)}
        />
      </Popover>
    </span>
  );
}

/**
 * A step of the draft, its text and its times as the core wrote them, or that it has none: the
 * mark before a text the reading proposed, and what was read under it with the appliance of the
 * venue the reading named. An appliance the venue does not have is marked, and its name opens the
 * menu that links it.
 */
export function DraftStepLine({
  step,
  appliances,
  onChange,
  onApplianceCreated,
}: {
  readonly step: KeptStep;
  readonly appliances: readonly ShownAppliance[];
  readonly onChange: (step: KeptStep) => void;
  readonly onApplianceCreated: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const { read } = step;
  const isUnknown = namesAnUnknownAppliance(read);
  const times = [
    ...timesOf(t, step),
    read.appliance === null || isUnknown
      ? null
      : t("recipes.steps.appliance", {
          name: read.appliance.name,
          time: read.appliance.timeShown,
        }),
  ].filter((time) => time !== null);
  const label: ReactNode =
    read.textReadShown === null ? (
      read.text
    ) : (
      <>
        <InterpretedMark /> {read.text}
      </>
    );
  const value =
    times.length > 0
      ? times.join(t("recipes.photo.draft.timesSeparator"))
      : isUnknown
        ? undefined
        : t("recipes.photo.draft.noTime");
  return (
    <Line
      label={label}
      {...(read.readShown === null ? {} : { detail: read.readShown })}
      {...(value === undefined ? {} : { value })}
    >
      {isUnknown ? (
        <UnknownAppliance
          step={step}
          appliances={appliances}
          onChange={onChange}
          onCreated={onApplianceCreated}
        />
      ) : null}
    </Line>
  );
}

/** Whether a draft names an appliance the venue does not have, which the screen explains. */
export function namesAnyUnknownAppliance(steps: readonly KeptStep[]): boolean {
  return steps.some((step) => namesAnUnknownAppliance(step.read));
}
