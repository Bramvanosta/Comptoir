import { type ReactElement, useRef, useState } from "react";
import { BadgeColour } from "../badge/badge.tsx";
import { Button, ButtonVariant } from "../button/button.tsx";
import { Trash2Icon } from "../icons.tsx";
import { Sheet, SheetActions, SheetRole, SheetWidth } from "../sheet/sheet.tsx";
import type { Trigger } from "../trigger/trigger.tsx";

export type ConfirmationDialogProps = {
  readonly trigger: Trigger;
  /** The question, as the title of the dialog: "Supprimer la recette ?". */
  readonly title: string;
  /** What follows from confirming, in one sentence. */
  readonly sentence: string;
  readonly confirmLabel: string;
  readonly cancelLabel: string;
  /**
   * A confirmation that removes something: a red bin before its title, its action in the danger
   * colour, and the focus starting on the cancel.
   */
  readonly isDestructive?: boolean;
  readonly onConfirm: () => void;
};

/**
 * A question asked before an action, as a `Sheet` (Prune A): a title, a sentence, the action that
 * cancels and the one that confirms. It is the alert dialog of the Authoring Practices: when it
 * opens, the focus goes to the confirming action, or to the cancel for a destructive one, so that
 * Enter pressed at once removes nothing; Tab and Shift Tab stay inside it, the rest of the page is
 * hidden from assistive technology and does not scroll, and a press beside it does nothing. Escape
 * or the cancel closes it, the focus back on its trigger. Assistive technology hears an alert
 * dialog named by its title and described by its sentence.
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
  const [isOpen, setIsOpen] = useState(false);
  const cancel = useRef<HTMLButtonElement>(null);
  const confirm = useRef<HTMLButtonElement>(null);
  return (
    <Sheet
      trigger={trigger}
      title={title}
      text={sentence}
      role={SheetRole.AlertDialog}
      width={SheetWidth.Confirmation}
      {...(isDestructive ? { badge: { colour: BadgeColour.Red, icon: Trash2Icon } } : {})}
      open={isOpen}
      onOpenChange={setIsOpen}
      initialFocus={isDestructive ? cancel : confirm}
    >
      <SheetActions>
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
      </SheetActions>
    </Sheet>
  );
}
