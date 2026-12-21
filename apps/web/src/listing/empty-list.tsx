import {
  Button,
  ButtonVariant,
  EmptyState,
  type EmptyStateProps,
  type Icon,
  PlusIcon,
} from "@comptoir/ui";
import type { ReactElement } from "react";
import "./listing.css";

/** The main action of an empty list: its words, its icon (the plus by default) and what it does. */
export type EmptyListAction = {
  readonly label: string;
  readonly icon?: Icon;
  readonly onAct: () => void;
};

/**
 * A screen or a list that holds nothing yet (acceptance of 0.3.0-rc.2, CPT-14): Prune A's
 * `EmptyState`, the badges of what it will hold, a title, one sentence on where to begin, and its
 * main action centred under them, as Recettes, Articles and Fournisseurs show theirs.
 */
export function EmptyList({
  marks,
  title,
  text,
  action,
}: Omit<EmptyStateProps, "children"> & {
  readonly action?: EmptyListAction;
}): ReactElement {
  const ActionIcon = action?.icon ?? PlusIcon;
  return (
    <EmptyState marks={marks} title={title} {...(text === undefined ? {} : { text })}>
      {action === undefined ? null : (
        <div className="empty-list-action">
          <Button variant={ButtonVariant.Primary} onClick={action.onAct}>
            <ActionIcon />
            {action.label}
          </Button>
        </div>
      )}
    </EmptyState>
  );
}
