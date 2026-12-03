import { fileURLToPath } from "node:url";
import { checkAndKeepScreenIn, type ScreenState } from "@comptoir/browser-testing";
import type { Page } from "@playwright/test";

/** Where the journeys write their screenshots; ignored by git, emptied when a run starts. */
export const SCREENSHOTS_FOLDER = fileURLToPath(new URL("../screenshots", import.meta.url));

/**
 * Checks the accessibility of the page as it is and keeps it as screenshots of the journeys, at
 * the widths of a computer and of a phone (see `checkAndKeepScreenIn`). Every journey keeps its
 * screens through this, so that none is kept unchecked and all are named the same way.
 */
export function checkAndKeepScreen(page: Page, shown: ScreenState): Promise<void> {
  return checkAndKeepScreenIn(SCREENSHOTS_FOLDER, page, shown);
}
