import type { TFunction } from "i18next";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";

/**
 * What an undo is, which says how its refusal begins: an undo, the undo of an undo, or the undo of
 * an invoice recorded from its banner on Articles (CPT-29.8), or of a change of the unit of an
 * article from its banner (CPT-6).
 */
export const UndoSaid = {
  NotUndone: "activity.change.notUndone",
  NotRestored: "activity.change.notRestored",
  RecordingNotUndone: "purchasing.recorded.notUndone",
  DoseNotUndone: "purchasing.article.dose.notUndone",
} as const;
export type UndoSaid = (typeof UndoSaid)[keyof typeof UndoSaid];

/** What became of an undo of a write: the write of the undo, or what is said of its refusal. */
export type UndoOfAWrite = { readonly write: string } | { readonly said: string };

/**
 * Asks the core to undo a write of the journal (`undo_write`), as `undoneOrSaid` asks it of a
 * deletion: the write of its undo, which the journal names and whose own undo brings the write
 * back, or, refused, the sentence of the core after what was not done.
 */
export async function undoneWriteOrSaid(
  t: TFunction,
  write: string,
  refused: UndoSaid,
): Promise<UndoOfAWrite> {
  const undone = await sent(() => answerOrError(desktopApi.undoWrite(write)));
  if ("data" in undone) {
    return { write: undone.data.write };
  }
  const why =
    "isUnreachable" in undone
      ? t("removal.unreachable")
      : undone.failure.kind === "write_not_undone"
        ? undone.failure.data.said
        : t("removal.failed");
  return { said: t(refused, { why }) };
}
