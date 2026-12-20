import { CheckIcon } from "@comptoir/ui";
import { useTranslation } from "react-i18next";
import { matchPath } from "react-router";
import type { ShownInvoiceRecording } from "../api/bindings.ts";
import { UndoSaid, undoneWriteOrSaid } from "../activity/undo-write.ts";
import { BannerKeys, usePendingRemovals } from "../removal/pending-removal.tsx";
import { DATA_CHANGED_EVENT } from "../data/data-changed.ts";
import { Path } from "../routes/paths.ts";

/** Whether the path is Articles, with an article selected or none. */
export function isArticles(path: string): boolean {
  return path === Path.Purchasing || matchPath(Path.Article, path) !== null;
}

/**
 * Shows the banner of an invoice just recorded on Articles, which the page opened names (CPT-29.8,
 * `M5-prix-enregistres`): the check, the core's sentence and "Annuler" with ⌘Z, which undoes the
 * recording through `undo_write`, the invoice back to review. The recording is written already:
 * the banner sends nothing. It goes as a banner of the removals does, Articles keeping it whichever
 * article is selected; an undo refused is said under it in the core's words, and an undo done reads
 * again what the screen shows of the database.
 */
export function useRecordingBanner(): (recording: ShownInvoiceRecording, page: string) => void {
  const { t } = useTranslation();
  const { removeLater } = usePendingRemovals();
  return (recording, page) =>
    removeLater({
      id: recording.write,
      message: recording.said,
      page,
      isOnItsPage: isArticles,
      icon: CheckIcon,
      keys: BannerKeys.Undo,
      send: () => Promise.resolve(undefined),
      undo: async () => {
        const undone = await undoneWriteOrSaid(t, recording.write, UndoSaid.RecordingNotUndone);
        if ("said" in undone) {
          return undone.said;
        }
        // What the inspector shows is read again at once, without waiting for the core to tell
        // the window its database changed.
        window.dispatchEvent(new Event(DATA_CHANGED_EVENT));
        return undefined;
      },
    });
}
