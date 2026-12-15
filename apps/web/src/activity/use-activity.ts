import { useCallback, useEffect, useRef, useState } from "react";
import type {
  JournalActors,
  JournalQuery,
  ShownJournalDay,
  ShownJournalPage,
  ShownRequests,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { REST_BEFORE_ASKING } from "../listing/asked-listing.ts";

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

/** What the changes are read for: the actor chosen, and the text searched, trimmed. */
type Asked = { readonly chip: string; readonly search: string };

/**
 * A page of the changes of the chip that name what is searched, after the mark given; rejects
 * when the core failed.
 */
function askForPage({ chip, search }: Asked, after?: string): Promise<ShownJournalPage> {
  const query: JournalQuery = {
    ...(chip === EVERY_ACTOR ? {} : { actor: chip }),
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
 * The changes of the chip chosen that name what is searched, the latest first, read fifty at a
 * time from the core, which says what asks for the next ones. What is typed is searched once the
 * typing rests (`REST_BEFORE_ASKING`). A read answered after a later one was asked (another chip
 * chosen or another text searched meanwhile, or the next changes of an earlier chip) is dropped,
 * so what shows is always the chip chosen and the text searched. Read again from the first page,
 * the first change can take the focus once it shows (`readAgain`), as after a request decided.
 */
export function useActivity() {
  // A new object for each chip chosen, each text searched and each new try, which the reading
  // follows; and whether the first change takes the focus once read.
  const [asked, setAsked] = useState<Asked & { readonly focusesFirst: boolean }>({
    chip: EVERY_ACTOR,
    search: "",
    focusesFirst: false,
  });
  const { chip, search } = asked;
  const [typed, setTyped] = useState("");
  const [changes, setChanges] = useState<Changes>({ status: ChangesStatus.Loading });
  const [more, setMore] = useState<MoreChanges>(NO_MORE);
  // The change that takes the focus once it shows: the first of those a reading added, or the
  // first of all after a read that asks it.
  const [toFocus, setToFocus] = useState<string | undefined>(undefined);
  // Grows with each reading of a chip: a read answered for an earlier one is not shown.
  const reading = useRef(0);

  useEffect(() => {
    reading.current += 1;
    const current = reading.current;
    setMore(NO_MORE);
    setToFocus(undefined);
    if (!asked.focusesFirst) {
      setChanges({ status: ChangesStatus.Loading });
    }
    const settle = (settled: Changes) => {
      if (current === reading.current) {
        setChanges(settled);
        if (asked.focusesFirst && settled.status === ChangesStatus.Listed) {
          setToFocus(settled.read.days[0]?.changes[0]?.id);
        }
      }
    };
    askForPage(asked).then(
      (page) =>
        settle({ status: ChangesStatus.Listed, read: { days: page.days, next: page.next } }),
      () => settle({ status: ChangesStatus.Failed }),
    );
  }, [asked]);

  // What is typed is searched once the typing rests, trimmed: spaces alone search nothing.
  useEffect(() => {
    const rest = setTimeout(() => {
      const trimmed = typed.trim();
      setAsked((last) =>
        last.search === trimmed ? last : { ...last, search: trimmed, focusesFirst: false },
      );
    }, REST_BEFORE_ASKING);
    return () => clearTimeout(rest);
  }, [typed]);

  const readMore = useCallback(async () => {
    if (changes.status !== ChangesStatus.Listed || changes.read.next === null || more.isLoading) {
      return;
    }
    const current = reading.current;
    const { read } = changes;
    setMore({ isLoading: true, hasFailed: false });
    const page = await askForPage({ chip, search }, read.next ?? undefined).catch(() => undefined);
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
  }, [changes, chip, search, more.isLoading]);

  const choose = useCallback(
    (chosen: string) => setAsked((last) => ({ ...last, chip: chosen, focusesFirst: false })),
    [],
  );
  const tryAgain = useCallback(() => setAsked((last) => ({ ...last, focusesFirst: false })), []);
  const readAgain = useCallback(() => setAsked((last) => ({ ...last, focusesFirst: true })), []);
  const isFiltered = chip !== EVERY_ACTOR || search !== "";
  return {
    chip,
    choose,
    typed,
    type: setTyped,
    isFiltered,
    changes,
    more,
    readMore,
    tryAgain,
    readAgain,
    toFocus,
  };
}
