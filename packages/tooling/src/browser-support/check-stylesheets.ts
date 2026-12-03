import { findUnsupportedIn, formatFinding } from "./stylesheets.ts";

/**
 * What the check refuses in the stylesheets of the repository at `root`, one line per finding with
 * its file, its line and its feature; none when it passes.
 */
export async function checkStylesheets(root: string): Promise<readonly string[]> {
  const findings = await findUnsupportedIn(root);
  return findings.map(formatFinding);
}
