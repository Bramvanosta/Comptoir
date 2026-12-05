import { useEffect, useRef, useState } from "react";
import { useDataChanged } from "../data/data-changed.ts";

/** How long the typing rests before a list is asked again, in milliseconds. */
export const REST_BEFORE_ASKING = 250;

/** What a list asked again and again shows: its last answer, and where the last ask is. */
export type AskedListing<Listed> = {
  /** The last answer; kept while a later ask is under way, and when it fails. */
  readonly listed: Listed | undefined;
  /** The `resting` key the last answer, or the last failure, was asked for. */
  readonly answeredFor: string | undefined;
  /** That the last ask failed: the core or the API refused, or was not reached. */
  readonly hasFailed: boolean;
  /** That an ask is resting or under way. */
  readonly isAsking: boolean;
  /** Asks again at once, for the keys of now. */
  readonly readAgain: () => void;
};

type Asked<Listed> = Omit<AskedListing<Listed>, "readAgain">;

type Keys = { readonly atOnce: string; readonly resting: string };

const NOTHING = { listed: undefined, answeredFor: undefined, hasFailed: false, isAsking: false };

/**
 * A list asked with `ask`, which gives nothing or is rejected when it fails, and asked again when
 * one of its keys changes. The first ask, a change of `atOnce` and `readAgain` ask at once; a
 * change of `resting` alone, what is typed, asks once the typing rests (`REST_BEFORE_ASKING`).
 * An answer to an earlier ask that arrives after a later one is dropped. `ask` is the one of the
 * last render when it is called: the keys may be the text trimmed while it sends the text as
 * typed. While `skip`, nothing is asked and nothing is listed; what is typed after it rests.
 * Once the database changed, or the window takes the focus again, it is asked again
 * (`useDataChanged`).
 */
export function useAskedListing<Listed>(
  ask: () => Promise<Listed | undefined>,
  {
    atOnce = "",
    resting = "",
    skip = false,
  }: { readonly atOnce?: string; readonly resting?: string; readonly skip?: boolean } = {},
): AskedListing<Listed> {
  const [asked, setAsked] = useState<Asked<Listed>>({ ...NOTHING, isAsking: !skip });
  const [again, setAgain] = useState(0);
  const latest = useRef(ask);
  const asks = useRef(0);
  const keysAsked = useRef<Keys | undefined>(undefined);

  useEffect(() => {
    latest.current = ask;
  });

  // biome-ignore lint/correctness/useExhaustiveDependencies(again): asking again is running this again.
  useEffect(() => {
    asks.current += 1;
    const current = asks.current;
    const before = keysAsked.current;
    keysAsked.current = { atOnce, resting };
    if (skip) {
      setAsked(NOTHING);
      return;
    }
    const isTyped = before !== undefined && before.atOnce === atOnce && before.resting !== resting;
    setAsked((shown) => ({ ...shown, isAsking: true }));
    const settle = (listed: Listed | undefined) => {
      if (current === asks.current) {
        setAsked((shown) => ({
          listed: listed ?? shown.listed,
          answeredFor: resting,
          hasFailed: listed === undefined,
          isAsking: false,
        }));
      }
    };
    const asking = () => latest.current().then(settle, () => settle(undefined));
    if (!isTyped) {
      void asking();
      return;
    }
    const rest = setTimeout(asking, REST_BEFORE_ASKING);
    return () => clearTimeout(rest);
  }, [atOnce, resting, skip, again]);

  // What the database holds changed: the list is asked again, its last answer kept meanwhile.
  useDataChanged(() => {
    if (!skip) {
      setAgain((count) => count + 1);
    }
  });

  return {
    ...asked,
    readAgain: () => {
      // Asking from the render this asks in, as a write that waits for the answer reads it.
      setAsked((shown) => ({ ...shown, isAsking: true }));
      setAgain((count) => count + 1);
    },
  };
}
