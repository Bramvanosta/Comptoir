import { SpinnerIcon } from "@comptoir/ui";
import type { ReactElement } from "react";
import "./invoices.css";

/**
 * What an invoice whose reading is asked says, in the core's words ("Lecture en cours"), after the
 * spinner of the kit that turns while it waits its turn or is read: its state in the list, and the
 * subtitle of its screen (Recette 0.3.0-rc.1, CPT-12).
 */
export function ReadingUnderWay({ said }: { readonly said: string }): ReactElement {
  return (
    <span className="invoices-reading">
      <SpinnerIcon className="invoices-reading-spinner" />
      {said}
    </span>
  );
}
