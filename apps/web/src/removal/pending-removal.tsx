import { BannerClosing, type Icon, UndoBanner } from "@comptoir/ui";
import {
  createContext,
  type ReactElement,
  type ReactNode,
  type RefObject,
  useCallback,
  useContext,
  useEffect,
  useEffectEvent,
  useMemo,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { useLocation } from "react-router";
import "./pending-removal.css";

/**
 * The keys that act a banner, as the Mac writes them: ⇧⌘Z, which brings back what an undo of
 * Activité took (CPT-16.13); ⌘Z, which undoes an invoice just recorded (CPT-29.8). The banner of a
 * deletion has none.
 */
export const BannerKeys = { Redo: "⇧⌘Z", Undo: "⌘Z" } as const;
export type BannerKeys = (typeof BannerKeys)[keyof typeof BannerKeys];

/** Whether a key pressed is the keys of a banner. */
const IS_PRESSED: Readonly<Record<BannerKeys, (event: KeyboardEvent) => boolean>> = {
  [BannerKeys.Redo]: (event) =>
    event.metaKey && event.shiftKey && !event.altKey && !event.ctrlKey && event.code === "KeyZ",
  [BannerKeys.Undo]: (event) =>
    event.metaKey && !event.shiftKey && !event.altKey && !event.ctrlKey && event.code === "KeyZ",
};

/**
 * Whether the focus is in a field, whose own keys a banner leaves to it: ⇧⌘Z redoes the typing,
 * ⌘⌫ deletes the line typed.
 */
export function isInAField(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLElement &&
    (target.isContentEditable || target.closest("input, textarea, select") !== null)
  );
}

/** The dialogs a key of a banner leaves alone: a sheet, a popover or the palette, open. */
const DIALOG = '[role="dialog"], [role="alertdialog"]';

/**
 * Whether a dialog is open, or the key was pressed in one: the banner behind it is not acted, as
 * it could not be pressed.
 */
function isInADialog(target: EventTarget | null): boolean {
  return (
    (target instanceof Element && target.closest(DIALOG) !== null) ||
    document.querySelector(DIALOG) !== null
  );
}

/**
 * A removal a screen asked for: what it hides, what its banner says, the page it belongs to, how
 * it is sent and how it is undone.
 */
export type Removal = {
  /** The identifier of what is removed, hidden from the moment it is removed. */
  readonly id: string;
  /** What the banner says of it, as the screen writes it from what the core wrote. */
  readonly message: string;
  /** The path of the page its banner belongs to: leaving that page closes it. */
  readonly page: string;
  /**
   * The other paths that are its page, if any: Articles with another article selected keeps the
   * banner of an invoice recorded (CPT-29.8).
   */
  readonly isOnItsPage?: (path: string) => boolean;
  /**
   * Sends the removal, which the core writes at once, and reads again what it changes; answers
   * what is said when it did not go through, so that the thing is shown again, and nothing once it
   * did.
   */
  readonly send: () => Promise<string | undefined>;
  /**
   * Asks the core to undo the removal from the change journal and reads again what it changes;
   * answers what is said when the thing could not come back, and nothing once it is back.
   */
  readonly undo: () => Promise<string | undefined>;
  /** Where the focus goes when "Annuler" was pressed: on what came back. */
  readonly focusWhenBack?: () => void;
  /** Where the focus goes when the banner that had it closed and the removal stays. */
  readonly focusWhenSent?: () => void;
  /** The action of the banner, "Annuler" unless said: "Rétablir" after an undo of Activité. */
  readonly action?: string;
  /** The icon before the message of the banner. */
  readonly icon?: Icon;
  /** The keys that act the banner while it shows, which it shows beside its action. */
  readonly keys?: BannerKeys;
};

/** What the screens read of the removals, and how they ask for one. */
export type PendingRemovals = {
  /**
   * Whether what has the identifier is hidden: removed, its removal being sent or sent, or its undo
   * being sent: what was removed shows again once the core kept it or brought it back.
   */
  readonly isHidden: (id: string) => boolean;
  /**
   * Hides what the removal names at once, sends it, and shows its banner in the place of the
   * banner of the removal before it, which closes and stays removed.
   */
  readonly removeLater: (removal: Removal) => void;
  /**
   * Answers once the core answered every removal and every undo sent: a write that reads what a
   * removal changes, a copy of the recipe, waits for it first.
   */
  readonly flush: () => Promise<void>;
  /**
   * How many removals and undos the core answered, a list that shows what they removed reading
   * itself again after each.
   */
  readonly sentCount: number;
  /**
   * Acts the banner of the removal of that identifier when it is the one shown, as its action
   * does, and answers whether it did: "Rétablir le changement" of Activité goes through the banner
   * of the undo it takes back, which then closes.
   */
  readonly act: (id: string) => boolean;
};

/** What the banner draws: the removal it shows, what is said of the last one, and its closing. */
type BannerState = {
  readonly shown: Shown | undefined;
  readonly failure: string | undefined;
  /**
   * Closes the banner of the removal; `focusElse`, given when the banner had the focus, is where it
   * goes when the removal names no place.
   */
  readonly close: (removal: Removal, closing: BannerClosing, focusElse?: () => void) => void;
};

const PendingRemovalsContext = createContext<PendingRemovals | undefined>(undefined);
const BannerStateContext = createContext<BannerState | undefined>(undefined);

/** The removals of the screen, which only a screen inside `PendingRemovalsProvider` reads. */
export function usePendingRemovals(): PendingRemovals {
  const pending = useContext(PendingRemovalsContext);
  if (pending === undefined) {
    throw new Error("A removal is asked outside PendingRemovalsProvider.");
  }
  return pending;
}

/**
 * Reads the list again once the core answered a removal or its undo, the sidebar's counts with it;
 * those answered before the list opened are in its first answer.
 */
export function useReadAfterARemoval(readAgain: () => void): void {
  const { sentCount } = usePendingRemovals();
  const readAfterTheRemoval = useEffectEvent(readAgain);
  const sentBefore = useRef(sentCount);
  useEffect(() => {
    if (sentCount !== sentBefore.current) {
      sentBefore.current = sentCount;
      readAfterTheRemoval();
    }
  }, [sentCount]);
}

/**
 * Whether the component is still drawn: a removal answered once its page was left reads nothing
 * again for a page no longer there.
 */
export function useIsDrawn(): RefObject<boolean> {
  const isDrawn = useRef(true);
  useEffect(() => {
    isDrawn.current = true;
    return () => {
      isDrawn.current = false;
    };
  }, []);
  return isDrawn;
}

/** How long what came back may take to be drawn again before the focus goes elsewhere. */
const BACK_WITHIN_MS = 1500;

const isFocusLost = (): boolean =>
  document.activeElement === null || document.activeElement === document.body;

/**
 * Gives the focus to what came back once it is drawn: a list that reads itself again after the
 * undo draws it a few frames later. When it is not drawn in time, `focusElse` takes the focus; when
 * something else took it meanwhile, it stays there.
 */
function focusOnceDrawn(focus: () => void, focusElse: () => void): void {
  const until = performance.now() + BACK_WITHIN_MS;
  const attempt = (): void => {
    if (!isFocusLost()) {
      return;
    }
    focus();
    if (!isFocusLost()) {
      return;
    }
    if (performance.now() > until) {
      focusElse();
      return;
    }
    requestAnimationFrame(attempt);
  };
  attempt();
}

/** The removal whose banner shows, keyed so that the next removal draws a banner of its own. */
type Shown = { readonly removal: Removal; readonly key: number };

/** What is said of a removal or an undo that failed, and the removal, whose page it is said on. */
type Failure = { readonly said: string; readonly removal: Removal };

/** Whether the path is the page of the removal. */
function isOnThePageOf(removal: Removal, path: string): boolean {
  return removal.page === path || removal.isOnItsPage?.(path) === true;
}

/** A set with one more identifier, or one fewer. */
const withId = (ids: ReadonlySet<string>, id: string) => new Set([...ids, id]);
const withoutId = (ids: ReadonlySet<string>, id: string) =>
  new Set([...ids].filter((kept) => kept !== id));

/**
 * The removals of the screens (decisions.md, "A deletion written at once, undone from the
 * journal"): a removal hides its thing at once, is sent to the core at once, which writes it, and
 * shows its banner, which stays until "Annuler" is pressed, it is closed, the next removal
 * replaces it, or its page is left inside the application. "Annuler" asks the core to undo the
 * removal from the change journal, and the thing shows again once the core brought it back;
 * closing the banner sends nothing. A removal the core refused, or an undo it refused, shows the
 * thing as the core keeps it and says why under the banner, until the next removal or the next
 * page. The provider lies above every route, so that a removal outlives the frame it was asked in,
 * and `PendingRemovalsBanner` draws its banner in the frame.
 */
export function PendingRemovalsProvider({
  children,
}: {
  readonly children: ReactNode;
}): ReactElement {
  const { pathname } = useLocation();
  const [shown, setShown] = useState<Shown | undefined>(undefined);
  // The banner shown, as the last removal left it, read by the next before the page redraws.
  const latest = useRef<Shown | undefined>(undefined);
  // What is hidden while the core has not answered its removal or its undo.
  const [waiting, setWaiting] = useState<ReadonlySet<string>>(new Set());
  // What the core removed and did not bring back.
  const [gone, setGone] = useState<ReadonlySet<string>>(new Set());
  // What is said of the last removal or undo that failed, and the page of that removal.
  const [failure, setFailure] = useState<Failure | undefined>(undefined);
  const [sentCount, setSentCount] = useState(0);
  const keys = useRef(0);
  // The answer of the core to each removal sent, whether it removed the thing, which its undo waits
  // for.
  const removed = useRef(new Map<Removal, Promise<boolean>>());
  // What the core has not answered yet, which `flush` waits for.
  const unanswered = useRef(new Set<Promise<unknown>>());
  // Where the focus goes once what the banner closing changed is drawn.
  const focusNext = useRef<(() => void) | undefined>(undefined);

  const show = useCallback((next: Shown | undefined): void => {
    latest.current = next;
    setShown(next);
  }, []);

  /** Keeps the call in what `flush` waits for until the core answered it. */
  const tracked = useCallback(<T,>(call: Promise<T>): Promise<T> => {
    unanswered.current.add(call);
    const answered = () => {
      unanswered.current.delete(call);
    };
    call.then(answered, answered);
    return call;
  }, []);

  const send = useCallback(
    async (removal: Removal): Promise<boolean> => {
      setWaiting((ids) => withId(ids, removal.id));
      const said = await removal.send();
      if (said === undefined) {
        setGone((ids) => withId(ids, removal.id));
      } else {
        setFailure({ said, removal });
        // A removal refused has nothing to undo: its banner goes.
        if (latest.current?.removal === removal) {
          show(undefined);
        }
      }
      setWaiting((ids) => withoutId(ids, removal.id));
      setSentCount((count) => count + 1);
      return said === undefined;
    },
    [show],
  );

  const undo = useCallback(
    async (
      removal: Removal,
      removing: Promise<boolean> | undefined,
      focusElse: (() => void) | undefined,
    ): Promise<void> => {
      const isRemoved = (await removing) ?? false;
      if (!isRemoved) {
        // The core kept the thing: it shows already.
        return;
      }
      setWaiting((ids) => withId(ids, removal.id));
      const said = await removal.undo();
      if (said === undefined) {
        setGone((ids) => withoutId(ids, removal.id));
        const { focusWhenBack } = removal;
        if (focusElse !== undefined) {
          focusNext.current =
            focusWhenBack === undefined
              ? focusElse
              : () => focusOnceDrawn(focusWhenBack, focusElse);
        }
      } else {
        setFailure({ said, removal });
        if (focusElse !== undefined) {
          focusNext.current = removal.focusWhenSent ?? focusElse;
        }
      }
      setWaiting((ids) => withoutId(ids, removal.id));
      setSentCount((count) => count + 1);
    },
    [],
  );

  const removeLater = useCallback(
    (removal: Removal): void => {
      const before = latest.current;
      if (before !== undefined) {
        removed.current.delete(before.removal);
      }
      keys.current += 1;
      show({ removal, key: keys.current });
      setFailure(undefined);
      removed.current.set(removal, tracked(send(removal)));
    },
    [send, show, tracked],
  );

  const flush = useCallback(async (): Promise<void> => {
    await Promise.all([...unanswered.current]);
  }, []);

  // A page left inside the application closes the banner of another page, and what is said; the
  // page a removal opens with its banner, the list after a recipe deleted, keeps it.
  // A failure said of a removal of the page opened stays: a removal the core refused before the
  // page it opens was drawn, the list after a recipe deleted, says why there.
  const leave = useEffectEvent((page: string) => {
    setFailure((said) =>
      said !== undefined && isOnThePageOf(said.removal, page) ? said : undefined,
    );
    const before = latest.current;
    if (before !== undefined && !isOnThePageOf(before.removal, page)) {
      show(undefined);
    }
  });
  const lastPage = useRef(pathname);
  useEffect(() => {
    if (pathname !== lastPage.current) {
      lastPage.current = pathname;
      leave(pathname);
    }
  }, [pathname]);

  useEffect(() => {
    const focus = focusNext.current;
    focusNext.current = undefined;
    focus?.();
  });

  const close = useCallback(
    (removal: Removal, closing: BannerClosing, focusElse?: () => void): void => {
      show(undefined);
      const removing = removed.current.get(removal);
      removed.current.delete(removal);
      if (closing === BannerClosing.Acted) {
        void tracked(undo(removal, removing, focusElse));
      } else if (focusElse !== undefined) {
        focusNext.current = removal.focusWhenSent ?? focusElse;
      }
    },
    [show, tracked, undo],
  );

  const act = useCallback(
    (id: string): boolean => {
      const now = latest.current;
      if (now === undefined || now.removal.id !== id) {
        return false;
      }
      close(now.removal, BannerClosing.Acted);
      return true;
    },
    [close],
  );

  const pending = useMemo<PendingRemovals>(
    () => ({
      isHidden: (id) => waiting.has(id) || gone.has(id),
      removeLater,
      flush,
      sentCount,
      act,
    }),
    [waiting, gone, removeLater, flush, sentCount, act],
  );
  const bannerState = useMemo<BannerState>(
    () => ({ shown, failure: failure?.said, close }),
    [shown, failure, close],
  );

  return (
    <PendingRemovalsContext value={pending}>
      <BannerStateContext value={bannerState}>{children}</BannerStateContext>
    </PendingRemovalsContext>
  );
}

/**
 * The screen of a frame and, over its bottom, the banner of the last removal, whichever screen it
 * was asked on.
 */
export function PendingRemovalsBanner({
  content,
  children,
}: {
  /** Where the focus goes when a banner that had it closes and its owner names no place. */
  readonly content: RefObject<HTMLElement | null>;
  readonly children: ReactNode;
}): ReactElement {
  const { t } = useTranslation();
  const state = useContext(BannerStateContext);
  if (state === undefined) {
    throw new Error("A banner of removals is drawn outside PendingRemovalsProvider.");
  }
  const { shown, failure, close } = state;
  const isEmpty = shown === undefined && failure === undefined;
  const banner = useRef<HTMLDivElement>(null);
  // The keys of the banner act it while it shows, wherever the focus is but in a field or a
  // dialog, and while no dialog is open.
  const pressed = useEffectEvent((event: KeyboardEvent) => {
    const keys = shown?.removal.keys;
    if (shown === undefined || keys === undefined || !IS_PRESSED[keys](event)) {
      return;
    }
    if (isInAField(event.target) || isInADialog(event.target)) {
      return;
    }
    event.preventDefault();
    const hadFocus = banner.current?.contains(document.activeElement) ?? false;
    close(
      shown.removal,
      BannerClosing.Acted,
      hadFocus ? () => content.current?.focus() : undefined,
    );
  });
  const hasKeys = shown?.removal.keys !== undefined;
  useEffect(() => {
    if (!hasKeys) {
      return;
    }
    const listener = (event: KeyboardEvent) => pressed(event);
    document.addEventListener("keydown", listener);
    return () => document.removeEventListener("keydown", listener);
  }, [hasKeys]);
  return (
    <>
      {children}
      {isEmpty ? null : (
        // Room at the end of the screen, so that the banner over its bottom hides none of it.
        <div className="pending-removal-room" />
      )}
      {isEmpty ? null : (
        <div ref={banner} className="pending-removal">
          {failure === undefined ? null : (
            <p className="pending-removal-failure" role="alert">
              {failure}
            </p>
          )}
          {shown === undefined ? null : (
            <UndoBanner
              key={shown.key}
              message={shown.removal.message}
              action={shown.removal.action ?? t("removal.undo")}
              closeLabel={t("removal.close")}
              {...(shown.removal.icon === undefined ? {} : { icon: shown.removal.icon })}
              {...(shown.removal.keys === undefined ? {} : { shortcut: shown.removal.keys })}
              onClose={(closing, { hadFocus }) => {
                const toContent = () => content.current?.focus();
                close(shown.removal, closing, hadFocus ? toContent : undefined);
              }}
            />
          )}
        </div>
      )}
    </>
  );
}
