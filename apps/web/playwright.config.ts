import { defineConfig } from "@playwright/test";

// The journeys, run by `pnpm check:e2e`: every `e2e/*.e2e.test.ts`, in Chromium without a window
// (its headless shell, the one browser to install), against the journeys' shell that
// e2e/testing/global-setup.ts builds and starts.
export default defineConfig({
  testDir: "e2e",
  testMatch: "*.e2e.test.ts",
  // What Playwright writes while a journey runs, beside the full output of the other checks.
  outputDir: "../../node_modules/.comptoir/playwright",
  globalSetup: "./e2e/testing/global-setup.ts",
  reporter: "@comptoir/browser-testing/quiet-reporter",
  // A journey marked `only` would hide the others: it fails the run instead.
  forbidOnly: true,
  // A journey on the example data starts a shell of its own after the loader has run, inside its
  // time: twice the default, so a loaded runner does not end it while it sets up.
  timeout: 60_000,
  projects: [{ name: "chromium", use: { browserName: "chromium", headless: true } }],
});
