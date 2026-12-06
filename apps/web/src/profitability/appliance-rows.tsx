import {
  BadgeColour,
  BadgeSize,
  Button,
  ButtonType,
  ButtonVariant,
  EllipsisIcon,
  FlameIcon,
  List,
  ListFormRow,
  ListRow,
  MarginBar,
  MarginBarTone,
  Menu,
  Rate,
} from "@comptoir/ui";
import { type ReactElement, type SubmitEvent, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ApplianceChange, ApplianceOnItsPage } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { ApplianceFields, FormRefusal, type TypedAppliance } from "./appliance-form.tsx";
import {
  APPLIANCE_FIELDS,
  type ApplianceField,
  applianceRefusalOf,
  firstRefused,
  type Refusal,
  useWrite,
} from "./appliance-writes.ts";

/** The badge of every appliance: an appliance has no icon of its own; the flame of a step's. */
const APPLIANCE_BADGE = {
  colour: BadgeColour.Signal,
  icon: FlameIcon,
  size: BadgeSize.Line,
} as const;

/** What the menu "…" of an appliance holds. */
const Action = { Edit: "edit" } as const;

/** The fields of a form, each its element, for the focus. */
function useFieldRefs() {
  const name = useRef<HTMLElement>(null);
  const power = useRef<HTMLElement>(null);
  const utilisation = useRef<HTMLElement>(null);
  return { name, power, utilisation } as const;
}

/**
 * An appliance in its row (`Appareils`): its badge, its name and the recipes that use it, then its
 * power in a pill, the bar and the figure of its utilisation, and "…", whose "Modifier…" turns the
 * row into its form. Every figure and sentence is the core's.
 */
function ApplianceRow({
  shown,
  onEdit,
  menuRef,
}: {
  readonly shown: ApplianceOnItsPage;
  readonly onEdit: () => void;
  readonly menuRef: (trigger: HTMLElement | null) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { appliance } = shown;
  return (
    <ListRow badge={APPLIANCE_BADGE} title={appliance.name} subtitle={shown.usesShown}>
      <Rate>{appliance.power}</Rate>
      <span className="appliance-bar">
        <MarginBar
          drawn={shown.utilisationDrawn}
          tone={MarginBarTone.Signal}
          label={t("profitability.appliances.utilisationBar", {
            utilisation: appliance.utilisation,
          })}
        />
      </span>
      <span className="appliance-utilisation" aria-hidden="true">
        {appliance.utilisation}
      </span>
      <Menu
        trigger={{
          label: t("profitability.appliances.actions", { name: appliance.name }),
          icon: EllipsisIcon,
          isLabelHidden: true,
          variant: ButtonVariant.Plain,
        }}
        triggerRef={menuRef}
        items={[{ value: Action.Edit, label: t("profitability.appliances.edit") }]}
        onChoose={onEdit}
      />
    </ListRow>
  );
}

/**
 * An appliance changed in its row: its name, its power and its utilisation as the core writes
 * them, "Annuler" and "Enregistrer". Only what was changed is sent: the name by its renaming, then
 * the power and the utilisation together; a refusal is said on its field, which takes the focus,
 * and the form stays.
 */
function ApplianceEditing({
  shown,
  onDone,
  onCancel,
}: {
  readonly shown: ApplianceOnItsPage;
  readonly onDone: () => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const { appliance } = shown;
  const given: TypedAppliance = {
    name: appliance.name,
    power: appliance.power,
    utilisation: appliance.utilisation,
  };
  const [typed, setTyped] = useState(given);
  const [refusal, setRefusal] = useState<Refusal<ApplianceField>>({});
  const { isSending, send } = useWrite();
  const refs = useFieldRefs();

  useEffect(() => {
    refs.name.current?.focus();
  }, [refs.name]);

  async function save(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const change: ApplianceChange = {
      ...(typed.power === given.power ? {} : { power: typed.power }),
      ...(typed.utilisation === given.utilisation ? {} : { utilisation: typed.utilisation }),
    };
    const writes = [
      ...(typed.name === given.name
        ? []
        : [() => desktopApi.renameAppliance(appliance.id, { name: typed.name })]),
      ...(Object.keys(change).length === 0
        ? []
        : [() => desktopApi.changeAppliance(appliance.id, change)]),
    ];
    const done = await send(...writes);
    if (done === undefined) {
      return;
    }
    if ("data" in done) {
      onDone();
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
    <ListFormRow>
      <form
        className="appliance-form"
        noValidate
        onSubmit={save}
        aria-label={t("profitability.appliances.editing", { name: appliance.name })}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            event.stopPropagation();
            onCancel();
          }
        }}
      >
        <ApplianceFields
          typed={typed}
          onTyped={setTyped}
          refusal={refusal}
          refs={refs}
          nameLabel={t("profitability.appliances.name")}
          actions={
            <>
              <Button onClick={onCancel}>{t("profitability.appliances.cancel")}</Button>
              <Button
                type={ButtonType.Submit}
                variant={ButtonVariant.Primary}
                busy={isSending ? t("profitability.appliances.saving") : undefined}
              >
                {t("profitability.appliances.save")}
              </Button>
            </>
          }
        />
        <FormRefusal refusal={refusal.form} />
      </form>
    </ListFormRow>
  );
}

/** A name given to the form of a new appliance, each time anew: "Créer cet appareil". */
export type NameGiven = { readonly name: string; readonly times: number };

/**
 * "Nouvel appareil", the last row of the list (`Appareils`): the name, the power and the
 * utilisation, 100 % until another is typed, and "Ajouter". Sent as typed; a refusal is said on
 * its field, which takes the focus; once created, the fields are emptied and the screen read again.
 * "Nouvel appareil" of the toolbar gives the focus to the name, "Créer cet appareil" fills it and
 * gives the focus to the power.
 */
function ApplianceCreation({
  focusAsked,
  nameGiven,
  onCreated,
}: {
  readonly focusAsked: number;
  readonly nameGiven: NameGiven;
  readonly onCreated: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const empty: TypedAppliance = {
    name: "",
    power: "",
    utilisation: t("profitability.appliances.utilisationGiven"),
  };
  const [typed, setTyped] = useState(empty);
  const [refusal, setRefusal] = useState<Refusal<ApplianceField>>({});
  const { isSending, send } = useWrite();
  const refs = useFieldRefs();
  const form = useRef<HTMLFormElement>(null);

  // biome-ignore lint/correctness/useExhaustiveDependencies: each ask of the toolbar focuses again.
  useEffect(() => {
    if (focusAsked > 0) {
      form.current?.scrollIntoView({ block: "nearest" });
      refs.name.current?.focus({ preventScroll: true });
    }
  }, [focusAsked]);

  // biome-ignore lint/correctness/useExhaustiveDependencies: each name given fills the form again.
  useEffect(() => {
    if (nameGiven.times > 0) {
      setTyped((before) => ({ ...before, name: nameGiven.name }));
      setRefusal({});
      form.current?.scrollIntoView({ block: "nearest" });
      refs.power.current?.focus({ preventScroll: true });
    }
  }, [nameGiven]);

  async function create(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const done = await send(() => desktopApi.createAppliance(typed));
    if (done === undefined) {
      return;
    }
    if ("data" in done) {
      setTyped(empty);
      setRefusal({});
      onCreated();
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
    <ListFormRow>
      <form
        ref={form}
        className="appliance-form"
        noValidate
        onSubmit={create}
        aria-label={t("profitability.appliances.newAppliance")}
      >
        <ApplianceFields
          typed={typed}
          onTyped={setTyped}
          refusal={refusal}
          refs={refs}
          nameLabel={t("profitability.appliances.newAppliance")}
          actions={
            <Button
              type={ButtonType.Submit}
              variant={ButtonVariant.Primary}
              busy={isSending ? t("profitability.appliances.adding") : undefined}
            >
              {t("profitability.appliances.add")}
            </Button>
          }
        />
        <FormRefusal refusal={refusal.form} />
      </form>
    </ListFormRow>
  );
}

/**
 * The appliances of the venue in their list (`Appareils`), each in its row or changed in its form,
 * then the form of a new one. A write done reads the screen again (`onChanged`); the focus goes
 * back to the "…" of the row once its form closes.
 */
export function ApplianceRows({
  appliances,
  focusAsked,
  nameGiven,
  onChanged,
}: {
  readonly appliances: readonly ApplianceOnItsPage[];
  readonly focusAsked: number;
  readonly nameGiven: NameGiven;
  readonly onChanged: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [editing, setEditing] = useState<string | undefined>(undefined);
  const menus = useRef(new Map<string, HTMLElement>());
  const focusNext = useRef<string | undefined>(undefined);

  useEffect(() => {
    const next = focusNext.current;
    if (next !== undefined) {
      focusNext.current = undefined;
      menus.current.get(next)?.focus();
    }
  });

  function close(id: string): void {
    focusNext.current = id;
    setEditing(undefined);
  }

  return (
    <List label={t("profitability.appliances.title")}>
      {appliances.map((shown) =>
        editing === shown.appliance.id ? (
          <ApplianceEditing
            key={shown.appliance.id}
            shown={shown}
            onDone={() => {
              close(shown.appliance.id);
              onChanged();
            }}
            onCancel={() => close(shown.appliance.id)}
          />
        ) : (
          <ApplianceRow
            key={shown.appliance.id}
            shown={shown}
            onEdit={() => setEditing(shown.appliance.id)}
            menuRef={(trigger) => {
              if (trigger === null) {
                menus.current.delete(shown.appliance.id);
              } else {
                menus.current.set(shown.appliance.id, trigger);
              }
            }}
          />
        ),
      )}
      <ApplianceCreation focusAsked={focusAsked} nameGiven={nameGiven} onCreated={onChanged} />
    </List>
  );
}
