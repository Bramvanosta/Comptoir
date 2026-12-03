import { defineConfig } from "vitest/config";

// The unit run reads time in UTC whatever the machine, as CI does: a time zone a test forgets to
// give falls back to UTC, not to the zone of the example venue, which a developer may live in.
// Set before the workers start, which inherit it.
process.env.TZ = "UTC";

export default defineConfig({
  test: {
    // One run from the root over every package, so a failing test is printed with its path from
    // the root of the repository. The tests of the setup of the journeys run here too: they start
    // the journeys' shell, which needs no browser.
    include: ["{apps,packages}/*/src/**/*.test.{ts,tsx}", "apps/web/e2e/testing/*.test.ts"],
    // The component tests need a browser: `pnpm check:component` runs them with Playwright.
    exclude: ["**/node_modules/**", "**/*.component.test.{ts,tsx}"],
    // A package may hold no test yet: an empty run passes.
    passWithNoTests: true,
    // The checks of the tooling build git repositories and run tsc, ESLint, Biome or PostCSS in a
    // test: seconds each, more on a machine building several worktrees at once, where the default
    // of 5 s failed them while they passed.
    testTimeout: 30_000,
    // The type tests of the web application, its `*.test-d.ts`, run through the type checker with
    // its configuration: their assertions hold at compile time and never run. Another package's
    // type tests would need a configuration of their own. The
    // assertions of the stage (`apps/web/src/testing/`) are lines under `@ts-expect-error`, not a
    // suite: `pnpm check:types` reads them.
    typecheck: {
      enabled: true,
      include: ["apps/web/src/**/*.test-d.ts"],
      exclude: ["apps/web/src/testing/**"],
      tsconfig: "apps/web/tsconfig.json",
    },
  },
});
