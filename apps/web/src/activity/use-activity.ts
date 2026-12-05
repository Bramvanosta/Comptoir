import { useCallback, useEffect, useRef, useState } from "react";
import type {
  JournalActor,
  JournalQuery,
  ShownJournalDay,
  ShownJournalPage,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";

/** The chip that keeps every actor: no key of an actor is this word, each having a prefix. */
export const EVERY_ACTOR = "all";

/** Where the changes of the chosen chip are. */
export const ChangesStatus = {
  Loading: "loading",
  Listed: "listed",
  Failed: "failed",
} as const;
export type ChangesStatus = (typeof ChangesStatus)[keyof typeof ChangesStatus];

/** The changes read so far for one chip, by their day, as the core groups and writes them. */
export type ReadChanges = {
  readonly days: readonly ShownJournalDay[];
  /** What asks for the next ones, `null` once the last is read. */
  readonly next: string | null;
};

export type Changes =
  | { readonly status: typeof ChangesStatus.Loading }
  | { readonly status: typeof ChangesStatus.Failed }
  | { readonly status: typeof ChangesStatus.Listed; readonly read: ReadChanges };

/** Where the reading of the next changes is: under way, failed, or what it added. */
export type MoreChanges = {
  readonly isLoading: boolean;
  readonly hasFailed: boolean;
  /** How many changes the last reading added, written, and the first of them, which takes the focus. */
  readonly added?: { readonly shown: string; readonly firstId: string };
};

const NO_MORE: MoreChanges = { isLoading: false, hasFailed: false };

/** A page of the changes of the chip, after the mark given; rejects when the core failed. */
function askForPage(chip: string, after?: string): Promise<ShownJournalPage> {
  const query: JournalQuery = {
    ...(chip === EVERY_ACTOR ? {} : { actor: chip }),
    ...(after === undefined ? {} : { after }),
  };
  return desktopApi.listChanges(query);
}

/** The actors of the journal, the latest to act first; rejects when the core failed. */
export async function askForActors(): Promise<readonly JournalActor[]> {
  const { actors } = await desktopApi.listActors();
  return actors.map(({ actor }) => actor);
}

/**
 * The days read, then those of the page that follows: a first day the core marks `continued` goes
 * on from the last day read, its changes after that day's.
 */
function followedBy(
  days: readonly ShownJournalDay[],
  page: readonly ShownJournalDay[],
): readonly ShownJournalDay[] {
  const [first, ...others] = page;
  const last = days[days.length - 1];
  if (first?.continued !== true || last === undefined) {
    return [...days, ...page];
  }
  return [
    ...days.slice(0, -1),
    { ...last, changes: [...last.changes, ...first.changes] },
    ...others,
  ];
}

/**
 * The changes of the chip chosen, the latest first, read fifty at a time from the core, which says
 * what asks for the next ones. A read answered after a later one was asked (another chip chosen
 * meanwhile, or the next changes of an earlier chip) is dropped, so what shows is always the chip
 * chosen.
 */
export function useActivity() {
  // A new object for each chip chosen and each new try, which the reading follows.
  const [asked, setAsked] = useState<{ readonly chip: string }>({ chip: EVERY_ACTOR });
  const { chip } = asked;
  const [changes, setChanges] = useState<Changes>({ status: ChangesStatus.Loading });
  const [more, setMore] = useState<MoreChanges>(NO_MORE);
  // Grows with each reading of a chip: a read answered for an earlier one is not shown.
  const reading = useRef(0);

  useEffect(() => {
    reading.current += 1;
    const current = reading.current;
    setMore(NO_MORE);
    setChanges({ status: ChangesStatus.Loading });
    const settle = (settled: Changes) => {
      if (current === reading.current) {
        setChanges(settled);
      }
    };
    askForPage(asked.chip).then(
      (page) =>
        settle({ status: ChangesStatus.Listed, read: { days: page.days, next: page.next } }),
      () => settle({ status: ChangesStatus.Failed }),
    );
  }, [asked]);

  const readMore = useCallback(async () => {
    if (changes.status !== ChangesStatus.Listed || changes.read.next === null || more.isLoading) {
      return;
    }
    const current = reading.current;
    const { read } = changes;
    setMore({ isLoading: true, hasFailed: false });
    const page = await askForPage(chip, read.next ?? undefined).catch(() => undefined);
    if (current !== reading.current) {
      return;
    }
    if (page === undefined) {
      setMore({ isLoading: false, hasFailed: true });
      return;
    }
    setChanges({
      status: ChangesStatus.Listed,
      read: { days: followedBy(read.days, page.days), next: page.next },
    });
    const first = page.days[0]?.changes[0];
    setMore(
      first === undefined || page.addedShown === null
        ? NO_MORE
        : { ...NO_MORE, added: { shown: page.addedShown, firstId: first.id } },
    );
  }, [changes, chip, more.isLoading]);

  const choose = useCallback((chosen: string) => setAsked({ chip: chosen }), []);
  const tryAgain = useCallback(() => setAsked((last) => ({ ...last })), []);
  return { chip, choose, changes, more, readMore, tryAgain };
}
