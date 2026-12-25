import {
  type ReactElement,
  type ReactNode,
  type RefObject,
  useId,
  useLayoutEffect,
  useState,
} from "react";
import { createPortal } from "react-dom";
import { Badge, type BadgeColour, BadgeSize } from "../badge/badge.tsx";
import type { Icon } from "../icons.tsx";
import { useLayer } from "../layer/layer.ts";
import { OverlayLayer, useOverlayContainer } from "../overlay-layer/overlay-layer.tsx";
import { attributesOf, type Trigger, TriggerContent } from "../trigger/trigger.tsx";

/**
 * How wide a sheet is: a question asked, a short form, a setting changed from a date with its
 * history, a sale with the margin it makes, a choice whose consequences it lists (the merge of two
 * articles), a form of several parts, a change that rewrites rows, each with its value (the dose of
 * an article), two columns of a form side by side, or what is read beside what it was read from, as a recipe beside the photo of its
 * sheet.
 */
export const SheetWidth = {
  Confirmation: "460",
  Short: "480",
  /** A format, then the parts and the scenarios of an export to check, two a line. */
  Export: "540",
  Sale: "560",
  Setting: "580",
  Consequences: "600",
  /** A name and its setting over choices drawn as cards, two a line: a new sale of a forecast. */
  Choices: "620",
  Form: "640",
  Rows: "660",
  /** A preview of the page beside the fields of its printing: the sheet "Imprimer". */
  Print: "900",
  /** Two columns of a form side by side: the allergens of an article beside its values. */
  Columns: "940",
  Wide: "980",
} as const;
export type SheetWidth = (typeof SheetWidth)[keyof typeof SheetWidth];

/** What a sheet is to assistive technology: a dialog, or the alert dialog of a question. */
export const SheetRole = { Dialog: "dialog", AlertDialog: "alertdialog" } as const;
export type SheetRole = (typeof SheetRole)[keyof typeof SheetRole];

export type SheetProps = {
  /**
   * The button that opens the sheet; none for a sheet its owner opens from elsewhere, an entry of a
   * menu.
   */
  readonly trigger?: Trigger;
  /**
   * The control of the page that opens a sheet without a trigger, which takes the focus back once
   * it closes; without it, what had the focus when the sheet opened takes it back.
   */
  readonly opener?: RefObject<HTMLElement | null>;
  /** The title of the sheet, which names it: "Nouveau fournisseur". */
  readonly title: string;
  /** What the sheet is for, in a sentence under its title, which describes it. */
  readonly text?: string;
  /** The badge before the title: a deletion's red bin. */
  readonly badge?: { readonly colour: BadgeColour; readonly icon: Icon };
  readonly width?: SheetWidth;
  readonly role?: SheetRole;
  /** Whether it is open, for an owner that closes it itself (once what it asks is done). */
  readonly open?: boolean;
  readonly onOpenChange?: (open: boolean) => void;
  /** The control that takes the focus when it opens, rather than its first. */
  readonly initialFocus?: RefObject<HTMLElement | null>;
  /** `SheetPart`s, then the actions: the cancel first, the action last. */
  readonly children: ReactNode;
};

/**
 * Prune A's `Sheet`: a dialog that drops from under the toolbar, square on top and rounded below,
 * over the page, which nothing else can be used beside. It is a modal popup of the layer: the focus
 * goes to its first control (or `initialFocus`) and Tab and Shift Tab stay inside it, the rest of
 * the page is hidden from assistive technology and does not scroll, and a press beside it does
 * nothing. Escape closes it, the focus back on its trigger. A macOS sheet dims nothing: neither
 * does this one. What opens from a control of the sheet, the list of a select, opens inside it,
 * where its focus and its presses are kept and assistive technology reaches it. A sheet opened
 * from a control of the page draws no trigger: its owner opens it, and the focus goes back to that
 * control.
 */
export function Sheet({
  trigger,
  opener,
  title,
  text,
  badge,
  width = SheetWidth.Short,
  role = SheetRole.Dialog,
  open,
  onOpenChange,
  initialFocus,
  children,
}: SheetProps): ReactElement {
  const [isOpenHere, setIsOpenHere] = useState(false);
  const isOpen = open ?? isOpenHere;
  const change = (next: boolean): void => {
    setIsOpenHere(next);
    onOpenChange?.(next);
  };
  const layer = useLayer({ isOpen, isModal: true, initialFocus, onEscape: () => change(false) });
  const container = useOverlayContainer() ?? document.body;
  const id = useId();
  const sheetId = `${id}sheet`;
  const titleId = `${id}title`;
  const textId = `${id}text`;
  const holdTrigger = layer.trigger;
  // Without a trigger, the opener takes the focus back once the sheet closes, or else what had the
  // focus when it opened.
  useLayoutEffect(() => {
    if (trigger !== undefined || !isOpen) {
      return;
    }
    if (opener !== undefined) {
      holdTrigger(opener.current);
    } else if (document.activeElement instanceof HTMLElement) {
      holdTrigger(document.activeElement);
    }
  }, [trigger, opener, isOpen, holdTrigger]);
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
          aria-controls={isOpen ? sheetId : undefined}
          data-popup-open={isOpen ? "" : undefined}
          onClick={() => change(true)}
        >
          <TriggerContent trigger={trigger} />
        </button>
      )}
      {isOpen
        ? createPortal(
            <>
              {/* What a press beside the sheet lands on, rather than on the page under it. */}
              <div className="ui-sheet-cover" role="presentation" />
              <div className="ui-sheet-viewport">
                {/* biome-ignore lint/a11y/useAriaPropsSupportedByRole: the role is a dialog or an alert dialog, both of which are modal and named. */}
                <div
                  ref={layer.popup}
                  id={sheetId}
                  role={role}
                  aria-modal="true"
                  aria-labelledby={titleId}
                  aria-describedby={text === undefined ? undefined : textId}
                  tabIndex={-1}
                  className="ui-sheet"
                  data-width={width}
                >
                  <div className="ui-sheet-head">
                    {badge === undefined ? null : (
                      <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Head} />
                    )}
                    <div>
                      <h2 id={titleId} className="ui-sheet-title">
                        {title}
                      </h2>
                      {text === undefined ? null : (
                        <p id={textId} className="ui-sheet-text">
                          {text}
                        </p>
                      )}
                    </div>
                  </div>
                  <OverlayLayer>
                    <div className="ui-sheet-body">{children}</div>
                  </OverlayLayer>
                </div>
              </div>
            </>,
            container,
          )
        : null}
    </>
  );
}

export type SheetPartProps = {
  /** Its heading, in the style of a label: "Première offre, facultative". */
  readonly label?: string;
  /** A hairline above it, for an optional part. */
  readonly isDivided?: boolean;
  readonly children: ReactNode;
};

/** Prune A's `SheetPart`: a part of a sheet's form, 20 points under what precedes it. */
export function SheetPart({ label, isDivided = false, children }: SheetPartProps): ReactElement {
  const id = useId();
  const divided = isDivided ? "" : undefined;
  if (label === undefined) {
    return (
      <div className="ui-sheet-part" data-divided={divided}>
        {children}
      </div>
    );
  }
  return (
    // biome-ignore lint/a11y/useSemanticElements: a fieldset draws its legend apart, which Prune A's part does not.
    <div className="ui-sheet-part" data-divided={divided} role="group" aria-labelledby={id}>
      <div id={id} className="ui-label ui-sheet-part-label">
        {label}
      </div>
      {children}
    </div>
  );
}

/** The actions of a sheet, at its end: the cancel first, the action last. */
export function SheetActions({ children }: { readonly children: ReactNode }): ReactElement {
  return <div className="ui-sheet-actions">{children}</div>;
}
