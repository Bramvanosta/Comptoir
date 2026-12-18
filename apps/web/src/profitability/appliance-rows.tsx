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
import { generatePath, useLocation } from "react-router";
import type { ApplianceChange, ApplianceOnItsPage } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { DeletionRefused, type Kept } from "../removal/deletion-refused.tsx";
import { useIsDrawn, usePendingRemovals } from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { Path } from "../routes/paths.ts";
import { useMenuItem } from "../shell/menu-events.tsx";
import { MenuItem } from "../shell/menu-items.ts";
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
const Action = { Edit: "edit", Delete: "delete" } as const;

/** The dialogs ⌘⌫ leaves alone: a sheet or a popover open over the appliances. */
const DIALOG = '[role="dialog"], [role="alertdialog"]';

/** The fields of a form, each its element, for the focus. */
function useFieldRefs() {
  const name = useRef<HTMLElement>(null);
  const power = useRef<HTMLElement>(null);
  const utilisation = useRef<HTMLElement>(null);
  return { name, power, utilisation } as const;
}

/**
 * An appliance in its row (`Appareils`): its badge, its name and the recipes that use it, then its
 * power in a pill, the bar and the figure of its utilisation, and "…", whose "Modifier
 * l'appareil…" turns the row into its form and "Supprimer l'appareil…" (⌘⌫) deletes it
 * (`Appareil-menu-supprimer`, CPT-16.22). Every figure and sentence is the core's.
 */
function ApplianceRow({
  shown,
  onEdit,
  onDelete,
  menuRef,
}: {
  readonly shown: ApplianceOnItsPage;
  readonly onEdit: () => void;
  readonly onDelete: () => void;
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
        items={[
          { value: Action.Edit, label: t("profitability.appliances.edit") },
          {
            value: Action.Delete,
            label: t("profitability.appliances.delete"),
            shortcut: "⌘⌫",
            isSeparated: true,
          },
        ]}
        onChoose={(value) => (value === Action.Delete ? onDelete() : onEdit())}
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
 *
 * "Supprimer l'appareil…" asks the core to delete it, one deletion at a time (CPT-16.22). Deleted,
 * it is written at once and leaves the list behind its banner, whose "Annuler" brings it back from
 * the change journal, the focus on its "…" again; meanwhile the focus goes to the "…" of the row
 * after it, or before it. Refused because steps use it, the sheet names their recipes as the core
 * does, each a link to its page, nothing written, and the focus goes back to its "…".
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
  const { pathname } = useLocation();
  const { isHidden, removeLater } = usePendingRemovals();
  const isDrawn = useIsDrawn();
  const [editing, setEditing] = useState<string | undefined>(undefined);
  const menus = useRef(new Map<string, HTMLElement>());
  const focusNext = useRef<string | undefined>(undefined);
  // The appliance whose "…" or menu has the focus, which ⌘⌫ deletes.
  const [focusedOn, setFocusedOn] = useState<string | undefined>(undefined);
  // The deletion under way: another asked meanwhile, by the menu or ⌘⌫, is not sent.
  const underWay = useRef(false);
  const [kept, setKept] = useState<Kept | undefined>(undefined);
  const [refusedName, setRefusedName] = useState("");
  // What is said of a deletion that did not go through, on the appliances it was said with: the
  // screen read again after another write takes it away.
  const [failure, setFailure] = useState<
    { readonly said: string; readonly with: readonly ApplianceOnItsPage[] } | undefined
  >(undefined);
  const said = failure?.with === appliances ? failure.said : undefined;
  // The "…" of the appliance a sheet of a refusal was asked from, which takes the focus back.
  const opener = useRef<HTMLElement | null>(null);
  const shown = appliances.filter(({ appliance }) => !isHidden(appliance.id));

  // The appliance whose "…" has the focus, or whose menu opened from it has it.
  useEffect(() => {
    const onFocus = ({ target }: FocusEvent): void => {
      const isOn = (trigger: HTMLElement): boolean => {
        const menu = trigger.getAttribute("aria-controls");
        return (
          trigger === target ||
          (menu !== null &&
            target instanceof Node &&
            document.getElementById(menu)?.contains(target) === true)
        );
      };
      setFocusedOn([...menus.current].find(([, trigger]) => isOn(trigger))?.[0]);
    };
    // The focus gone to nothing, a press beside every control: no appliance has it.
    const onBlur = ({ relatedTarget }: FocusEvent): void => {
      if (relatedTarget === null) {
        setFocusedOn(undefined);
      }
    };
    document.addEventListener("focusin", onFocus);
    document.addEventListener("focusout", onBlur);
    return () => {
      document.removeEventListener("focusin", onFocus);
      document.removeEventListener("focusout", onBlur);
    };
  }, []);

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

  /** The appliance after this one in the list, or before it when it is the last. */
  function besideOf(id: string): string | undefined {
    const at = shown.findIndex(({ appliance }) => appliance.id === id);
    return (shown[at + 1] ?? shown[at - 1])?.appliance.id;
  }

  async function remove({ appliance }: ApplianceOnItsPage): Promise<void> {
    if (underWay.current) {
      return;
    }
    underWay.current = true;
    setFailure(undefined);
    const deleted = await sent(() => answerOrError(desktopApi.deleteAppliance(appliance.id)));
    underWay.current = false;
    if (!isDrawn.current) {
      return;
    }
    if ("data" in deleted) {
      focusNext.current = besideOf(appliance.id);
      removeLater({
        id: appliance.id,
        message: t("profitability.appliances.deleted", { name: appliance.name }),
        page: pathname,
        // The deletion was written as the menu sent it: the banner has nothing more to send.
        send: () => Promise.resolve(undefined),
        undo: () => undoneOrSaid(t, { kind: "appliance", id: appliance.id }),
        focusWhenBack: () => menus.current.get(appliance.id)?.focus(),
      });
      return;
    }
    if ("failure" in deleted && deleted.failure.kind === "unknown_appliance") {
      focusNext.current = besideOf(appliance.id);
      onChanged();
      return;
    }
    if ("failure" in deleted && deleted.failure.kind === "appliance_in_use") {
      const { said: why, recipes } = deleted.failure.data;
      opener.current = menus.current.get(appliance.id) ?? null;
      setRefusedName(appliance.name);
      setKept({
        said: why,
        by: recipes.map(({ id, name }) => ({
          key: id,
          name,
          path: generatePath(Path.Recipe, { id }),
        })),
      });
      return;
    }
    const why =
      "isUnreachable" in deleted
        ? t("profitability.appliances.unreachable")
        : t("profitability.appliances.changeFailed");
    setFailure({
      said: t("profitability.appliances.notDeleted", { name: appliance.name, why }),
      with: appliances,
    });
  }

  // "Supprimer" (⌘⌫) in the menu Édition does what the entry of the menu of the appliance whose
  // "…" has the focus does, but while a sheet or a popover is open.
  const focusedAppliance = shown.find(({ appliance }) => appliance.id === focusedOn);
  useMenuItem(
    MenuItem.Delete,
    focusedAppliance === undefined || kept !== undefined
      ? undefined
      : () => {
          if (document.querySelector(DIALOG) === null) {
            void remove(focusedAppliance);
          }
        },
  );

  return (
    <>
      <List label={t("profitability.appliances.title")}>
        {shown.map((row) =>
          editing === row.appliance.id ? (
            <ApplianceEditing
              key={row.appliance.id}
              shown={row}
              onDone={() => {
                close(row.appliance.id);
                onChanged();
              }}
              onCancel={() => close(row.appliance.id)}
            />
          ) : (
            <ApplianceRow
              key={row.appliance.id}
              shown={row}
              onEdit={() => setEditing(row.appliance.id)}
              onDelete={() => void remove(row)}
              menuRef={(trigger) => {
                if (trigger === null) {
                  menus.current.delete(row.appliance.id);
                } else {
                  menus.current.set(row.appliance.id, trigger);
                }
              }}
            />
          ),
        )}
        <ApplianceCreation focusAsked={focusAsked} nameGiven={nameGiven} onCreated={onChanged} />
      </List>
      <FormRefusal refusal={said} />
      <DeletionRefused
        title={t("profitability.appliances.cannotBeDeleted", { name: refusedName })}
        kept={kept}
        opener={opener}
        onClose={() => setKept(undefined)}
      />
    </>
  );
}
