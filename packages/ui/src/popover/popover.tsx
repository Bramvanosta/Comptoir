import {
  type ReactElement,
  type ReactNode,
  type RefObject,
  useId,
  useLayoutEffect,
  useState,
} from "react";
import { createPortal } from "react-dom";
import { Align, Anchoring, Side, useLayer } from "../layer/layer.ts";
import { useOverlayContainer } from "../overlay-layer/overlay-layer.tsx";
import { attributesOf, type Trigger, TriggerContent } from "../trigger/trigger.tsx";

export type PopoverProps = {
  /** The button that opens it; none for a popover its owner opens from elsewhere (`anchor`). */
  readonly trigger?: Trigger;
  /**
   * The element a popover without a trigger of its own is placed against, on its left, aligned on
   * its top: a form opened from an entry of a menu, over the page beside the inspector (mockup
   * Offre-modifier). The focus goes back to it once closed.
   */
  readonly anchor?: RefObject<HTMLElement | null>;
  /**
   * A popover placed against its anchor as against a trigger: under it, aligned on its start, or
   * above it without room there; the row under a table it sells from (`Rentabilite-canal-article`).
   */
  readonly isUnderTheAnchor?: boolean;
  /** What the popover is for, which names it for assistive technology: the screen shows it otherwise. */
  readonly label: string;
  /** Whether it is open, for an owner that closes it itself (once a choice is made in it). */
  readonly open?: boolean;
  readonly onOpenChange?: (open: boolean) => void;
  /**
   * The control that takes the focus when it opens, for a popover whose first control is not
   * where a person starts (the choice the recipe has, rather than a handle before it). Without it,
   * or while it holds no element, the first control does.
   */
  readonly initialFocus?: RefObject<HTMLElement | null>;
  readonly children: ReactNode;
};

// Under its trigger, aligned on its left edge, at the gap of the mockup's `.menu`, moved from the
// corner of the page (see `Anchoring`), five pixels from the edge of the window: where Base UI
// kept it, which the screens of the category and of the yield were drawn with.
const UNDER_AT_THE_START = {
  side: Side.Bottom,
  align: Align.Start,
  gap: 6,
  anchoring: Anchoring.Page,
  roomFromTheEdge: 5,
} as const;

// On the left of its anchor, aligned on its top, at the gap of the menu, away from the edge.
const ON_THE_LEFT = {
  side: Side.Left,
  align: Align.Start,
  gap: 8,
  anchoring: Anchoring.Page,
  roomFromTheEdge: 5,
} as const;

/**
 * What a control opens over the page beside it, which the screen fills: the mockup's popover of the
 * category of a recipe. A popup of the layer that is not modal: it drops under its trigger,
 * aligned on its left edge, or above it without room there. When it opens, the focus goes to the
 * control its owner names, or to its first control, once it is in its place; Escape or a press
 * outside closes it, the focus back on the trigger, which says whether it is open
 * (`aria-expanded`) and what it opens (`aria-controls`); Tab out of it closes it too, the focus left
 * where it went. Assistive technology hears a dialog of its label.
 */
export function Popover({
  trigger,
  anchor,
  isUnderTheAnchor = false,
  label,
  open,
  onOpenChange,
  initialFocus,
  children,
}: PopoverProps): ReactElement {
  const [isOpenHere, setIsOpenHere] = useState(false);
  const isOpen = open ?? isOpenHere;
  const change = (next: boolean): void => {
    setIsOpenHere(next);
    onOpenChange?.(next);
  };
  const close = (): void => change(false);
  const layer = useLayer({
    isOpen,
    placement: anchor === undefined || isUnderTheAnchor ? UNDER_AT_THE_START : ON_THE_LEFT,
    isFocusMovedIn: true,
    initialFocus,
    onEscape: close,
    onPressOutside: close,
    onFocusOutside: close,
    onTriggerGone: close,
  });
  const container = useOverlayContainer() ?? document.body;
  const popoverId = `${useId()}popover`;
  const holdTheTrigger = layer.trigger;
  // An anchor is held as the trigger of the layer once it is opened, so that it is placed against it.
  useLayoutEffect(() => {
    if (isOpen && anchor?.current) {
      holdTheTrigger(anchor.current);
    }
  }, [isOpen, anchor, holdTheTrigger]);
  return (
    <>
      {trigger === undefined ? null : (
        <button
          ref={layer.trigger}
          type="button"
          {...attributesOf(trigger)}
          // Without it, WebKit on macOS leaves a button out of Tab (see button.tsx).
          tabIndex={0}
          aria-haspopup="dialog"
          aria-expanded={isOpen}
          aria-controls={isOpen ? popoverId : undefined}
          data-popup-open={isOpen ? "" : undefined}
          onClick={() => change(!isOpen)}
        >
          <TriggerContent trigger={trigger} />
        </button>
      )}
      {isOpen
        ? createPortal(
            // The positioner is what the layer places; the popover is drawn inside it.
            <div ref={layer.popup} className="ui-popup-positioner">
              <div
                id={popoverId}
                role="dialog"
                aria-label={label}
                tabIndex={-1}
                className="ui-popup ui-popover"
              >
                {children}
              </div>
            </div>,
            container,
          )
        : null}
    </>
  );
}
