import type { TFunction } from "i18next";
import type {
  JournalActor,
  JournalNamesShown,
  JournalSaid,
  ShownJournalChange,
} from "../api/bindings.ts";

// How an entry of the journal is said: the sentence of the catalog the core chooses by the kind of
// its object and its action, with the names the core writes, then the name of its object, which
// the line draws bold. Its actor's name, its detail and its time are the core's, shown as they are.

export type { JournalActor, ShownJournalChange };

/** The name of an actor, as the sentence and "Qui" say it, written by the core: a person's and
 * a system's in French, an assistant's as the screens say it. */
export function saidActor(actor: JournalActor): string {
  return actor.nameShown;
}

/** Which of the names of a change is its object, said last: none for an object of no kind known. */
const OBJECT_OF: Readonly<Record<JournalSaid, keyof JournalNamesShown | undefined>> = {
  article: "name",
  supplier: "name",
  offer: "article",
  variant: "article",
  purchasePrice: "article",
  recipe: "name",
  component: "recipe",
  step: "recipe",
  category: "name",
  venue: "name",
  fixedCharge: "name",
  fixedChargeAmount: "charge",
  targetHourlyRate: "name",
  productionHours: "name",
  appliance: "name",
  kwhPrice: "name",
  channel: "name",
  sale: "channel",
  salePackaging: "channel",
  request: "name",
  invoice: "name",
  forecast: undefined,
  forecastSale: "name",
  forecastCharge: "name",
  forecastStaffMember: "name",
  forecastInvestment: "name",
  forecastFinancing: "name",
  forecastScenario: "name",
  other: undefined,
};

/** What the actor did, after its name and before its object: `a créé l'article`; an undo, by
 * its `undoes`, `a annulé un changement de` its object, whatever its action; a request, by the
 * verb the core writes, `demande de supprimer la recette`, `a refusé de supprimer`. */
export function saidVerb(t: TFunction, change: ShownJournalChange): string {
  if (change.verbShown !== null || change.said === "request") {
    return change.verbShown ?? "";
  }
  if (change.undoes !== null) {
    return t("activity.undid");
  }
  return t(`activity.said.${change.said}.${change.action}`, { ...change.namesShown });
}

/** The name of the object of a change, as the core writes it: `Citron vert`; none for `other`. */
export function saidObject(change: ShownJournalChange): string {
  const name = OBJECT_OF[change.said];
  return name === undefined ? "" : change.namesShown[name];
}
