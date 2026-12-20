import { ScaleIcon } from "@comptoir/ui";
import { useTranslation } from "react-i18next";
import { useLocation } from "react-router";
import type { ShownArticleDosed } from "../api/bindings.ts";
import { UndoSaid, undoneWriteOrSaid } from "../activity/undo-write.ts";
import { DATA_CHANGED_EVENT } from "../data/data-changed.ts";
import { BannerKeys, usePendingRemovals } from "../removal/pending-removal.tsx";
import { isArticles } from "./recording-banner.ts";

/**
 * Shows the banner of an article just dosed in another unit (CPT-6, `Dosage-fait`): the scale, the
 * core's sentence (`Œufs exemple se dose en pièces. 2 offres et 3 recettes ajustées.`) and
 * "Annuler" with ⌘Z, which undoes the whole write through `undo_write`. The change is written
 * already: the banner sends nothing. It goes as a banner of the removals does, Articles keeping it
 * whichever article is selected; an undo refused is said under it in the core's words, and an undo
 * done reads again what the screen shows of the database.
 */
export function useDoseBanner(): (dosed: ShownArticleDosed) => void {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const { removeLater } = usePendingRemovals();
  return (dosed) =>
    removeLater({
      id: dosed.write,
      message: dosed.said,
      page: pathname,
      isOnItsPage: isArticles,
      icon: ScaleIcon,
      keys: BannerKeys.Undo,
      send: () => Promise.resolve(undefined),
      undo: async () => {
        const undone = await undoneWriteOrSaid(t, dosed.write, UndoSaid.DoseNotUndone);
        if ("said" in undone) {
          return undone.said;
        }
        window.dispatchEvent(new Event(DATA_CHANGED_EVENT));
        return undefined;
      },
    });
}
