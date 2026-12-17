import type { JournalActor, ShownJournalChange } from "../api/bindings.ts";

/** The station of the example, which the application writes on. */
export const THIS_STATION = "01930000-0000-7000-8000-0000000000b1";

/**
 * The person at a station of the example, named as the core writes it: `Ce poste` on the station
 * of the application, `Autre poste` and the end of its identifier on another, given as written.
 */
export const aPersonActor = (station: string, nameShown: string): JournalActor => ({
  kind: "person",
  key: `person:${station}`,
  station,
  nameShown,
});

/**
 * An assistant of the example, on a station, with the name it declared and the name the screen
 * says, the one it declared unless told otherwise (`Claude` for a client of Claude).
 */
export const anAssistantActor = (
  name: string,
  station: string = THIS_STATION,
  nameShown: string = name,
): JournalActor => ({
  kind: "assistant",
  key: `assistant:${station}:${name}`,
  name,
  station,
  nameShown,
});

/** The system of the example, named after what acted. */
export const aSystemActor = (name: string, nameShown = name): JournalActor => ({
  kind: "system",
  key: `system:${name}`,
  name,
  nameShown,
});

/** The names a change's sentence says, as the core writes them: `sans nom` where none is given. */
type NamesShown = ShownJournalChange["namesShown"];

const UNNAMED: NamesShown = {
  name: "sans nom",
  article: "sans nom",
  supplier: "sans nom",
  recipe: "sans nom",
  component: "sans nom",
  charge: "sans nom",
  channel: "sans nom",
  product: "sans nom",
};

/**
 * An example change of the journal, a write of one entry, as `list_changes` answers it to the
 * Activité page, every text as the core writes it: the person at this station of a fictional
 * pastry shop created the article Citron vert, an ingredient dosed in grams, at 17:45. Its write
 * is named by its entry, the first of the write.
 * `aShownChange().by(assistant).at("14:12").saying("recipe", "created", { name: "Financier noisette" }).withDetail("Rendement : 24 financiers.").build()`.
 */
export function aShownChange(): ShownChangeBuilder {
  return new ShownChangeBuilder();
}

class ShownChangeBuilder {
  /** The change without its write, which `build` names by its entry. */
  #change: Omit<ShownJournalChange, "write"> = {
    id: "00000000-0000-4000-8000-00000000c001",
    happenedAt: "2026-12-02T16:45:00.000Z",
    time: "17:45",
    actor: aPersonActor(THIS_STATION, "Ce poste"),
    action: "created",
    said: "article",
    namesShown: { ...UNNAMED, name: "Citron vert", article: "Citron vert" },
    detailShown: "Ingrédient, se dose en grammes.",
    verbShown: null,
    request: null,
    undoes: null,
    undoneBy: null,
  };

  withId(id: string): this {
    this.#change = { ...this.#change, id };
    return this;
  }

  by(actor: JournalActor): this {
    this.#change = { ...this.#change, actor };
    return this;
  }

  /** The time at the station, as the core writes it. */
  at(time: string): this {
    this.#change = { ...this.#change, time };
    return this;
  }

  /** The sentences that say it, its action and the names they say, the others `sans nom`. */
  saying(
    said: ShownJournalChange["said"],
    action: ShownJournalChange["action"],
    names: Partial<NamesShown>,
  ): this {
    this.#change = { ...this.#change, said, action, namesShown: { ...UNNAMED, ...names } };
    return this;
  }

  /** What changed, written whole as the core writes it, `null` when nothing is said. */
  withDetail(detailShown: string | null): this {
    this.#change = { ...this.#change, detailShown };
    return this;
  }

  /** The write this one undoes, when it is an undo. */
  undoing(write: string): this {
    this.#change = { ...this.#change, undoes: write };
    return this;
  }

  build(): ShownJournalChange {
    return { ...this.#change, write: this.#change.id };
  }
}
