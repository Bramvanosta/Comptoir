import { createContext, useContext } from "react";

/**
 * What the shell gives a screen to read the sidebar again at once, after a write whose counts it
 * shows (the pill of Activité after a request decided): nothing outside the shell. The sidebar is
 * read again anyway once the database changed, a second at most after the write.
 */
export const ReadTheSidebarAgain = createContext<(() => void) | undefined>(undefined);

/** Reads the sidebar again at once, from an event of the screen; nothing outside the shell. */
export function useReadTheSidebarAgain(): () => void {
  const readAgain = useContext(ReadTheSidebarAgain);
  return () => readAgain?.();
}
