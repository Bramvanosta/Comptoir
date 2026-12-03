import { Button, ButtonVariant, Panel, PlusIcon } from "@comptoir/ui";
import type { ReactElement, Ref } from "react";
import "./listing.css";

/**
 * What a list shows when it holds nothing yet: that it is empty, what to create first, and the
 * button that creates it.
 */
export function ListInvitation({
  none,
  invitation,
  action,
  onAct,
  ref,
}: {
  readonly none: string;
  readonly invitation: string;
  readonly action: string;
  readonly onAct: () => void;
  /** The button, which takes the focus back when the creation it opened is cancelled. */
  readonly ref: Ref<HTMLElement>;
}): ReactElement {
  return (
    <Panel>
      <div className="list-invitation">
        <p>
          <strong>{none}</strong>
        </p>
        <p>{invitation}</p>
      </div>
      <div>
        <Button variant={ButtonVariant.Primary} onClick={onAct} ref={ref}>
          <PlusIcon />
          {action}
        </Button>
      </div>
    </Panel>
  );
}
