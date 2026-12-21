import { CheckIcon } from "@comptoir/ui";
import { useTranslation } from "react-i18next";
import { useLocation } from "react-router";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { DATA_CHANGED_EVENT } from "../data/data-changed.ts";
import { BannerKeys, usePendingRemovals } from "../removal/pending-removal.tsx";
import { useRefusalSaid } from "./invoice-sent-field.tsx";

/**
 * Shows the banner of a line just marked to create its article, after "Créer et relier" (CPT-22 of
 * the acceptance of 0.3.0-rc.2): the check, what the recording will create, and "Annuler" with ⌘Z,
 * which puts the line back to link through `unlink_invoice_line`, its form as it was. The mark is
 * written already and the article is created at the recording only: the banner sends nothing. An
 * undo refused is said under it in the interface's words, and an undo done reads the invoice
 * again.
 */
export function useCreationBanner(): (invoiceId: string, lineId: string, name: string) => void {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const { removeLater } = usePendingRemovals();
  const said = useRefusalSaid();
  return (invoiceId, lineId, name) =>
    removeLater({
      id: `created-${lineId}`,
      message: t("purchasing.invoice.createdAndLinked", { name: name.trim() }),
      page: pathname,
      icon: CheckIcon,
      keys: BannerKeys.Undo,
      send: () => Promise.resolve(undefined),
      undo: async () => {
        const undone = await sent(() =>
          answerOrError(desktopApi.unlinkInvoiceLine(invoiceId, lineId)),
        );
        if (!("data" in undone)) {
          return said(undone);
        }
        window.dispatchEvent(new Event(DATA_CHANGED_EVENT));
        return undefined;
      },
    });
}
