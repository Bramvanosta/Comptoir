import type { TFunction } from "i18next";
import type { JournalActor, ShownJournalChange } from "../api/bindings.ts";

// How an entry of the journal is said: the sentence of the catalog the core chooses by the kind of
// its object and its action, with the names the core writes. Its actor's name, its detail and its
// time are the core's, shown as they are.

export type { JournalActor, ShownJournalChange };

/** The name of an actor, as the sentence and its chip say it, written by the core. */
export function saidActor(actor: JournalActor): string {
  return actor.kind === "person" ? actor.nameShown : actor.name;
}

/** What the actor did, after its name: `a créé l'article Citron vert`. */
export function saidSentence(t: TFunction, change: ShownJournalChange): string {
  return t(`activity.said.${change.said}.${change.action}`, { ...change.namesShown });
}
