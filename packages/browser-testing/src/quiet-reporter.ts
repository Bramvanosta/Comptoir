import { relative, sep } from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";
import { stripVTControlCharacters } from "node:util";
import type {
  Location,
  Reporter,
  TestCase,
  TestError,
  TestResult,
} from "@playwright/test/reporter";
import { NEXT_STEP_ATTACHMENT } from "./next-step.ts";

const ROOT_OF_THE_REPOSITORY = fileURLToPath(new URL("../../..", import.meta.url));
const ROOT_PREFIX = ROOT_OF_THE_REPOSITORY.endsWith(sep)
  ? ROOT_OF_THE_REPOSITORY
  : `${ROOT_OF_THE_REPOSITORY}${sep}`;

function placeOf(location: Location): string {
  const file = relative(ROOT_OF_THE_REPOSITORY, location.file);
  return `${file}:${location.line}:${location.column}`;
}

// What Playwright puts inside a message after what failed: the lines of the source around the
// place (`> 12 | code`, `   | ^`) and the calls that led there (`at name (file:12:3)`).
const SOURCE_EXCERPT_LINE = /^\s*>?\s*\d+ \|(\s|$)|^\s+\|\s+\^+\s*$/u;
const STACK_LINE = /^\s+at .*:\d+:\d+\)?$/u;

/**
 * The message of an error, with its expected and received values and Playwright's log of the
 * calls it waited on, without colour, source excerpt or stack, each path of the repository it
 * names starting at its root: a run in a container names its files as a run on this machine does.
 */
function messageOf(error: TestError): string {
  return stripVTControlCharacters(error.message ?? error.value ?? "")
    .split("\n")
    .filter((line) => !(SOURCE_EXCERPT_LINE.test(line) || STACK_LINE.test(line)))
    .join("\n")
    .replaceAll(ROOT_PREFIX, "")
    .trimEnd();
}

// What Playwright ends the name of each image a failed comparison of screenshots leaves with.
const IMAGES_OF_A_DIFFERENCE = [
  ["-expected.png", "expected"],
  ["-actual.png", "actual"],
  ["-diff.png", "difference"],
] as const;

// What Playwright starts its log of the calls with, at the end of a message.
const CALL_LOG_HEADING = "\nCall log:";

function withoutCallLog(message: string): string {
  const [before = message] = message.split(CALL_LOG_HEADING);
  return before.trimEnd();
}

/** Where the images of each failed comparison of a test are, one line per image. */
function imagesOf(result: TestResult): string[] {
  return result.attachments.flatMap(({ name, path }) => {
    const [, kind] = IMAGES_OF_A_DIFFERENCE.find(([ending]) => name.endsWith(ending)) ?? [];
    return kind === undefined || path === undefined
      ? []
      : [`${kind}: ${relative(ROOT_OF_THE_REPOSITORY, path)}`];
  });
}

/** What the test left for whoever reads its failure to do next, one text per attachment. */
function nextStepsOf(result: TestResult): string[] {
  return result.attachments.flatMap(({ name, body }) =>
    name === NEXT_STEP_ATTACHMENT && body !== undefined ? [body.toString("utf8")] : [],
  );
}

/**
 * The reporter of `pnpm check:e2e` and of `pnpm check:component`, written for a reader that is an
 * agent, like the output of the other checks: nothing for a test that passes; for one that fails,
 * the file, the line and the column of what fails, from the root of the repository, the title of
 * the test and the message, then, for a screenshot that differs from its reference, where the
 * expected image, the actual one and their difference are, and last what the test says to do next
 * (the attachment `NEXT_STEP_ATTACHMENT`). A test marked as failing that passes is said in one
 * line. No summary, no source excerpt, no stack, no colour.
 */
export default class QuietReporter implements Reporter {
  printsToStdio(): boolean {
    return true;
  }

  onTestEnd(test: TestCase, result: TestResult): void {
    if (result.status === test.expectedStatus || result.status === "skipped") {
      return;
    }
    if (result.errors.length === 0) {
      // A test marked as failing that passed: Playwright fails the run and gives no error.
      process.stderr.write(
        `${placeOf(test.location)} ${test.title}\nThe test ended as ${result.status}, where ${test.expectedStatus} was expected.\n`,
      );
    }
    const images = imagesOf(result);
    for (const error of result.errors) {
      const place = placeOf(error.location ?? test.location);
      // The images say what the log of the calls of a comparison would: it is left out.
      const message = images.length > 0 ? withoutCallLog(messageOf(error)) : messageOf(error);
      process.stderr.write(`${place} ${test.title}\n${message}\n`);
    }
    for (const line of [...images, ...nextStepsOf(result)]) {
      process.stderr.write(`${line}\n`);
    }
  }

  // An error outside any test: the setup that fails, a file that does not load.
  onError(error: TestError): void {
    const place = error.location === undefined ? "" : `${placeOf(error.location)} `;
    process.stderr.write(`${place}${messageOf(error)}\n`);
  }
}
