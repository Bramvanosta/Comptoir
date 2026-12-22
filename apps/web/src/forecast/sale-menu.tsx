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
import type {
  ForecastSaleWritten,
  ShownForecastSale,
  ShownForecastSales,
} from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import "../creation/creation.css";
import { useIsDrawn, usePendingRemovals } from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { type SaleRefusal, saleRefusalOf, useSaleWrite } from "./sale-writes.ts";

/** The entries of the menu "…" of a sale. */
const Action = { Rename: "rename", Delete: "delete" } as const;

/**
 * The form of "Renommer", mounted as the sheet opens, its field holding the name of now: sent once
 * as typed, the sheet closes on the core's answer; a refusal is said on the field.
 */
function RenameForm({
  sale,
  onRenamed,
  onCancel,
}: {
  readonly sale: ShownForecastSale;
  readonly onRenamed: (written: ForecastSaleWritten) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [name, setName] = useState(sale.name);
  const [refusal, setRefusal] = useState<SaleRefusal | undefined>(undefined);
  const { isSending, send } = useSaleWrite();

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const renamed = await send(() => desktopApi.changeForecastSale(sale.id, { name }));
    if (renamed === undefined) {
      return;
    }
    if ("data" in renamed) {
      onRenamed(renamed.data);
      return;
    }
    setRefusal(saleRefusalOf(t, renamed));
  }

  return (
    <form noValidate onSubmit={submit}>
      <SheetPart>
        <Field
          label={t("forecast.sales.creation.name")}
          value={name}
          maxLength={LONGEST_NAME}
          onValueChange={setName}
          required
          {...(refusal === undefined ? {} : { error: refusal.said })}
        />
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
 * The menu "…" of the sale in its inspector: "Renommer" opens the sheet of its name; "Supprimer"
 * deletes it at once, one deletion at a time, behind the banner whose "Annuler" brings it back from
 * the change journal, Ventes reading its sales again (decisions.md, "A deletion written at once, undone from the journal"). What
 * the screen does with an answer is what it does when the answer arrives.
 */
export function SaleMenu({
  sale,
  onRenamed,
  onDeleted,
  onSaid,
}: {
  readonly sale: ShownForecastSale;
  readonly onRenamed: (written: ForecastSaleWritten) => void;
  /** The sale is deleted, the sales left as the core answered them. */
  readonly onDeleted: (sales: ShownForecastSales | undefined) => void;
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
    const removed = sale;
    answered.current.onSaid(undefined);
    const deleted = await sent(() => answerOrError(desktopApi.deleteForecastSale(removed.id)));
    underWay.current = false;
    if (!isDrawn.current) {
      return;
    }
    if ("data" in deleted) {
      removeLater({
        id: removed.id,
        message: t("forecast.sales.menu.deleted", { name: removed.name }),
        page: pathname,
        // The deletion was written as the menu sent it: the banner has nothing more to send.
        send: () => Promise.resolve(undefined),
        // Ventes reads its sales again once the sale is back (`useReadAfterARemoval`): the menu
        // of the sale selected since then is another.
        undo: () => undoneOrSaid(t, { kind: "forecast_sale", id: removed.id }),
      });
      answered.current.onDeleted(deleted.data);
      return;
    }
    if ("failure" in deleted && deleted.failure.kind === "unknown_sale") {
      answered.current.onDeleted(undefined);
      return;
    }
    const why =
      "isUnreachable" in deleted
        ? t("forecast.sales.refused.unreachable")
        : t("forecast.sales.menu.failed");
    answered.current.onSaid(t("forecast.sales.menu.notDeleted", { name: removed.name, why }));
  }

  return (
    <>
      <Menu
        trigger={{
          label: t("forecast.sales.menu.actions", { name: sale.name }),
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
        title={t("forecast.sales.menu.renamingTitle", { name: sale.name })}
        width={SheetWidth.Confirmation}
        open={isRenaming}
        onOpenChange={setIsRenaming}
        opener={trigger}
      >
        {isRenaming ? (
          <RenameForm
            sale={sale}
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
