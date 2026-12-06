import { tmpdir } from "node:os";
import { test as base } from "@playwright/test";
import { BUILT_VARIABLES, setUpValue } from "./application.ts";
import { startTheShell } from "./global-setup.ts";

/** The today of the example data set (`src-tauri/crates/example-data`), the day of its mockups. */
const TODAY_OF_THE_SET = "2026-11-30";

/** A station holding the example data, served by a shell of the journey's own. */
export type ExampleStation = {
  /** The address of a path of the application on this station. */
  readonly address: (path?: string) => string;
};

/**
 * The journeys that read the example data: each gets a station of its own, so that what one
 * writes never reaches another, nor the empty station of the other journeys. Its shell is started
 * as the setup starts its own, in a data folder of the system's temporary folder, after
 * `load-example-data` has written the set into it, with the clock on the set's today, or on the
 * day a journey asks (`test.use({ exampleDay })`, `YYYY-MM-DD`); it is stopped and its folder
 * removed when the journey ends, whether it passed or failed.
 */
export const test = base.extend<{ exampleDay: string; exampleStation: ExampleStation }>({
  exampleDay: [TODAY_OF_THE_SET, { option: true }],
  exampleStation: async ({ exampleDay }, use) => {
    const shell = await startTheShell(
      setUpValue(BUILT_VARIABLES.shell),
      setUpValue(BUILT_VARIABLES.webFolder),
      tmpdir(),
      { loader: setUpValue(BUILT_VARIABLES.loader), day: exampleDay },
    );
    try {
      await use({ address: (path = "/") => new URL(path, shell.address).href });
    } finally {
      await shell.stop();
    }
  },
});

export { expect } from "@playwright/test";
