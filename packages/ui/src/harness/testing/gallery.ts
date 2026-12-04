import { fileURLToPath } from "node:url";
import {
  brokenAccessibilityRules,
  failOnPolicyViolations,
  recordsPolicyViolations,
  testOfABuiltPage,
  waitForFonts,
} from "@comptoir/browser-testing";
import type { Locator, Page } from "@playwright/test";
import {
  nameOfView,
  THEME_PARAMETER,
  Theme,
  VIEW_ATTRIBUTE,
  VIEW_PARAMETER,
  type ViewName,
} from "../../../gallery/view.ts";
import { VIEWS } from "../../../gallery/views.tsx";
import { recordVisit } from "./visited-views.ts";

const VITE_CONFIGURATION = fileURLToPath(new URL("../../../vite.config.ts", import.meta.url));

// Where the gallery is served for the tests of this process is known here alone, so that a test
// opens a view through `openView` and is checked.
const { test, addressOfThePage } = testOfABuiltPage(VITE_CONFIGURATION);

/**
 * The `test` of every component test: it serves the built gallery, the files
 * `pnpm check:component` has just built, under the policy of the page of the product, and its
 * page records what the browser refuses under that policy (see `testOfABuiltPage`).
 */
export { test };

function addressOfView(name: string, theme: Theme): string {
  const address = new URL(addressOfThePage());
  address.searchParams.set(VIEW_PARAMETER, name);
  if (theme !== Theme.Light) {
    address.searchParams.set(THEME_PARAMETER, theme);
  }
  return address.href;
}

/** The number of letters to add, remove or replace to make one name of the other. */
function distanceBetween(one: string, other: string): number {
  let row = Array.from({ length: other.length + 1 }, (_, column) => column);
  for (const [index, letter] of [...one].entries()) {
    const next = [index + 1];
    for (const [column, otherLetter] of [...other].entries()) {
      const replaced = (row[column] ?? 0) + (letter === otherLetter ? 0 : 1);
      next.push(Math.min(replaced, (row[column + 1] ?? 0) + 1, (next[column] ?? 0) + 1));
    }
    row = next;
  }
  return row[other.length] ?? 0;
}

const NEAREST_NAMES_SHOWN = 3;

/** Throws for a name no view of the gallery has, with the nearest names: a typo is seen at once. */
function requireViewOfTheGallery(name: string): void {
  const names = VIEWS.map(nameOfView);
  if (names.includes(name)) {
    return;
  }
  const nearest = names
    .map((known) => ({ known, distance: distanceBetween(name, known) }))
    .sort((one, other) => one.distance - other.distance)
    .slice(0, NEAREST_NAMES_SHOWN)
    .map(({ known }) => known);
  throw new Error(`The gallery has no view ${name}. The nearest: ${nearest.join(", ")}.`);
}

/**
 * Fails when the page, as it is, was refused something by its policy or breaks an accessibility
 * rule: with the directive and the blocked source, or with each rule, what it asks and each
 * element that breaks it. For a view an interaction has changed since it was opened: what it
 * shows then (an open list, a message) is a render of its own.
 */
export async function checkView(page: Page, view: ViewName): Promise<void> {
  const name = nameOfView(view);
  failOnPolicyViolations(page, `The view ${name}`);
  const broken = await brokenAccessibilityRules(page);
  if (broken.length > 0) {
    throw new Error([`The view ${name} breaks accessibility rules.`, ...broken].join("\n"));
  }
}

/**
 * Opens a view of the gallery and gives its element, which holds the view and nothing else, once
 * its fonts are loaded and the page is checked (see `checkView`). The only way a component test
 * opens a view: its address is known here alone, so that nothing is rendered unchecked. Throws for
 * a page that is not the one of the `test` of this file, and, before it goes anywhere, for a view
 * the gallery does not have.
 */
export async function openView(page: Page, view: ViewName): Promise<Locator> {
  if (!recordsPolicyViolations(page)) {
    throw new Error(
      "A component test takes `test` from src/harness/testing/gallery.ts, whose page records what its policy refuses.",
    );
  }
  const name = nameOfView(view);
  requireViewOfTheGallery(name);
  recordVisit(name);
  await page.goto(addressOfView(name, view.theme ?? Theme.Light));
  const shown = page.locator(`[${VIEW_ATTRIBUTE}="${name}"]`);
  await shown.waitFor({ state: "attached" });
  await waitForFonts(page);
  await checkView(page, view);
  return shown;
}
