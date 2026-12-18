import process from "node:process";

/** The variable the setup of the journeys leaves the address of the server it started in. */
export const APPLICATION_ADDRESS_VARIABLE = "COMPTOIR_E2E_APPLICATION_ADDRESS";

/**
 * The variables the setup of the journeys leaves what it built in, for a journey that starts a
 * shell of its own on the example data (`example-data.ts`): the shell, the loader of the example
 * data, the web application for the journeys and the connector the assistant's journeys drive.
 */
export const BUILT_VARIABLES = {
  shell: "COMPTOIR_E2E_SHELL",
  connector: "COMPTOIR_E2E_CONNECTOR",
  loader: "COMPTOIR_E2E_LOADER",
  webFolder: "COMPTOIR_E2E_WEB_FOLDER",
} as const;

const THROUGH_THE_SETUP = "The journeys run through `pnpm check:e2e`, which starts the server.";

/** The value the setup of the journeys left in a variable. */
export function setUpValue(variable: string): string {
  const value = process.env[variable];
  if (value === undefined) {
    throw new Error(THROUGH_THE_SETUP);
  }
  return value;
}

/**
 * The address of a path of the application under test, to open in a journey. Read when the
 * journey runs: the setup starts the server after Playwright has read its configuration.
 */
export function applicationAddress(path = "/"): string {
  return new URL(path, setUpValue(APPLICATION_ADDRESS_VARIABLE)).href;
}
