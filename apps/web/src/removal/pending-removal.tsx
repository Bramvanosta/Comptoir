import { BannerClosing, UndoBanner } from "@comptoir/ui";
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
 * A removal a screen asked for and has not sent: what it hides, what its banner says, the page it
 * belongs to, and how it is sent.
 */
export type Removal = {
  /** The identifier of what is removed, hidden from the moment it is removed. */
  readonly id: string;
  /** What the banner says of it, as the screen writes it from what the core wrote. */
  readonly message: string;
  /** The path of the page its banner belongs to: leaving that page sends it. */
  readonly page: string;
  /**
   * Sends the removal and reads again what it changes; answers what is said when it did not go
   * through, so that the thing is shown again, and nothing once it did.
   */
  readonly send: () => Promise<string | undefined>;
  /** Where the focus goes when "Annuler" was pressed: on what came back. */
  readonly focusWhenBack?: () => void;
  /** Where the focus goes when the banner that had it closed and the removal is sent. */
  readonly focusWhenSent?: () => void;
};

/** What the screens read of the removals not sent yet, and how they ask for one. */
export type PendingRemovals = {
  /**
   * Whether what has the identifier is hidden: removed and its banner shown, being sent, or sent:
   * what was removed never shows again, and what the core kept shows again once it answered.
   */
  readonly isHidden: (id: string) => boolean;
  /**
   * Hides what the removal names at once and shows its banner, in place of the banner of the
   * removal before it, which is then sent.
   */
  readonly removeLater: (removal: Removal) => void;
  /**
   * Sends the removal whose banner shows and closes that banner, answering once the core answered:
   * a write that reads what the removal changes, a copy of the recipe, waits for it first.
   */
  readonly flush: () => Promise<void>;
  /** How many removals were sent, a list that shows what they removed reading itself again after each. */
  readonly sentCount: number;
};

/** What the banner draws: the removal it shows, what is said of the last one sent, and its closing. */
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

/** The removals not sent yet of the screen, which only a screen inside `PendingRemovalsProvider` reads. */
export function usePendingRemovals(): PendingRemovals {
  const pending = useContext(PendingRemovalsContext);
  if (pending === undefined) {
    throw new Error("A removal is asked outside PendingRemovalsProvider.");
  }
  return pending;
}

/**
 * Reads the list again once a removal is sent, the sidebar's counts with it; the removals sent
 * before the list opened are in its first answer.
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
 * Whether the component is still drawn: a removal sent once its page was left reads nothing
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

/** The removal whose banner shows, keyed so that the next removal draws a banner of its own. */
type Shown = { readonly removal: Removal; readonly key: number };

/** A set with one more identifier, or one fewer. */
const withId = (ids: ReadonlySet<string>, id: string) => new Set([...ids, id]);
const withoutId = (ids: ReadonlySet<string>, id: string) =>
  new Set([...ids].filter((kept) => kept !== id));

/**
 * The removals of the screens, held until their banner says what to do (decisions.md, "Lot 8",
 * and Claude's call on CPT-05.4): a removal hides its thing at once and shows its banner, which
 * stays until "Annuler" is pressed, which brings the thing back and sends nothing, until it is
 * closed, the next removal replaces it, or its page is left inside the application, each of which
 * sends the removal once. An application that quits with a banner open sends nothing: the thing
 * stays. A removal that did not go through shows its thing again and says why under the banner,
 * until the next removal or the next page. The provider lies above every route, so that a removal
 * outlives the frame it was asked in, and `PendingRemovalsBanner` draws its banner in the frame.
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
  const [sending, setSending] = useState<ReadonlySet<string>>(new Set());
  // Hides an identifier for good, which holds while the core never gives an identifier twice.
  const [gone, setGone] = useState<ReadonlySet<string>>(new Set());
  const [failure, setFailure] = useState<string | undefined>(undefined);
  const [sentCount, setSentCount] = useState(0);
  const keys = useRef(0);
  // Where the focus goes once what the banner closing changed is drawn.
  const focusNext = useRef<(() => void) | undefined>(undefined);

  const show = useCallback((next: Shown | undefined): void => {
    latest.current = next;
    setShown(next);
  }, []);

  const send = useCallback(async (removal: Removal): Promise<void> => {
    setSending((ids) => withId(ids, removal.id));
    const said = await removal.send();
    if (said === undefined) {
      setGone((ids) => withId(ids, removal.id));
    } else {
      setFailure(said);
    }
    setSending((ids) => withoutId(ids, removal.id));
    setSentCount((count) => count + 1);
  }, []);

  const removeLater = useCallback(
    (removal: Removal): void => {
      const before = latest.current;
      keys.current += 1;
      show({ removal, key: keys.current });
      setFailure(undefined);
      if (before !== undefined) {
        void send(before.removal);
      }
    },
    [send, show],
  );

  const flush = useCallback(async (): Promise<void> => {
    const before = latest.current;
    if (before !== undefined) {
      show(undefined);
      await send(before.removal);
    }
  }, [send, show]);

  // A page left inside the application sends the removal of its banner; the page a removal opens
  // with its banner, the list after a recipe deleted, keeps it.
  const leave = useEffectEvent((page: string) => {
    setFailure(undefined);
    const before = latest.current;
    if (before !== undefined && before.removal.page !== page) {
      show(undefined);
      void send(before.removal);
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
      const isBack = closing === BannerClosing.Acted;
      if (focusElse !== undefined) {
        focusNext.current = (isBack ? removal.focusWhenBack : removal.focusWhenSent) ?? focusElse;
      }
      if (!isBack) {
        void send(removal);
      }
    },
    [send, show],
  );

  const shownId = shown?.removal.id;
  const pending = useMemo<PendingRemovals>(
    () => ({
      isHidden: (id) => id === shownId || sending.has(id) || gone.has(id),
      removeLater,
      flush,
      sentCount,
    }),
    [shownId, sending, gone, removeLater, flush, sentCount],
  );
  const bannerState = useMemo<BannerState>(
    () => ({ shown, failure, close }),
    [shown, failure, close],
  );

  return (
    <PendingRemovalsContext value={pending}>
      <BannerStateContext value={bannerState}>{children}</BannerStateContext>
    </PendingRemovalsContext>
  );
}

/**
 * The screen of a frame and, over its bottom, the banner of the removal not sent yet, whichever
 * screen it was asked on.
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
  return (
    <>
      {children}
      {isEmpty ? null : (
        // Room at the end of the screen, so that the banner over its bottom hides none of it.
        <div className="pending-removal-room" />
      )}
      {isEmpty ? null : (
        <div className="pending-removal">
          {failure === undefined ? null : (
            <p className="pending-removal-failure" role="alert">
              {failure}
            </p>
          )}
          {shown === undefined ? null : (
            <UndoBanner
              key={shown.key}
              message={shown.removal.message}
              action={t("removal.undo")}
              closeLabel={t("removal.close")}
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
