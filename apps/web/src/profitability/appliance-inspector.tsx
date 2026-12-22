import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonSize,
  ButtonType,
  ButtonVariant,
  Callout,
  CalloutTone,
  Field,
  FieldGrid,
  FieldGridColumns,
  FieldType,
  FlameIcon,
  type Icon,
  iconOfKey,
  Line,
  Lines,
  Trash2Icon,
} from "@comptoir/ui";
import {
  type ReactElement,
  type ReactNode,
  type SubmitEvent,
  useEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type { ApplianceChange, ApplianceOnItsPage, ShownAppliance } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { IconPicker } from "../recipes/icon-picker.tsx";
import { LONGEST_NAME } from "../typed-lengths.ts";
import {
  APPLIANCE_FIELDS,
  type ApplianceField,
  applianceRefusalOf,
  firstRefused,
  type Refusal,
  useWrite,
} from "./appliance-writes.ts";
import { showAndFocus } from "./fixed-charge-writes.ts";
import { InspectorSection } from "./venue-inspector-parts.tsx";

/** The badge of an appliance: the hue of the energy, and its icon, the flame when it has none. */
export function badgeOfAppliance(icon: string): {
  readonly colour: BadgeColour;
  readonly icon: Icon;
} {
  return { colour: BadgeColour.Signal, icon: iconOfKey(icon, FlameIcon) };
}

/** The refusal of a form as a whole, under its fields, said at once. */
export function ApplianceRefusal({
  refusal,
}: {
  readonly refusal: string | undefined;
}): ReactElement | null {
  return refusal === undefined ? null : (
    <p className="appliance-refusal" role="alert">
      {refusal}
    </p>
  );
}

/** Prune A's `InspectorHeader` of an appliance: its badge, its name and what is said under it. */
function ApplianceHeader({
  badge,
  title,
  subtitle,
}: {
  readonly badge: ReactNode;
  readonly title: string;
  readonly subtitle?: string;
}): ReactElement {
  return (
    <header className="venue-inspector-head">
      {badge}
      <div className="venue-inspector-names">
        <h2 className="venue-inspector-title">{title}</h2>
        {subtitle === undefined ? null : <p className="venue-inspector-subtitle">{subtitle}</p>}
      </div>
    </header>
  );
}

/**
 * The badge of the icon of the appliance, which opens the grid of the catalogue to choose another,
 * written by the core; a refusal is said in the grid.
 */
function ApplianceIcon({
  appliance,
  onChanged,
}: {
  readonly appliance: ShownAppliance;
  readonly onChanged: () => void;
}): ReactElement {
  const { t } = useTranslation();

  async function choose(icon: string): Promise<string | undefined> {
    const changed = await sent(() =>
      answerOrError(desktopApi.changeAppliance(appliance.id, { icon })),
    );
    if ("data" in changed) {
      onChanged();
      return undefined;
    }
    return "isUnreachable" in changed
      ? t("profitability.appliances.unreachable")
      : t("profitability.appliances.changeFailed");
  }

  return (
    <IconPicker
      icon={appliance.icon}
      name={appliance.name}
      badge={badgeOfAppliance(appliance.icon)}
      size={BadgeSize.Large}
      title={t("icons.ofTheAppliance")}
      onChoose={choose}
    />
  );
}

/**
 * A field of the appliance selected, sent as typed once it is left or Return is pressed, when it
 * differs from what the core holds; the core's answer read again. A value the core refuses is said
 * on the field, which keeps what was typed.
 */
function SavedOnBlur({
  field,
  held,
  write,
  onChanged,
  label,
  hint,
  isFigure = false,
}: {
  readonly field: ApplianceField;
  /** What the core holds, as the field shows it. */
  readonly held: string;
  readonly write: (typed: string) => Promise<unknown>;
  readonly onChanged: () => void;
  readonly label: string;
  readonly hint?: string;
  readonly isFigure?: boolean;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState(held);
  const [error, setError] = useState<string | undefined>(undefined);
  const { send } = useWrite();

  // What the core answered replaces what was typed, once it holds another value.
  useEffect(() => {
    setTyped(held);
    setError(undefined);
  }, [held]);

  async function save(): Promise<void> {
    if (typed === held) {
      setError(undefined);
      return;
    }
    const done = await send(() => write(typed));
    if (done === undefined) {
      return;
    }
    if ("data" in done) {
      setError(undefined);
      onChanged();
      return;
    }
    const refused = applianceRefusalOf(t, done);
    setError(refused[field] ?? refused.form);
  }

  return (
    <form
      noValidate
      onSubmit={(event: SubmitEvent<HTMLFormElement>) => {
        event.preventDefault();
        void save();
      }}
    >
      <Field
        label={label}
        value={typed}
        onValueChange={setTyped}
        onBlur={() => void save()}
        {...(isFigure ? { type: FieldType.Decimal, isFigure: true } : { maxLength: LONGEST_NAME })}
        {...(hint === undefined ? {} : { hint })}
        {...(error === undefined ? {} : { error })}
      />
    </form>
  );
}

/**
 * The appliance selected in the inspector of Appareils (`Appareils-table`): its head, whose badge
 * opens the grid of the catalogue; its name, its power and its utilisation, each saved once left;
 * what an hour of it draws and costs; the recipes that use it, each with the time of its steps on
 * it and their energy per batch; and "Supprimer l'appareil". Every figure and sentence is the
 * core's.
 */
export function ApplianceInspector({
  shown,
  onChanged,
  onDelete,
}: {
  readonly shown: ApplianceOnItsPage;
  readonly onChanged: () => void;
  readonly onDelete: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const { appliance } = shown;
  const change = (given: ApplianceChange) => desktopApi.changeAppliance(appliance.id, given);
  return (
    <div className="venue-inspector">
      <ApplianceHeader
        badge={<ApplianceIcon appliance={appliance} onChanged={onChanged} />}
        title={appliance.name}
        subtitle={shown.said}
      />
      <InspectorSection title={t("profitability.appliances.theAppliance")}>
        <SavedOnBlur
          field="name"
          held={appliance.name}
          write={(name) => desktopApi.renameAppliance(appliance.id, { name })}
          onChanged={onChanged}
          label={t("profitability.appliances.name")}
        />
        <FieldGrid columns={FieldGridColumns.Two}>
          <SavedOnBlur
            field="power"
            held={appliance.power}
            write={(power) => change({ power })}
            onChanged={onChanged}
            label={t("profitability.appliances.power")}
            isFigure
          />
          <SavedOnBlur
            field="utilisation"
            held={appliance.utilisation}
            write={(utilisation) => change({ utilisation })}
            onChanged={onChanged}
            label={t("profitability.appliances.utilisation")}
            hint={t("profitability.appliances.utilisationHint")}
            isFigure
          />
        </FieldGrid>
        <Callout tone={CalloutTone.Info} isCompact>
          <p>{shown.hourSaid}</p>
        </Callout>
      </InspectorSection>
      {shown.usesMeta === null ? null : (
        <InspectorSection title={t("profitability.appliances.servesIn")} meta={shown.usesMeta}>
          <Lines>
            {shown.uses.map((used) => (
              <Line key={used.recipeId} label={used.name} value={used.said} />
            ))}
          </Lines>
        </InspectorSection>
      )}
      <div className="venue-inspector-section">
        <div>
          <Button size={ButtonSize.Small} onClick={onDelete}>
            <Trash2Icon aria-hidden />
            {t("profitability.appliances.delete")}
          </Button>
        </div>
      </div>
    </div>
  );
}

/** The new appliance as typed: its name, its power and its utilisation. */
type ApplianceCreationTyped = {
  readonly name: string;
  readonly power: string;
  readonly utilisation: string;
};

/** A name given to the new appliance, each time anew: "Créer cet appareil". */
export type NameGiven = { readonly name: string; readonly times: number };

/**
 * "Nouvel appareil" in the inspector of Appareils (`Appareils-nouveau`), as a new charge is: the
 * flame until it is added, its name, which takes the focus, its power and its utilisation, 100 %
 * until another is typed; "Annuler" and "Ajouter l'appareil". Sent as typed; a value the core
 * refuses is said on its field, which takes the focus, and the form stays. A name given by "Créer
 * cet appareil" fills the name and gives the focus to the power.
 */
export function ApplianceCreation({
  nameGiven,
  onCreated,
  onCancel,
}: {
  readonly nameGiven: NameGiven;
  readonly onCreated: (appliance: ShownAppliance) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState<ApplianceCreationTyped>({
    name: nameGiven.name,
    power: "",
    utilisation: t("profitability.appliances.utilisationGiven"),
  });
  const [refusal, setRefusal] = useState<Refusal<ApplianceField>>({});
  const { isSending, send } = useWrite();
  const form = useRef<HTMLFormElement>(null);
  const refs = {
    name: useRef<HTMLElement>(null),
    power: useRef<HTMLElement>(null),
    utilisation: useRef<HTMLElement>(null),
  } as const;

  // biome-ignore lint/correctness/useExhaustiveDependencies: each name given fills the form again.
  useEffect(() => {
    if (nameGiven.times > 0) {
      setTyped((before) => ({ ...before, name: nameGiven.name }));
      setRefusal({});
      showAndFocus(form.current, refs.power.current);
    } else {
      showAndFocus(form.current, refs.name.current);
    }
  }, [nameGiven]);

  async function create(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const done = await send(() => desktopApi.createAppliance(typed));
    if (done === undefined) {
      return;
    }
    if ("data" in done) {
      if (done.data !== undefined) {
        onCreated(done.data);
      }
      return;
    }
    const refused = applianceRefusalOf(t, done);
    setRefusal(refused);
    const field = firstRefused(refused, APPLIANCE_FIELDS);
    if (field !== undefined) {
      refs[field].current?.focus();
    }
  }

  return (
    <div className="venue-inspector">
      <ApplianceHeader
        badge={<Badge colour={BadgeColour.Signal} icon={FlameIcon} size={BadgeSize.Large} />}
        title={t("profitability.appliances.newAppliance")}
      />
      <form
        ref={form}
        className="charge-form venue-inspector-section"
        noValidate
        onSubmit={create}
        aria-label={t("profitability.appliances.newAppliance")}
      >
        <Field
          label={t("profitability.appliances.name")}
          value={typed.name}
          maxLength={LONGEST_NAME}
          onValueChange={(name) => setTyped({ ...typed, name })}
          ref={refs.name}
          {...(refusal.name === undefined ? {} : { error: refusal.name })}
        />
        <FieldGrid columns={FieldGridColumns.Two}>
          <Field
            label={t("profitability.appliances.power")}
            placeholder={t("profitability.appliances.powerPlaceholder")}
            type={FieldType.Decimal}
            isFigure
            value={typed.power}
            onValueChange={(power) => setTyped({ ...typed, power })}
            ref={refs.power}
            hint={t("profitability.appliances.powerHint")}
            {...(refusal.power === undefined ? {} : { error: refusal.power })}
          />
          <Field
            label={t("profitability.appliances.utilisation")}
            type={FieldType.Decimal}
            isFigure
            value={typed.utilisation}
            onValueChange={(utilisation) => setTyped({ ...typed, utilisation })}
            ref={refs.utilisation}
            hint={t("profitability.appliances.utilisationHint")}
            {...(refusal.utilisation === undefined ? {} : { error: refusal.utilisation })}
          />
        </FieldGrid>
        <ApplianceRefusal refusal={refusal.form} />
        <div className="charge-actions">
          <Button size={ButtonSize.Small} onClick={onCancel}>
            {t("profitability.appliances.cancel")}
          </Button>
          <Button
            type={ButtonType.Submit}
            size={ButtonSize.Small}
            variant={ButtonVariant.Primary}
            busy={isSending ? t("profitability.appliances.adding") : undefined}
          >
            {t("profitability.appliances.addTheAppliance")}
          </Button>
        </div>
      </form>
    </div>
  );
}
