import { appendFileSync } from "node:fs";
import { relative } from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";
import type {
  FullConfig,
  FullResult,
  Reporter,
  TestCase,
  TestResult,
} from "@playwright/test/reporter";

/** The file the durations are added to; without it, the reporter writes nothing. */
export const DURATIONS_VARIABLE = "COMPTOIR_COMPONENT_TIMINGS";

const ROOT_OF_THE_REPOSITORY = fileURLToPath(new URL("../../..", import.meta.url));
const SLOWEST_SHOWN = 10;
const MILLISECONDS_IN_A_SECOND = 1000;

function seconds(milliseconds: number): string {
  return `${(milliseconds / MILLISECONDS_IN_A_SECOND).toFixed(1)} s`;
}

/**
 * Adds to the file named by `COMPTOIR_COMPONENT_TIMINGS` how long a run of the component tests
 * took, its workers and its slowest tests, which CI prints after the check: what the job's time
 * is spent on. Prints nothing, so a check that passes stays silent.
 */
export default class DurationsReporter implements Reporter {
  private workers = 0;
  private folder = "";
  private readonly durations: { test: string; milliseconds: number }[] = [];

  printsToStdio(): boolean {
    return false;
  }

  onBegin(config: FullConfig): void {
    this.workers = config.workers;
    this.folder = relative(ROOT_OF_THE_REPOSITORY, config.rootDir);
  }

  onTestEnd(test: TestCase, result: TestResult): void {
    const file = relative(ROOT_OF_THE_REPOSITORY, test.location.file);
    this.durations.push({
      test: `${file}:${test.location.line} ${test.title}`,
      milliseconds: result.duration,
    });
  }

  onEnd(result: FullResult): void {
    const file = process.env[DURATIONS_VARIABLE];
    if (file === undefined || file === "") {
      return;
    }
    const total = this.durations.reduce((sum, { milliseconds }) => sum + milliseconds, 0);
    const slowest = this.durations
      .toSorted((a, b) => b.milliseconds - a.milliseconds)
      .slice(0, SLOWEST_SHOWN)
      .map(({ test, milliseconds }) => `  ${seconds(milliseconds)} ${test}\n`);
    appendFileSync(
      file,
      `Tests of ${this.folder}: ${this.durations.length} in ${seconds(result.duration)} on ${this.workers} workers, ${seconds(total)} of tests; the slowest:\n${slowest.join("")}`,
    );
  }
}
