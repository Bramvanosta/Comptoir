import type { TFunction } from "i18next";
import type { DeletionToUndo } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";

/**
 * Asks the core to bring back what a deletion removed, from the change journal (decisions.md, "A
 * deletion written at once, undone from the journal"): nothing once it is back, or what is said
 * when it could not come back, its reason as the core gives it.
 */
export async function undoneOrSaid(
  t: TFunction,
  deletion: DeletionToUndo,
): Promise<string | undefined> {
  const undone = await sent(() => answerOrError(desktopApi.undoDeletion(deletion)));
  if ("data" in undone) {
    return undefined;
  }
  const why =
    "isUnreachable" in undone
      ? t("removal.unreachable")
      : undone.failure.kind === "deletion_not_undone"
        ? t(`removal.whyNotBack.${undone.failure.data.reason}`)
        : t("removal.failed");
  return t("removal.notBack", { why });
}
