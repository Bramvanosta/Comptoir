import { rm } from "node:fs/promises";
import { SCREENSHOTS_FOLDER } from "./stage.ts";

/** Run once by Playwright before the component tests of the screens: a run keeps its own screenshots alone. */
export default async function emptyScreenshots(): Promise<void> {
  await rm(SCREENSHOTS_FOLDER, { recursive: true, force: true });
}
