import { type ReactElement, type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import { answerOrError } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { ListingStatus, useListing } from "../listing/listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";

/** A pane of the window: its groups one under the other. */
export function SettingsPane({ children }: { readonly children: ReactNode }): ReactElement {
  return <div className="settings-pane">{children}</div>;
}

/** Rows on one card, a line between two. */
export function SettingsGroup({ children }: { readonly children: ReactNode }): ReactElement {
  return <div className="settings-group">{children}</div>;
}

/** What a row is, what it says under it, then its controls at its end. */
export function SettingsRow({
  name,
  nameId,
  said,
  children,
}: {
  readonly name: ReactNode;
  /** The identifier of its name, for a control the name labels. */
  readonly nameId?: string;
  readonly said?: ReactNode;
  readonly children?: ReactNode;
}): ReactElement {
  return (
    <div className="settings-row">
      <div className="settings-said">
        <div id={nameId}>{name}</div>
        {said === undefined ? null : <div className="settings-hint">{said}</div>}
      </div>
      {children === undefined ? null : <div className="settings-tools">{children}</div>}
    </div>
  );
}

/** A section of a pane: its label above what it holds. */
export function SettingsSection({
  label,
  end,
  children,
}: {
  readonly label: string;
  /** A control at the end of the label's line. */
  readonly end?: ReactNode;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <section className="settings-section">
      <div className="settings-section-head">
        <h2 className="settings-label">{label}</h2>
        {end}
      </div>
      {children}
    </section>
  );
}

function ReadOnce<Read>({
  ask,
  failure,
  onRetry,
  children,
}: {
  readonly ask: () => Promise<Read>;
  readonly failure: string;
  readonly onRetry: () => void;
  readonly children: (read: Read) => ReactElement;
}): ReactElement {
  const read = useListing(ask);
  if (read.status === ListingStatus.Listed) {
    return children(read.listed);
  }
  return read.status === ListingStatus.Failed ? (
    <ListingFailure message={failure} onRetry={onRetry} />
  ) : (
    <></>
  );
}

/**
 * What a pane shows once the core has answered `ask`, a function declared once outside any
 * component; that it could not be read otherwise, with the button that asks again.
 */
export function Reading<Read>(props: {
  readonly ask: () => Promise<Read>;
  readonly failure: string;
  readonly children: (read: Read) => ReactElement;
}): ReactElement {
  // Each try mounts the reading again, which asks the core again.
  const [tries, setTries] = useState(0);
  return <ReadOnce key={tries} {...props} onRetry={() => setTries((count) => count + 1)} />;
}

/**
 * Sends a request of a button to the core, and gives back what to say when it failed: the
 * message of its refusal, or that the core did not answer; nothing once it is done.
 */
export function useAsked(): (ask: () => Promise<unknown>) => Promise<string | undefined> {
  const { t } = useTranslation();
  return async (ask) => {
    const answer = await sent(() => answerOrError(ask()));
    if ("data" in answer) {
      return undefined;
    }
    return "failure" in answer ? answer.failure.message : t("settings.notAnswered");
  };
}
