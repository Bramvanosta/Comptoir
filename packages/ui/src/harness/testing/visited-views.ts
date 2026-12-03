import { appendFileSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import process from "node:process";
import type { FullResult, Reporter } from "@playwright/test/reporter";
import { nameOfView } from "../../../gallery/view.ts";
import { VIEWS } from "../../../gallery/views.tsx";

// The tests run in several processes: each writes the views it opens in one file, whose place the
// reporter below leaves in this variable before the first of them starts.
const VISITED_VIEWS_VARIABLE = "COMPTOIR_VISITED_VIEWS";
const FOLDER_PREFIX = "comptoir-component-";

// What follows `playwright test` on the command line of a run: a file, `-g`, a shard. A run is
// full when nothing does, which is how `pnpm check:component` and `pnpm component:native` run it.
const ARGUMENTS_BEFORE_A_FILTER = 3;

function isFullRun(): boolean {
  return process.argv.length <= ARGUMENTS_BEFORE_A_FILTER;
}

/** Records that a test opened a view. */
export function recordVisit(name: string): void {
  const record = process.env[VISITED_VIEWS_VARIABLE];
  if (record !== undefined) {
    appendFileSync(record, `${name}\n`);
  }
}

/**
 * Fails a run in which a view of the gallery was opened by no test: a view nobody opens is checked
 * by nothing. Only a full run whose tests all passed is held to it: a run of some tests opens
 * some views, and a test that failed before it opened its view has said so itself.
 */
export default class VisitedViewsReporter implements Reporter {
  private folder: string | undefined;

  printsToStdio(): boolean {
    return false;
  }

  onBegin(): void {
    this.folder = mkdtempSync(join(tmpdir(), FOLDER_PREFIX));
    const record = join(this.folder, "visited");
    appendFileSync(record, "");
    process.env[VISITED_VIEWS_VARIABLE] = record;
  }

  // A promise: Playwright takes the status of a run from what a reporter resolves with.
  async onEnd(result: FullResult): Promise<{ status: FullResult["status"] } | undefined> {
    const record = process.env[VISITED_VIEWS_VARIABLE];
    if (this.folder === undefined || record === undefined) {
      return undefined;
    }
    const visited = new Set(readFileSync(record, "utf8").split("\n"));
    rmSync(this.folder, { recursive: true });
    const forgotten = VIEWS.map(nameOfView).filter((name) => !visited.has(name));
    if (result.status !== "passed" || !isFullRun() || forgotten.length === 0) {
      return undefined;
    }
    process.stderr.write(
      `No component test opens these views of the gallery: ${forgotten.join(", ")}. A view is opened with openView, by the gallery test or by a test of its own.\n`,
    );
    return { status: "failed" };
  }
}
