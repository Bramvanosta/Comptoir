import { tmpdir } from "node:os";
import { test as base } from "@playwright/test";
import { BUILT_VARIABLES, setUpValue } from "./application.ts";
import { type Connector, connectTheAssistant } from "./connector.ts";
import { startTheShell } from "./global-setup.ts";

/** The today of the example data set (`src-tauri/crates/example-data`), the day of its mockups. */
const TODAY_OF_THE_SET = "2026-11-30";

/** A station holding the example data, served by a shell of the journey's own. */
export type ExampleStation = {
  /** The address of a path of the application on this station. */
  readonly address: (path?: string) => string;
  /** The folder of its SQLite. */
  readonly dataFolder: string;
  /** The day its clock started on, `YYYY-MM-DD`. */
  readonly day: string;
};

/**
 * The options of `load-example-data` for a station holding the set with its forecast or without it,
 * its venue as the set gives it, subject to VAT, or made not subject to VAT (CPT-27.20).
 */
export function loaderOptions(forecast: boolean, vat: boolean): readonly string[] {
  return [...(forecast ? [] : ["--without-forecast"]), ...(vat ? [] : ["--without-vat"])];
}

/**
 * The journeys that read the example data: each gets a station of its own, so that what one
 * writes never reaches another, nor the empty station of the other journeys. Its shell is started
 * as the setup starts its own, in a data folder of the system's temporary folder, after
 * `load-example-data` has written the set into it, with the clock on the set's today, or on the
 * day a journey asks (`test.use({ exampleDay })`, `YYYY-MM-DD`); it is stopped and its folder
 * removed when the journey ends, whether it passed or failed. The set holds its forecast and its
 * venue is subject to VAT, unless a journey asks otherwise (`test.use({ exampleForecast: false })`,
 * `test.use({ exampleVat: false })`, CPT-27.20).
 *
 * A journey of the assistant takes `assistant` as well: the connector, the development build of
 * `comptoir-mcp`, started on the station's data folder at noon of its day as the client
 * "Assistant exemple" (CPT-16.14), another process on the same database, as the assistant's client
 * starts it beside the application. Its session is closed when the journey ends, before the
 * station stops.
 */
export const test = base.extend<{
  exampleDay: string;
  exampleForecast: boolean;
  exampleVat: boolean;
  exampleStation: ExampleStation;
  assistant: Connector;
}>({
  exampleDay: [TODAY_OF_THE_SET, { option: true }],
  exampleForecast: [true, { option: true }],
  exampleVat: [true, { option: true }],
  exampleStation: async ({ exampleDay, exampleForecast, exampleVat }, use) => {
    const shell = await startTheShell(
      setUpValue(BUILT_VARIABLES.shell),
      setUpValue(BUILT_VARIABLES.webFolder),
      tmpdir(),
      {
        loader: setUpValue(BUILT_VARIABLES.loader),
        day: exampleDay,
        options: loaderOptions(exampleForecast, exampleVat),
      },
    );
    try {
      await use({
        address: (path = "/") => new URL(path, shell.address).href,
        dataFolder: shell.dataFolder,
        day: exampleDay,
      });
    } finally {
      await shell.stop();
    }
  },
  assistant: async ({ exampleStation }, use) => {
    const connector = await connectTheAssistant(
      setUpValue(BUILT_VARIABLES.connector),
      exampleStation.dataFolder,
      exampleStation.day,
    );
    try {
      await use(connector);
    } finally {
      await connector.close();
    }
  },
});

export { expect } from "@playwright/test";
