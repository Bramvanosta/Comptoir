import type { ShownInvoiceRecording } from "../api/bindings.ts";

/** The key of the state of the history that carries an invoice just recorded to Articles. */
const RECORDED = "invoiceRecorded";

/**
 * The state of the history Articles opens with once an invoice is recorded (CPT-29.7): the
 * recording as the core answered it, its write and the sentence of its banner, which Articles
 * shows with "Annuler", and the articles it created, said "nouveau" (CPT-29.8).
 */
export function stateOfARecording(recording: ShownInvoiceRecording): {
  readonly [RECORDED]: ShownInvoiceRecording;
} {
  return { [RECORDED]: recording };
}

/** The invoice just recorded the state of the history carries, if it carries one. */
export function recordingIn(state: unknown): ShownInvoiceRecording | undefined {
  if (typeof state !== "object" || state === null || !(RECORDED in state)) {
    return undefined;
  }
  const recording: unknown = Reflect.get(state, RECORDED);
  if (typeof recording !== "object" || recording === null) {
    return undefined;
  }
  const write: unknown = Reflect.get(recording, "write");
  const said: unknown = Reflect.get(recording, "said");
  const articleId: unknown = Reflect.get(recording, "articleId");
  const created: unknown = Reflect.get(recording, "createdArticleIds");
  const createdArticleIds =
    Array.isArray(created) && created.every((id) => typeof id === "string")
      ? created.filter((id): id is string => typeof id === "string")
      : undefined;
  return typeof write === "string" &&
    typeof said === "string" &&
    (typeof articleId === "string" || articleId === null) &&
    createdArticleIds !== undefined
    ? { write, said, articleId, createdArticleIds }
    : undefined;
}

/**
 * The articles the invoice just recorded created, which Articles says "nouveau" while the state of
 * its history carries the recording (CPT-29.8); none otherwise.
 */
export function createdIn(state: unknown): ReadonlySet<string> {
  return new Set(recordingIn(state)?.createdArticleIds ?? []);
}
