import {
  Button,
  ButtonType,
  ButtonVariant,
  EllipsisIcon,
  Field,
  Menu,
  MenuItemTone,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
} from "@comptoir/ui";
import { type ReactElement, type SubmitEvent, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useLocation } from "react-router";
import type { DeletionToUndo, ShownForecastCharges } from "../api/bindings.ts";
import { answerOrError } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import "../creation/creation.css";
import { useIsDrawn, usePendingRemovals } from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { refusedOn, useChargeWrite } from "./charge-writes.ts";

/** The refusals of a deletion that say it was deleted already. */
const GONE: readonly string[] = [
  "unknown_charge",
  "unknown_staff_member",
  "unknown_investment",
  "unknown_financing",
  "unknown_scenario",
];

/** The entries of the menu "…" of a charge or a person. */
const Action = { Rename: "rename", Delete: "delete" } as const;

/** What a charge or a person is, as its menu writes and deletes it; an investment, a loan or an aid as well, `Left` what is left of them. */
export type Named<Written, Left = ShownForecastCharges> = {
  readonly id: string;
  readonly name: string;
  /** Their description, for a person; `undefined` for a charge, which has none. */
  readonly description?: string | null;
  /** Sends the name and the description typed. */
  readonly rename: (name: string, description: string | null) => Promise<Written>;
  /** Deletes at once, answering what is left. */
  readonly remove: () => Promise<Left>;
  /** What brings it back from the change journal. */
  readonly undo: DeletionToUndo;
  /** What the banner says once it is deleted: `Charge supprimée : Assurances.` */
  readonly deletedSaid: string;
};

/**
 * The form of "Renommer", mounted as the sheet opens, its fields holding the name and the
 * description of now: sent once as typed, the sheet closes on the core's answer; a refusal is
 * said on its field.
 */
function RenameForm<Written, Left>({
  named,
  onRenamed,
  onCancel,
}: {
  readonly named: Named<Written, Left>;
  readonly onRenamed: (written: Written) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [name, setName] = useState(named.name);
  const [description, setDescription] = useState(named.description ?? "");
  const { isSending, refusal, write } = useChargeWrite(onRenamed);

  function submit(event: SubmitEvent<HTMLFormElement>): void {
    event.preventDefault();
    void write(() => named.rename(name, description.trim() === "" ? null : description));
  }

  return (
    <form noValidate onSubmit={submit}>
      <SheetPart>
        <Field
          label={t("forecast.charges.menu.name")}
          value={name}
          maxLength={LONGEST_NAME}
          onValueChange={setName}
          required
          {...(refusal === undefined || refusal.field === "description"
            ? {}
            : { error: refusal.said })}
        />
        {named.description === undefined ? null : (
          <Field
            label={t("forecast.charges.menu.description")}
            value={description}
            maxLength={LONGEST_NAME}
            onValueChange={setDescription}
            {...refusedOn(refusal, "description")}
          />
        )}
      </SheetPart>
      <SheetActions>
        <Button onClick={onCancel}>{t("forecast.sales.creation.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("forecast.sales.menu.renaming") : undefined}
        >
          {t("forecast.sales.menu.save")}
        </Button>
      </SheetActions>
    </form>
  );
}

/**
 * The menu "…" of a charge or a person in its inspector, as a sale's (G-27.11-2): "Renommer" opens
 * the sheet of its name, and of a person's description; "Supprimer" deletes at once, one deletion
 * at a time, behind the banner whose "Annuler" brings it back from the change journal, Charges
 * reading its charges again (G-27.22-1).
 */
export function ChargeMenu<Written, Left = ShownForecastCharges>({
  named,
  onRenamed,
  onDeleted,
  onSaid,
}: {
  readonly named: Named<Written, Left>;
  readonly onRenamed: (written: Written) => void;
  /** It is deleted, what is left as the core answered it; `undefined` when it was gone already. */
  readonly onDeleted: (left: Left | undefined) => void;
  /** Says why a deletion did not go through, or nothing when one is asked again. */
  readonly onSaid: (said: string | undefined) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const { removeLater } = usePendingRemovals();
  const isDrawn = useIsDrawn();
  const trigger = useRef<HTMLElement>(null);
  const [isRenaming, setIsRenaming] = useState(false);
  const underWay = useRef(false);
  const answered = useRef({ onDeleted, onSaid });
  useEffect(() => {
    answered.current = { onDeleted, onSaid };
  });

  async function remove(): Promise<void> {
    if (underWay.current) {
      return;
    }
    underWay.current = true;
    const removed = named;
    answered.current.onSaid(undefined);
    const deleted = await sent(() => answerOrError(removed.remove()));
    underWay.current = false;
    if (!isDrawn.current) {
      return;
    }
    if ("data" in deleted) {
      removeLater({
        id: removed.id,
        message: removed.deletedSaid,
        page: pathname,
        // The deletion was written as the menu sent it: the banner has nothing more to send.
        send: () => Promise.resolve(undefined),
        // Charges reads its charges again once it is back (`useReadAfterARemoval`).
        undo: () => undoneOrSaid(t, removed.undo),
      });
      answered.current.onDeleted(deleted.data);
      return;
    }
    if ("failure" in deleted && GONE.includes(deleted.failure.kind)) {
      answered.current.onDeleted(undefined);
      return;
    }
    const why =
      "isUnreachable" in deleted
        ? t("forecast.charges.refused.unreachable")
        : t("forecast.sales.menu.failed");
    answered.current.onSaid(t("forecast.charges.menu.notDeleted", { name: removed.name, why }));
  }

  return (
    <>
      <Menu
        trigger={{
          label: t("forecast.sales.menu.actions", { name: named.name }),
          icon: EllipsisIcon,
          isLabelHidden: true,
        }}
        triggerRef={trigger}
        items={[
          { value: Action.Rename, label: t("forecast.sales.menu.rename") },
          {
            value: Action.Delete,
            label: t("forecast.sales.menu.delete"),
            tone: MenuItemTone.Danger,
          },
        ]}
        onChoose={(value) => {
          if (value === Action.Rename) {
            setIsRenaming(true);
          } else {
            void remove();
          }
        }}
      />
      <Sheet
        title={t("forecast.sales.menu.renamingTitle", { name: named.name })}
        width={SheetWidth.Confirmation}
        open={isRenaming}
        onOpenChange={setIsRenaming}
        opener={trigger}
      >
        {isRenaming ? (
          <RenameForm
            named={named}
            onRenamed={(written) => {
              setIsRenaming(false);
              onRenamed(written);
            }}
            onCancel={() => setIsRenaming(false)}
          />
        ) : null}
      </Sheet>
    </>
  );
}
