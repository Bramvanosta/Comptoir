import { type ReactElement, type ReactNode, useId } from "react";

export type MessagesProps = {
  /** What is said under the control: a text, or a text with a mark before it. */
  readonly hint?: ReactNode | undefined;
  readonly error?: string | undefined;
};

export type Messages = {
  /** What the control takes as `aria-describedby`: its hint, then its error, when each is there. */
  readonly describedBy: string | undefined;
  /** What is said under the control. */
  readonly messages: ReactElement;
};

/**
 * What is said under the control of a field: its hint, then its error, both tied to the control
 * as its description. The error sits in a region that is always there and announces politely
 * what appears in it: an error that arrives while the focus is elsewhere is said once, and the
 * same error given again changes nothing, so it is not said again.
 */
export function useMessages({ hint, error }: MessagesProps): Messages {
  const prefix = useId();
  const hintId = `${prefix}hint`;
  const errorId = `${prefix}error`;
  const ids = [...(hint === undefined ? [] : [hintId]), ...(error === undefined ? [] : [errorId])];
  return {
    describedBy: ids.length === 0 ? undefined : ids.join(" "),
    messages: (
      <>
        {hint === undefined ? null : (
          <p id={hintId} className="ui-hint">
            {hint}
          </p>
        )}
        <div aria-live="polite">
          {error === undefined ? null : (
            <div id={errorId} className="ui-error">
              {error}
            </div>
          )}
        </div>
      </>
    ),
  };
}
