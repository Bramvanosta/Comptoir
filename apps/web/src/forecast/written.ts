import { useState } from "react";

/**
 * What a write answered, shown until the core is read again: what it answered replaces what was
 * read, the base being what a write answers.
 */
export function useWritten<Read>(read: Read | undefined): {
  readonly shown: Read | undefined;
  readonly keep: (written: Read) => void;
} {
  const [written, setWritten] = useState<{ readonly over: Read | undefined; readonly by: Read }>();
  const shown = written !== undefined && written.over === read ? written.by : read;
  return { shown, keep: (by) => setWritten({ over: read, by }) };
}
