import { existsSync } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import process from "node:process";
import { NEXT_STEP_ATTACHMENT } from "@comptoir/browser-testing";
import { expect, type Locator, test } from "@playwright/test";
import { REFERENCES_FOLDER, ReferencesUse, referencesUse } from "../../../component-references.ts";
import { nameOfReference, nameOfView, type ViewName } from "../../../gallery/view.ts";
import { decodePng, differenceBetween, encodePng } from "./png.ts";

// What scripts/check-component.sh gives its container from a CI job.
const IN_CI = process.env["CI"] !== undefined && process.env["CI"] !== "";

const WHAT_TO_DO =
  "If the change is wanted, run `pnpm component:update` and look at each changed image beside the mockup before committing it; if it is not, fix the component.";
const WHERE_THE_IMAGES_ARE =
  "The expected, actual and difference images are in the artifact `component` of this run.";

const WHAT_TO_DO_WITHOUT_REFERENCE =
  "Run `pnpm component:update` and look at the new image beside the mockup before committing it.";

/** Leaves, for the reporter to print last, what whoever reads the failure does next. */
async function say(...lines: readonly string[]): Promise<void> {
  await test.info().attach(NEXT_STEP_ATTACHMENT, { body: lines.join("\n") });
}

/** After a difference: where its images are, for a run of CI, whose folder is gone, and what to do. */
async function sayWhatToDo(): Promise<void> {
  await say(...(IN_CI ? [WHERE_THE_IMAGES_ARE, WHAT_TO_DO] : [WHAT_TO_DO]));
}

/** Keeps the three images of a difference with the test, named as Playwright names its own. */
async function keepImages(
  name: string,
  images: { readonly expected: Buffer; readonly actual: Buffer; readonly diff: Buffer },
): Promise<void> {
  for (const [kind, body] of Object.entries(images)) {
    const file = `${name}-${kind}.png`;
    const path = test.info().outputPath(file);
    await writeFile(path, body);
    await test.info().attach(file, { path, contentType: "image/png" });
  }
}

/**
 * The views whose reference may differ by a few pixels, with the most pixels each may: the corners
 * Chromium smooths differently from one run to the next, which no change of the view settled.
 * Decided by Bram on 2026-12-04 for this view alone ("Tolerating a view of the icons").
 */
const PIXELS_TOLERATED: Readonly<Record<string, number>> = {
  // The left corners of the search field and of the highlighted tile: 19 to 33 pixels seen.
  "icon-grid-searched": 48,
};

/**
 * Compares the view as it is drawn with its reference, exactly: the same size and every channel
 * of every pixel. Playwright's `toHaveScreenshot` waits for two captures that agree and, on a
 * failure, leaves the expected, actual and difference images; it does not count a pixel it takes
 * for anti-aliasing, whatever its threshold, so the decoded pixels are compared after it. A run
 * that updates the references rewrites the one of a view whose pixels differ and leaves the
 * others as they are. A view of `PIXELS_TOLERATED` may differ by its few pixels, in both
 * comparisons, and is then left as it is. Does nothing on a developer's machine, which draws
 * other pixels.
 */
export async function expectToMatchItsReference(shown: Locator, view: ViewName): Promise<void> {
  const use = referencesUse();
  if (use === ReferencesUse.None) {
    return;
  }
  const name = nameOfView(view);
  const file = join(REFERENCES_FOLDER, nameOfReference(view));
  if (use === ReferencesUse.Compare && !existsSync(file)) {
    await say(WHAT_TO_DO_WITHOUT_REFERENCE);
    throw new Error(`The view ${name} has no reference: ${nameOfReference(view)} does not exist.`);
  }
  try {
    await expect(shown).toHaveScreenshot(nameOfReference(view), {
      maxDiffPixels: PIXELS_TOLERATED[name] ?? 0,
    });
  } catch (error) {
    await sayWhatToDo();
    throw error;
  }
  const actual = await shown.screenshot({ animations: "disabled", caret: "hide", scale: "css" });
  const expected = await readFile(file);
  const difference = differenceBetween(decodePng(expected), decodePng(actual));
  if (difference.pixels <= (PIXELS_TOLERATED[name] ?? 0)) {
    return;
  }
  if (use === ReferencesUse.Update) {
    await writeFile(file, actual);
    return;
  }
  await keepImages(name, { expected, actual, diff: encodePng(difference.drawn) });
  await sayWhatToDo();
  throw new Error(
    `The view ${name} differs from its reference by ${difference.pixels} pixels of the kind the image comparison ignores: it takes them for anti-aliasing. The comparison is exact, every channel of every pixel.`,
  );
}
