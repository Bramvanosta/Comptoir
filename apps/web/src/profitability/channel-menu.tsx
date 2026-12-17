import { EllipsisIcon, Menu } from "@comptoir/ui";
import { type ReactElement, type RefObject, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useLocation } from "react-router";
import type { NamedProduct, ShownChannel } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { DeletionRefused, type Kept } from "../removal/deletion-refused.tsx";
import { useIsDrawn, usePendingRemovals } from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { Path } from "../routes/paths.ts";
import { useMenuItem } from "../shell/menu-events.tsx";
import { MenuItem } from "../shell/menu-items.ts";

/** The entries of the menu of a channel. */
const Action = { Rename: "rename", Delete: "delete" } as const;

/** The dialogs ⌘⌫ leaves alone: a sheet or a popover open over the channel. */
const DIALOG = '[role="dialog"], [role="alertdialog"]';

/** The page of a product a refusal names: its recipe, or its article. */
function pathOf({ kind, id }: NamedProduct): string {
  return generatePath(kind === "recipe" ? Path.Recipe : Path.Article, { id });
}

/**
 * The menu "…" of the channel shown, after "Nouveau canal" (`Canal-menu-supprimer`, CPT-16.22):
 * "Renommer le canal…" gives the focus to the field "Nom" of its settings; "Supprimer le canal…"
 * (⌘⌫) asks the core to delete it, one deletion at a time. Deleted, it is written at once and
 * leaves the segmented control behind its banner, whose "Annuler" brings it back from the change
 * journal and shows it again; refused because it sells, the sheet names its products as the core
 * does, each a link to its page, and nothing is written. The focus stays on the menu "…" after
 * each, and comes back to it with the channel.
 */
export function ChannelMenu({
  channel,
  nameField,
  onDeleted,
  onBack,
  onSaid,
}: {
  readonly channel: ShownChannel;
  /** The field "Nom" of the settings of the channel shown. */
  readonly nameField: RefObject<HTMLElement | null>;
  /** The channel is deleted, or the core no longer has it: the one before it is shown. */
  readonly onDeleted: (channel: ShownChannel) => void;
  /** "Annuler" brought the channel back: it is shown again. */
  readonly onBack: (channel: ShownChannel) => void;
  /** Says why a deletion did not go through, or nothing when one is asked again. */
  readonly onSaid: (said: string | undefined) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const { removeLater } = usePendingRemovals();
  const isDrawn = useIsDrawn();
  const trigger = useRef<HTMLElement>(null);
  const [kept, setKept] = useState<Kept | undefined>(undefined);
  const [refusedName, setRefusedName] = useState("");
  // The deletion under way: another asked meanwhile, by the menu or ⌘⌫, is not sent.
  const underWay = useRef(false);

  async function remove(): Promise<void> {
    if (underWay.current) {
      return;
    }
    underWay.current = true;
    const removed = channel;
    onSaid(undefined);
    const deleted = await sent(() => answerOrError(desktopApi.deleteChannel(removed.id)));
    underWay.current = false;
    if (!isDrawn.current) {
      return;
    }
    if ("data" in deleted) {
      removeLater({
        id: removed.id,
        message: t("profitability.channels.deleted", { name: removed.name }),
        page: pathname,
        // The deletion was written as the menu sent it: the banner has nothing more to send.
        send: () => Promise.resolve(undefined),
        undo: async () => {
          const said = await undoneOrSaid(t, { kind: "channel", id: removed.id });
          if (said === undefined && isDrawn.current) {
            onBack(removed);
          }
          return said;
        },
        focusWhenBack: () => trigger.current?.focus(),
        focusWhenSent: () => trigger.current?.focus(),
      });
      onDeleted(removed);
      trigger.current?.focus();
      return;
    }
    if ("failure" in deleted && deleted.failure.kind === "unknown_channel") {
      onDeleted(removed);
      trigger.current?.focus();
      return;
    }
    if ("failure" in deleted && deleted.failure.kind === "channel_sells") {
      const { said, products } = deleted.failure.data;
      setRefusedName(removed.name);
      setKept({
        said,
        by: products.map((product) => ({
          key: `${product.kind} ${product.id}`,
          name: product.name,
          path: pathOf(product),
        })),
      });
      return;
    }
    const why =
      "isUnreachable" in deleted
        ? t("profitability.channels.unreachable")
        : t("profitability.channels.changeFailed");
    onSaid(t("profitability.channels.notDeleted", { name: removed.name, why }));
  }

  // "Supprimer" (⌘⌫) in the menu Édition does what the entry of this menu does, but while a sheet
  // or a popover is open over the channel.
  useMenuItem(
    MenuItem.Delete,
    kept === undefined
      ? () => {
          if (document.querySelector(DIALOG) === null) {
            void remove();
          }
        }
      : undefined,
  );

  return (
    <>
      <Menu
        trigger={{
          label: t("profitability.channels.actions", { name: channel.name }),
          icon: EllipsisIcon,
          isLabelHidden: true,
        }}
        triggerRef={trigger}
        items={[
          { value: Action.Rename, label: t("profitability.channels.rename") },
          {
            value: Action.Delete,
            label: t("profitability.channels.delete"),
            shortcut: "⌘⌫",
            isSeparated: true,
          },
        ]}
        onChoose={(value) => {
          if (value === Action.Rename) {
            nameField.current?.focus();
          } else {
            void remove();
          }
        }}
      />
      <DeletionRefused
        title={t("profitability.channels.cannotBeDeleted", { name: refusedName })}
        kept={kept}
        opener={trigger}
        onClose={() => setKept(undefined)}
      />
    </>
  );
}
