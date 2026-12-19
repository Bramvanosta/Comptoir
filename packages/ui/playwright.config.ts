import process from "node:process";
import { defineConfig } from "@playwright/test";
import { REFERENCES_FOLDER, ReferencesUse, referencesUse } from "./component-references.ts";

const USE = referencesUse();

// What a run leaves beside the full output of the other checks, which scripts/check-component.sh
// copies out of its container when a test failed: the images of each difference (expected,
// actual, difference) under `results`, and Playwright's report of the run under `report`.
const LEFT_FOLDER = "../../node_modules/.comptoir/component";

// The component tests, run by `pnpm check:component` in its container and by
// `pnpm component:native` on a developer's machine: every `src/**/*.component.test.ts`, in
// Chromium without a window (its headless shell, the browser of the journeys), against the built
// gallery, which src/harness/testing/gallery.ts serves.
export default defineConfig({
  testDir: "src",
  testMatch: "**/*.component.test.ts",
  outputDir: `${LEFT_FOLDER}/results`,
  globalSetup: "./src/harness/testing/global-setup.ts",
  // The report is written by the runs of the container alone, for whoever reads a failure of CI.
  reporter: [
    ["@comptoir/browser-testing/quiet-reporter"],
    // Fails a full run that opened every view but one (see the file).
    ["./src/harness/testing/visited-views.ts"],
    // How long the run took and its slowest tests, which CI prints (see the file).
    ["@comptoir/browser-testing/durations-reporter"],
    ...(USE === ReferencesUse.None
      ? []
      : [["html", { outputFolder: `${LEFT_FOLDER}/report`, open: "never" }] as const]),
  ],
  // Each test opens its own page and shares nothing: the tests of one file run at the same time
  // too, which is what keeps a run under emulation short.
  fullyParallel: true,
  // In CI, a worker per processor of the container: the tests are what the job waits on, and
  // Playwright's default, half the processors, left two of a runner's four idle. A developer's
  // machine keeps the default, its container running under emulation beside other work.
  ...(process.env.CI ? { workers: "100%" } : {}),
  // A test marked `only` would hide the others: it fails the run instead.
  forbidOnly: true,
  // One file per view, named by the test alone: one platform renders every reference, so the
  // name carries neither a platform nor a project.
  snapshotPathTemplate: `${REFERENCES_FOLDER}/{arg}{ext}`,
  // A reference is written by `pnpm component:update` and by nothing else: a run that compares
  // fails on a missing one, and an update leaves a reference that still matches as it is.
  updateSnapshots: USE === ReferencesUse.Update ? "changed" : "none",
  expect: {
    toHaveScreenshot: {
      animations: "disabled",
      caret: "hide",
      // No tolerance, though Playwright still leaves out a pixel it takes for anti-aliasing:
      // src/harness/testing/reference.ts compares the decoded pixels after it.
      threshold: 0,
      maxDiffPixels: 0,
    },
  },
  projects: [
    {
      name: "chromium",
      use: { browserName: "chromium", headless: true, colorScheme: "light", locale: "fr-FR" },
    },
  ],
});
