import { useEffect, useEffectEvent } from "react";

/**
 * The event the window gets when the database changed, from the assistant's server, another
 * process, or the application itself: `DATA_CHANGED_EVENT` of `src-tauri/src/desktop.rs`, which
 * asks the database every second (decided by Bram on 2026-12-05).
 */
export const DATA_CHANGED_EVENT = "comptoir:data-changed";

/**
 * Calls `onChanged` each time the database changed, and each time the window takes the focus
 * again: what the screen shows of it is read again. Reading again replaces no value being typed:
 * a field keeps what is typed while the value it was given stays the same.
 */
export function useDataChanged(onChanged: () => void): void {
  const changed = useEffectEvent(onChanged);
  useEffect(() => {
    const listener = (): void => changed();
    window.addEventListener(DATA_CHANGED_EVENT, listener);
    window.addEventListener("focus", listener);
    return () => {
      window.removeEventListener(DATA_CHANGED_EVENT, listener);
      window.removeEventListener("focus", listener);
    };
  }, []);
}
