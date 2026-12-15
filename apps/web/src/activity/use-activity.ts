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

/**
 * The changes of the actor chosen in "Qui" that name what is searched, the latest first, read
 * fifty at a time from the core, which says what asks for the next ones. What is typed is searched
 * once the typing rests (`REST_BEFORE_ASKING`). A read answered after a later one was asked
 * (another actor chosen or another text searched meanwhile, or the next changes of an earlier
 * choice) is dropped, so what shows is always the actor chosen and the text searched. Once the
 * database changed or the window takes the focus again (`useDataChanged`), and after a request
 * decided (`readAgain`), the first page is read again for the same actor and the same search,
 * what shows kept meanwhile and kept when that read fails; `settled` counts the reads of a first
 * page answered, failed ones included.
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
  // Grows with each reading of a first page: a read answered for an earlier one is not shown.
  const reading = useRef(0);

  useEffect(() => {
    reading.current += 1;
    const current = reading.current;
    setMore(NO_MORE);
    setToFocus(undefined);
    if (!asked.isQuiet) {
      setChanges({ status: ChangesStatus.Loading });
    }
    const settle = (shown: (last: Changes) => Changes) => {
      if (current === reading.current) {
        setChanges(shown);
        setSettled((count) => count + 1);
      }
    };
    askForPage(asked).then(
      (page) =>
        settle(() => ({
          status: ChangesStatus.Listed,
          read: { days: page.days, next: page.next },
        })),
      // A read again that fails keeps the changes shown; with none shown, it says the failure.
      () =>
        settle((last) =>
          asked.isQuiet && last.status === ChangesStatus.Listed
            ? last
            : { status: ChangesStatus.Failed },
        ),
    );
  }, [asked]);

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

  const readAgain = useCallback(() => setAsked((last) => ({ ...last, isQuiet: true })), []);
  useDataChanged(readAgain);

  const readMore = useCallback(async () => {
    if (changes.status !== ChangesStatus.Listed || changes.read.next === null || more.isLoading) {
      return;
    }
    const current = reading.current;
    const { read } = changes;
    setMore({ isLoading: true, hasFailed: false });
    const page = await askForPage({ actor, search }, read.next ?? undefined).catch(() => undefined);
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
    setToFocus(first?.id);
  }, [changes, actor, search, more.isLoading]);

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
