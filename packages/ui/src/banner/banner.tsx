import { type ReactElement, useCallback, useEffect, useRef, useState } from "react";
import { XIcon } from "../icons.tsx";

/**
 * Why a banner closed, as it tells its owner: its time passed, its action was pressed, or it was
 * closed without its action.
 */
export const BannerClosing = {
  Expired: "expired",
  Acted: "acted",
  Dismissed: "dismissed",
} as const;
export type BannerClosing = (typeof BannerClosing)[keyof typeof BannerClosing];

/** How the banner was when it closed: whether the focus was inside it, which its closing loses. */
export type BannerClosed = {
  readonly hadFocus: boolean;
};

/**
 * What gives the banner the time: the clock the application gives its screens, which a test
 * replaces.
 */
export type BannerClock = {
  now(): Date;
};

/**
 * How long the banner stays, from the moment it shows, its time stopped while the pointer is over
 * it or the focus inside it, and the clock it counts on. Without them, it stays until it is
 * closed: what a banner whose action is the only way back is given (WCAG 2.2.1), which needs no
 * clock.
 */
export type BannerTime =
  | { readonly clock: BannerClock; readonly seconds: number }
  | { readonly clock?: undefined; readonly seconds?: undefined };

export type BannerProps = BannerTime & {
  readonly message: string;
  /** The text of its one action: "Annuler". */
  readonly action: string;
  /** The name of the button that closes it without its action: "Fermer". */
  readonly closeLabel: string;
  /**
   * Told once, when the banner closes: why, and whether the focus was inside it. Its content is
   * gone then, and the focus with it: an owner told `hadFocus` moves the focus to an element of
   * its own (the place of what was removed, or what follows it).
   */
  readonly onClose: (closing: BannerClosing, closed: BannerClosed) => void;
};

// How often the banner reads its clock: the clock only tells the time, and a test moves it.
const READ_THE_CLOCK_EVERY_MS = 100;
const MS_IN_A_SECOND = 1000;

/**
 * The time of a timed banner: what it has left, counted from `since` while it runs, and what holds
 * it. It runs when neither the pointer nor the focus holds it; `since` is null while it is held.
 */
type Countdown = {
  readonly clock: BannerClock;
  left: number;
  since: number | null;
  isPointerIn: boolean;
  isFocusIn: boolean;
};

/**
 * A message with one action, which a screen shows after a removal it can still undo. It closes
 * when its action is pressed, when its close button is pressed or, given a time, when that time
 * has passed on its clock, a time that stops while the pointer is over it or the focus inside it;
 * it tells its owner which of these happened, once; it then shows nothing, and the owner decides
 * where the focus goes. It is placed by its owner. Assistive technology hears its message and its
 * action politely, as a status: the region is drawn empty first and filled once it is in the page,
 * which a screen reader announces where it may not announce a region that arrives full.
 */
export function Banner({
  message,
  action,
  closeLabel,
  onClose,
  ...timing
}: BannerProps): ReactElement {
  const [isFilled, setIsFilled] = useState(false);
  const [isClosed, setIsClosed] = useState(false);
  const isTold = useRef(false);
  const owner = useRef(onClose);
  const countdown = useRef<Countdown | null>(null);
  if (countdown.current === null && timing.seconds !== undefined) {
    countdown.current = {
      clock: timing.clock,
      left: timing.seconds * MS_IN_A_SECOND,
      since: timing.clock.now().getTime(),
      isPointerIn: false,
      isFocusIn: false,
    };
  }
  useEffect(() => {
    owner.current = onClose;
  }, [onClose]);

  const region = useRef<HTMLDivElement>(null);
  const close = useCallback((closing: BannerClosing): void => {
    if (isTold.current) {
      return;
    }
    isTold.current = true;
    const hadFocus = region.current?.contains(document.activeElement) ?? false;
    setIsClosed(true);
    owner.current(closing, { hadFocus });
  }, []);

  /** Stops the time while the pointer or the focus holds the banner, and lets it run again after. */
  const hold = useCallback((holder: "isPointerIn" | "isFocusIn", isIn: boolean): void => {
    const time = countdown.current;
    if (time === null) {
      return;
    }
    time[holder] = isIn;
    const now = time.clock.now().getTime();
    const isHeld = time.isPointerIn || time.isFocusIn;
    if (isHeld && time.since !== null) {
      time.left -= now - time.since;
      time.since = null;
    } else if (!isHeld && time.since === null) {
      time.since = now;
    }
  }, []);

  useEffect(() => setIsFilled(true), []);

  useEffect(() => {
    if (isClosed || countdown.current === null) {
      return undefined;
    }
    const counted = countdown.current;
    const timer = setInterval(() => {
      if (counted.since !== null && counted.clock.now().getTime() - counted.since >= counted.left) {
        close(BannerClosing.Expired);
      }
    }, READ_THE_CLOCK_EVERY_MS);
    return () => clearInterval(timer);
  }, [isClosed, close]);

  return (
    <div
      ref={region}
      role="status"
      className="ui-banner"
      onPointerEnter={() => hold("isPointerIn", true)}
      onPointerLeave={() => hold("isPointerIn", false)}
      onFocus={() => hold("isFocusIn", true)}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) {
          hold("isFocusIn", false);
        }
      }}
    >
      {isFilled && !isClosed ? (
        <>
          <p className="ui-banner-message">{message}</p>
          <span className="ui-banner-actions">
            <button
              type="button"
              className="ui-banner-action"
              onClick={() => close(BannerClosing.Acted)}
            >
              {action}
            </button>
            <button
              type="button"
              className="ui-banner-close"
              aria-label={closeLabel}
              onClick={() => close(BannerClosing.Dismissed)}
            >
              <XIcon />
            </button>
          </span>
        </>
      ) : null}
    </div>
  );
}
