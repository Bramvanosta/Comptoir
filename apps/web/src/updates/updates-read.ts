import { useCallback, useEffect, useState } from "react";

/**
 * The event the desktop shell sends every window when where the updates stand changes,
 * `UPDATES_EVENT` of `src-tauri/src/updates/mod.rs`: a window reads them again.
 */
export const UPDATES_EVENT = "comptoir:updates";

/** What a window reads of the updates: not yet, what the core answered, or that it did not. */
export type UpdatesRead<Read> =
  | { readonly isRead: false; readonly failed: boolean }
  | { readonly isRead: true; readonly read: Read };

/**
 * What `ask`, declared once outside any component, answers of the updates, read when the window
 * shows and again each time the shell says they changed; `reread` asks again at once.
 */
export function useUpdatesRead<Read>(ask: () => Promise<Read>): {
  readonly updates: UpdatesRead<Read>;
  readonly reread: () => void;
  readonly answered: (read: Read) => void;
} {
  const [updates, setUpdates] = useState<UpdatesRead<Read>>({ isRead: false, failed: false });
  const answered = useCallback((read: Read) => setUpdates({ isRead: true, read }), []);
  const reread = useCallback(() => {
    ask().then(answered, () =>
      setUpdates((before) => (before.isRead ? before : { isRead: false, failed: true })),
    );
  }, [ask, answered]);
  useEffect(() => {
    reread();
    window.addEventListener(UPDATES_EVENT, reread);
    return () => window.removeEventListener(UPDATES_EVENT, reread);
  }, [reread]);
  return { updates, reread, answered };
}
