import { type KeyboardEvent, useRef } from "react";

/**
 * Which keys walk a group of choices that is one stop of the keyboard. Tabs go with the arrows of
 * their row and reach its ends with Home and End; the choices of a radio group go with every
 * arrow; the items of a menu go with the arrows of their column and reach its ends with Home and
 * End; the options of a list go the same way, but stop at its ends rather than going round, as the
 * Authoring Practices say of each. The proposals of a field go round with the up and down arrows
 * alone: Home and End move the caret of the field.
 */
export const Walk = {
  Tabs: "tabs",
  Radios: "radios",
  Menu: "menu",
  List: "list",
  Proposals: "proposals",
} as const;
export type Walk = (typeof Walk)[keyof typeof Walk];

const Step = { Previous: "previous", Next: "next", First: "first", Last: "last" } as const;
type Step = (typeof Step)[keyof typeof Step];

const COLUMN: Readonly<Record<string, Step>> = {
  ArrowUp: Step.Previous,
  ArrowDown: Step.Next,
  Home: Step.First,
  End: Step.Last,
};

const STEPS: Readonly<Record<Walk, Readonly<Record<string, Step>>>> = {
  [Walk.Tabs]: {
    ArrowLeft: Step.Previous,
    ArrowRight: Step.Next,
    Home: Step.First,
    End: Step.Last,
  },
  [Walk.Radios]: {
    ArrowLeft: Step.Previous,
    ArrowUp: Step.Previous,
    ArrowRight: Step.Next,
    ArrowDown: Step.Next,
  },
  [Walk.Menu]: COLUMN,
  [Walk.List]: COLUMN,
  [Walk.Proposals]: { ArrowUp: Step.Previous, ArrowDown: Step.Next },
};

/** The walks that go round, from one end to the other, rather than stopping at the ends. */
const ROUND: ReadonlySet<Walk> = new Set([Walk.Tabs, Walk.Radios, Walk.Menu, Walk.Proposals]);

function indexAfter(step: Step, index: number, count: number, isRound: boolean): number {
  switch (step) {
    case Step.Previous:
      return isRound ? (index - 1 + count) % count : Math.max(index - 1, 0);
    case Step.Next:
      return isRound ? (index + 1) % count : Math.min(index + 1, count - 1);
    case Step.First:
      return 0;
    case Step.Last:
      return count - 1;
  }
}

/**
 * The value a key moves to from the choice that has the focus, round from one end to the other
 * for a walk that goes round, or nothing for a key that does not walk the group. A key that walks
 * it is the group's alone: the page does not scroll with it.
 */
export function valueAfterKey(
  event: KeyboardEvent,
  walk: Walk,
  values: readonly string[],
  focused: string,
): string | undefined {
  const step = STEPS[walk][event.key];
  const index = values.indexOf(focused);
  if (step === undefined || index === -1 || event.altKey || event.ctrlKey || event.metaKey) {
    return undefined;
  }
  event.preventDefault();
  return values[indexAfter(step, index, values.length, ROUND.has(walk))];
}

/**
 * The choice of a group that the keyboard stops on: the chosen one, or the first while none of
 * them is chosen, so that the group is always reached.
 */
export function stopOf(values: readonly string[], chosen: string | undefined): string | undefined {
  return chosen !== undefined && values.includes(chosen) ? chosen : values[0];
}

/** The letters typed one after the other within this time, in milliseconds, are one search. */
const LETTERS_WITHIN = 500;

/** A choice of a list, by its value, and the text a person reads on it. */
export type Labelled = { readonly value: string; readonly label: string };

export type Letters = {
  /**
   * The value of the choice the letters typed so far reach from the one given, or nothing for a
   * key that is not a letter. A letter typed again alone goes to the next choice that starts with
   * it, round from the last to the first; letters typed one after the other go to the first choice,
   * from the one given, that starts with them all, so "rev" reaches "Revendus", and when none does
   * the search starts again from the last letter. From no choice, the search starts at the first.
   * Accents and case are left out of the comparison: "e" reaches "Émincé". A letter is the list's
   * alone: the page does not scroll with Space while a search is under way.
   */
  readonly valueAfter: (
    event: KeyboardEvent,
    choices: readonly Labelled[],
    from: string | undefined,
  ) => string | undefined;
  /** Whether letters are being typed: a Space then belongs to the search. */
  readonly isSearching: (event: KeyboardEvent) => boolean;
  /** Ends the search, when the list closes. */
  readonly forget: () => void;
};

// The marks an accented letter is written with once it is taken apart (NFD): "É" is "E" and one.
const COMBINING_MARKS = /[\u0300-\u036f]/gu;

/** The letters as they are searched: without their accents, in lower case, so "e" finds "Émincé". */
function folded(text: string): string {
  return text.normalize("NFD").replace(COMBINING_MARKS, "").toLowerCase();
}

/**
 * The search of a list by the first letters of its choices, as the Authoring Practices give it to
 * a menu and a list: the letters are kept while they are typed one after the other.
 */
export function useLetters(): Letters {
  const typed = useRef({ letters: "", at: Number.NEGATIVE_INFINITY });
  const isSearching = (event: KeyboardEvent): boolean =>
    typed.current.letters !== "" && event.timeStamp - typed.current.at < LETTERS_WITHIN;
  const forget = (): void => {
    typed.current = { letters: "", at: Number.NEGATIVE_INFINITY };
  };
  const valueAfter = (
    event: KeyboardEvent,
    choices: readonly Labelled[],
    from: string | undefined,
  ): string | undefined => {
    const isLetter =
      event.key.length === 1 &&
      !event.altKey &&
      !event.ctrlKey &&
      !event.metaKey &&
      (event.key !== " " || isSearching(event));
    if (!isLetter || choices.length === 0) {
      return undefined;
    }
    event.preventDefault();
    const letters = `${isSearching(event) ? typed.current.letters : ""}${folded(event.key)}`;
    typed.current = { letters, at: event.timeStamp };
    const at = choices.findIndex(({ value }) => value === from);
    const isOneLetterAgain = [...letters].every((letter) => letter === letters[0]);
    // One letter again goes on from the next choice; more letters search from this one; from no
    // choice, the search starts at the first.
    const start = at === -1 ? 0 : isOneLetterAgain ? at + 1 : at;
    const sought = isOneLetterAgain ? letters.slice(0, 1) : letters;
    const ordered = [...choices.slice(start), ...choices.slice(0, start)];
    const found = ordered.find(({ label }) => folded(label).startsWith(sought));
    if (found !== undefined || letters.length === 1) {
      return found?.value;
    }
    // Letters no choice starts with: the search starts again from the last one.
    forget();
    return valueAfter(event, choices, from);
  };
  return { isSearching, valueAfter, forget };
}
