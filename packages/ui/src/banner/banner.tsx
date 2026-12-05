import { type ReactElement, useCallback, useEffect, useRef, useState } from "react";
import { type Icon, XIcon } from "../icons.tsx";
import { Kbd } from "../marks/marks.tsx";

/** Why a banner closed, as it tells its owner: its action was pressed, or it was closed without it. */
export const BannerClosing = {
  Acted: "acted",
  Dismissed: "dismissed",
} as const;
export type BannerClosing = (typeof BannerClosing)[keyof typeof BannerClosing];

/** How the banner was when it closed: whether the focus was inside it, which its closing loses. */
export type BannerClosed = {
  readonly hadFocus: boolean;
};

export type UndoBannerProps = {
  readonly message: string;
  /** The text of its one action: "Annuler". */
  readonly action: string;
  /** The name of the button that closes it without its action: "Fermer". */
  readonly closeLabel: string;
  /** The icon before the message: the bin of a removal. */
  readonly icon?: Icon;
  /** The keys that do the same as its action, as the Mac writes them: "⌘Z". Its owner listens to them. */
  readonly shortcut?: string;
  /**
   * Told once, when the banner closes: why, and whether the focus was inside it. Its content is
   * gone then, and the focus with it: an owner told `hadFocus` moves the focus to an element of
   * its own (the place of what was removed, or what follows it).
   */
  readonly onClose: (closing: BannerClosing, closed: BannerClosed) => void;
};

/**
 * Prune A's `UndoBanner`: what was just done and how to undo it, a band in the colour of the
 * sidebar with its action and its shortcut. It keeps no time (docs/decisions.md, lot 12, P-17): it
 * stays until its action or its close button is pressed, its undo being the only way back (WCAG
 * 2.2.1), and tells its owner which, once; it then shows nothing, and the owner decides where the
 * focus goes. It is placed by its owner. Assistive technology hears its message and its action
 * politely, as a status: the region is drawn empty first and filled once it is in the page, which
 * a screen reader announces where it may not announce a region that arrives full.
 */
export function UndoBanner({
  message,
  action,
  closeLabel,
  icon: BannerIcon,
  shortcut,
  onClose,
}: UndoBannerProps): ReactElement {
  const [isFilled, setIsFilled] = useState(false);
  const [isClosed, setIsClosed] = useState(false);
  const isTold = useRef(false);
  const owner = useRef(onClose);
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

  useEffect(() => setIsFilled(true), []);

  return (
    <div ref={region} role="status" className="ui-banner">
      {isFilled && !isClosed ? (
        <>
          {BannerIcon === undefined ? null : <BannerIcon />}
          <p className="ui-banner-message">{message}</p>
          <span className="ui-banner-actions">
            <button
              type="button"
              className="ui-banner-action"
              onClick={() => close(BannerClosing.Acted)}
            >
              {action}
            </button>
            {shortcut === undefined ? null : <Kbd>{shortcut}</Kbd>}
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
