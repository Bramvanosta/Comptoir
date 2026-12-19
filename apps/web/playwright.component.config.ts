import { defineConfig } from "@playwright/test";

// What a run leaves beside the full output of the other checks, which scripts/check-component.sh
// copies out of its container when a test failed, beside what the tests of the components leave.
const LEFT_FOLDER = "../../node_modules/.comptoir/component/screens";

// The component tests of the screens, run by `pnpm check:component` in its container and by
// `pnpm component:native` on a developer's machine, after those of the components: every
// `src/**/*.component.test.ts`, in Chromium without a window, against the built stage, which
// src/testing/stage.ts serves. A screen has no reference: its tests compare no screenshot, in the
// container or outside, and keep the ones they take under `component-screenshots`.
export default defineConfig({
  testDir: "src",
  testMatch: "**/*.component.test.ts",
  outputDir: `${LEFT_FOLDER}/results`,
  globalSetup: "./src/testing/empty-screenshots.ts",
  reporter: [
    ["@comptoir/browser-testing/quiet-reporter"],
    // How long the run took and its slowest tests, which CI prints (see the file).
    ["@comptoir/browser-testing/durations-reporter"],
  ],
  // Each test opens its own page and shares nothing.
  fullyParallel: true,
  // A test marked `only` would hide the others: it fails the run instead.
  forbidOnly: true,
  projects: [
    {
      name: "chromium",
      use: { browserName: "chromium", headless: true, colorScheme: "light", locale: "fr-FR" },
    },
  ],
});
