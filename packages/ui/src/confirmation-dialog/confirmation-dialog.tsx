import { type ReactElement, useId, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Button, ButtonVariant } from "../button/button.tsx";
import { useLayer } from "../layer/layer.ts";
import { useOverlayContainer } from "../overlay-layer/overlay-layer.tsx";
import { attributesOf, type Trigger, TriggerContent } from "../trigger/trigger.tsx";

export type ConfirmationDialogProps = {
  readonly trigger: Trigger;
  /** The question, as the title of the dialog: "Supprimer la recette ?". */
  readonly title: string;
  /** What follows from confirming, in one sentence. */
  readonly sentence: string;
  readonly confirmLabel: string;
  readonly cancelLabel: string;
  /** A confirmation that removes something: its action is in the danger colour, and the focus starts on the cancel. */
  readonly isDestructive?: boolean;
  readonly onConfirm: () => void;
};

/**
 * A question asked before an action, over the page, which nothing else can be used beside: a
 * title, a sentence, the action that confirms and the one that cancels. It is the alert dialog of
 * the Authoring Practices, a modal popup of the layer: when it opens, the focus goes to the
 * confirming action, or to the cancel for a destructive one, so that Enter pressed at once removes
 * nothing; Tab and Shift Tab stay inside it, the rest of the page is hidden from assistive
 * technology and does not scroll, and a press beside it does nothing. Escape or the cancel closes
 * it, the focus back on its trigger. Assistive technology hears an alert dialog named by its
 * title and described by its sentence.
 */
export function ConfirmationDialog({
  trigger,
  title,
  sentence,
  confirmLabel,
  cancelLabel,
  isDestructive = false,
  onConfirm,
}: ConfirmationDialogProps): ReactElement {
  const container = useOverlayContainer() ?? document.body;
  const [isOpen, setIsOpen] = useState(false);
  const cancel = useRef<HTMLButtonElement>(null);
  const confirm = useRef<HTMLButtonElement>(null);
  const layer = useLayer({
    isOpen,
    isModal: true,
    initialFocus: isDestructive ? cancel : confirm,
    onEscape: () => setIsOpen(false),
  });
  const id = useId();
  const dialogId = `${id}dialog`;
  const titleId = `${id}title`;
  const sentenceId = `${id}sentence`;
  return (
    <>
      <button
        ref={layer.trigger}
        type="button"
        {...attributesOf(trigger)}
        // Without it, WebKit on macOS leaves a button out of Tab (see button.tsx).
        tabIndex={0}
        aria-haspopup="dialog"
        aria-expanded={isOpen}
        aria-controls={isOpen ? dialogId : undefined}
        data-popup-open={isOpen ? "" : undefined}
        onClick={() => setIsOpen(true)}
      >
        <TriggerContent trigger={trigger} />
      </button>
      {isOpen
        ? createPortal(
            <>
              {/* What a press beside the dialog lands on, rather than on the page under it. */}
              <div className="ui-dialog-cover" role="presentation" />
              <div className="ui-dialog-backdrop" role="presentation" />
              <div className="ui-dialog-viewport">
                <div
                  ref={layer.popup}
                  id={dialogId}
                  role="alertdialog"
                  aria-modal="true"
                  aria-labelledby={titleId}
                  aria-describedby={sentenceId}
                  tabIndex={-1}
                  className="ui-dialog"
                >
                  <h2 id={titleId} className="ui-dialog-title">
                    {title}
                  </h2>
                  <p id={sentenceId} className="ui-dialog-sentence">
                    {sentence}
                  </p>
                  <div className="ui-dialog-actions">
                    <Button ref={cancel} onClick={() => setIsOpen(false)}>
                      {cancelLabel}
                    </Button>
                    <Button
                      ref={confirm}
                      variant={isDestructive ? ButtonVariant.Danger : ButtonVariant.Primary}
                      onClick={() => {
                        setIsOpen(false);
                        onConfirm();
                      }}
                    >
                      {confirmLabel}
                    </Button>
                  </div>
                </div>
              </div>
            </>,
            container,
          )
        : null}
    </>
  );
}
