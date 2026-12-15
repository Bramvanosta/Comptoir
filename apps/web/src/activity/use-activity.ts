import { useCallback, useEffect, useRef, useState } from "react";
import type {
  JournalActors,
  JournalQuery,
  ShownJournalDay,
  ShownJournalPage,
  ShownRequests,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useDataChanged } from "../data/data-changed.ts";
import { REST_BEFORE_ASKING } from "../listing/asked-listing.ts";

/** The choice of "Qui" that keeps every actor: no key of an actor is this word, each having a prefix. */
export const EVERY_ACTOR = "all";

/** Where the changes of the actor chosen are. */
export const ChangesStatus = {
  Loading: "loading",
  Listed: "listed",
  Failed: "failed",
} as const;
export type ChangesStatus = (typeof ChangesStatus)[keyof typeof ChangesStatus];

/** The changes read so far for one actor, by their day, as the core groups and writes them. */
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

/** What the changes are read for: the actor chosen in "Qui", and the text searched, trimmed. */
type Asked = { readonly actor: string; readonly search: string };

/**
 * A page of the changes of the actor chosen that name what is searched, after the mark given;
 * rejects when the core failed.
 */
function askForPage({ actor, search }: Asked, after?: string): Promise<ShownJournalPage> {
  const query: JournalQuery = {
    ...(actor === EVERY_ACTOR ? {} : { actor }),
    ...(search === "" ? {} : { search }),
    ...(after === undefined ? {} : { after }),
  };
  return desktopApi.listChanges(query);
}

/** The requests waiting, each as its line says it, and their count; rejects when the core failed. */
export function askForRequests(): Promise<ShownRequests> {
  return desktopApi.listRequests({});
}

/**
 * The actors of the journal, the latest to act first, each with its count and its hue, and every
 * change counted; rejects when the core failed.
 */
export function askForActors(): Promise<JournalActors> {
  return desktopApi.listActors();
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

/** How many changes the days hold. */
function countOf(days: readonly ShownJournalDay[]): number {
  return days.reduce((count, day) => count + day.changes.length, 0);
}

/**
 * The first changes asked, page after page until they hold at least `depth` changes or the last
 * is read: a read again keeps as many changes as were shown. A read whose number is no longer the
 * latest (`reading`) asks for no further page: what it gives is dropped.
 */
async function pagesTo(
  asked: Asked,
  depth: number,
  number: number,
  reading: { readonly current: number },
): Promise<ReadChanges> {
  const first = await askForPage(asked);
  let read: ReadChanges = { days: first.days, next: first.next };
  while (read.next !== null && countOf(read.days) < depth && number === reading.current) {
    const page = await askForPage(asked, read.next);
    read = { days: followedBy(read.days, page.days), next: page.next };
  }
  return read;
}

/**
 * The changes of the actor chosen in "Qui" that name what is searched, the latest first, read
 * fifty at a time from the core, which says what asks for the next ones. What is typed is searched
 * once the typing rests (`REST_BEFORE_ASKING`). A read answered after a later one was asked
 * (another actor chosen or another text searched meanwhile, or the next changes of an earlier
 * choice) is dropped, so what shows is always the actor chosen and the text searched. Once the
 * database changed or the window takes the focus again (`useDataChanged`), and after a request
 * decided (`readAgain`), the changes are read again for the same actor and the same search, as
 * many as are shown, page after page, what shows kept meanwhile and kept when that read fails. A
 * read again waits for the next changes being read, and the next changes asked during a read again
 * are read after it: neither is lost. `settled` counts the reads from the first page answered,
 * failed ones included.
 */
export function useActivity() {
  // A new object for each actor chosen, each text searched, each new try and each read again,
  // which the reading follows; a read again keeps what shows until it is answered.
  const [asked, setAsked] = useState<Asked & { readonly isQuiet: boolean }>({
    actor: EVERY_ACTOR,
    search: "",
    isQuiet: false,
  });
  const { actor, search } = asked;
  const [typed, setTyped] = useState("");
  const [changes, setChanges] = useState<Changes>({ status: ChangesStatus.Loading });
  const [more, setMore] = useState<MoreChanges>(NO_MORE);
  const [settled, setSettled] = useState(0);
  // The first of the changes the last reading of the next ones added, which takes the focus.
  const [toFocus, setToFocus] = useState<string | undefined>(undefined);
  // Grows with each reading from the first page: a read answered for an earlier one is not shown.
  const reading = useRef(0);
  // The changes shown, which a read again counts and the next changes follow.
  const shown = useRef(changes);
  shown.current = changes;
  // Whether the next changes are being read, a read again is under way, a read again waits for
  // the next changes, and the next changes wait for a read again.
  const isReadingMore = useRef(false);
  const isReadingAgain = useRef(false);
  const readsAgainAfter = useRef(false);
  const readsMoreAfter = useRef(false);

  const readNext = useCallback(async (read: ReadChanges, filter: Asked): Promise<void> => {
    const { next } = read;
    if (next === null) {
      setMore(NO_MORE);
      return;
    }
    const current = reading.current;
    isReadingMore.current = true;
    setMore({ isLoading: true, hasFailed: false });
    const page = await askForPage(filter, next).catch(() => undefined);
    isReadingMore.current = false;
    if (current === reading.current) {
      if (page === undefined) {
        setMore({ isLoading: false, hasFailed: true });
      } else {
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
        setToFocus(first?.id);
      }
    }
    if (readsAgainAfter.current) {
      readsAgainAfter.current = false;
      setAsked((last) => ({ ...last, isQuiet: true }));
    }
  }, []);

  useEffect(() => {
    reading.current += 1;
    const current = reading.current;
    if (!asked.isQuiet) {
      readsMoreAfter.current = false;
      readsAgainAfter.current = false;
      setMore(NO_MORE);
      setToFocus(undefined);
      setChanges({ status: ChangesStatus.Loading });
    }
    const before = shown.current;
    const depth =
      asked.isQuiet && before.status === ChangesStatus.Listed ? countOf(before.read.days) : 0;
    isReadingAgain.current = asked.isQuiet;
    const settle = (read: ReadChanges | undefined) => {
      if (current !== reading.current) {
        return;
      }
      isReadingAgain.current = false;
      if (read !== undefined) {
        setChanges({ status: ChangesStatus.Listed, read });
      } else if (!(asked.isQuiet && shown.current.status === ChangesStatus.Listed)) {
        // A read again that fails keeps the changes shown; with none shown, it says the failure.
        setChanges({ status: ChangesStatus.Failed });
      }
      setSettled((count) => count + 1);
      if (readsMoreAfter.current) {
        readsMoreAfter.current = false;
        const now =
          read ?? (shown.current.status === ChangesStatus.Listed ? shown.current.read : undefined);
        if (now !== undefined) {
          void readNext(now, asked);
        } else {
          setMore(NO_MORE);
        }
      }
    };
    pagesTo(asked, depth, current, reading).then(settle, () => settle(undefined));
  }, [asked, readNext]);

  // What is typed is searched once the typing rests, trimmed: spaces alone search nothing.
  useEffect(() => {
    const rest = setTimeout(() => {
      const trimmed = typed.trim();
      setAsked((last) =>
        last.search === trimmed ? last : { ...last, search: trimmed, isQuiet: false },
      );
    }, REST_BEFORE_ASKING);
    return () => clearTimeout(rest);
  }, [typed]);

  const readAgain = useCallback(() => {
    if (isReadingMore.current) {
      readsAgainAfter.current = true;
      return;
    }
    // A read asked before this one is dropped from now on, not once it is asked: the reads
    // `settled` counts after this are this one's.
    reading.current += 1;
    setAsked((last) => ({ ...last, isQuiet: true }));
  }, []);
  useDataChanged(readAgain);

  const readMore = useCallback(() => {
    const now = shown.current;
    if (now.status !== ChangesStatus.Listed || now.read.next === null || isReadingMore.current) {
      return;
    }
    if (isReadingAgain.current) {
      // Asked during a read again: read once it is answered, after the changes it gives.
      readsMoreAfter.current = true;
      setMore({ isLoading: true, hasFailed: false });
      return;
    }
    void readNext(now.read, { actor, search });
  }, [actor, search, readNext]);

  const choose = useCallback(
    (chosen: string) => setAsked((last) => ({ ...last, actor: chosen, isQuiet: false })),
    [],
  );
  const tryAgain = useCallback(() => setAsked((last) => ({ ...last, isQuiet: false })), []);
  const isFiltered = actor !== EVERY_ACTOR || search !== "";
  return {
    actor,
    choose,
    typed,
    type: setTyped,
    isFiltered,
    changes,
    more,
    readMore,
    tryAgain,
    readAgain,
    settled,
    toFocus,
  };
}
