/**
 * The journeys runtime: the application built for the journeys (`vite build --mode journeys`) and
 * served by the journeys' shell, `comptoir-journeys`, which answers the commands of the core over
 * HTTP on the loopback (`src-tauri/src/journeys/`). Tauri's WebDriver does not reach a macOS
 * application, so the journeys open this page in a browser, after Ranch's `httpBackend.ts`.
 *
 * It installs a stand-in of the IPC of Tauri, `__TAURI_INTERNALS__`, whose `invoke` sends each
 * command to the shell that served the page, `POST /invoke/{command}` with the arguments as JSON.
 * The page then runs as in the desktop window: the screens call the generated commands as they do
 * there.
 */

/** The path under which the shell answers a command, followed by its name. */
export const INVOKE_PATH = "/invoke/";

/** The status of the shell's answer that carries the error of the operation, as JSON. */
const ANSWERED_ERROR_STATUS = 422;

/** The global the generated commands call, through `invoke` of `@tauri-apps/api`. */
const TAURI_GLOBAL = "__TAURI_INTERNALS__";

/** The `fetch` of the page, or the stand-in of a test. */
export type Fetch = (input: string, init: RequestInit) => Promise<Response>;

/**
 * The call of one command through the shell. It answers what the operation answered, and rejects
 * as Tauri's IPC does: with the error the operation answered, or with a bare text when the shell
 * ran no operation (a command it does not have, arguments it cannot read). The name of a command
 * is a name of Rust, written in the path as it is, and `invoke` of `@tauri-apps/api` gives an object
 * of arguments, empty for a command without any; the shell answers every value as JSON.
 */
function invokeThrough(fetchOf: Fetch) {
  return async (command: string, args: unknown): Promise<unknown> => {
    const response = await fetchOf(`${INVOKE_PATH}${command}`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(args),
    });
    const text = await response.text();
    if (response.ok) {
      const answer: unknown = JSON.parse(text);
      return answer;
    }
    if (response.status === ANSWERED_ERROR_STATUS) {
      const error: unknown = JSON.parse(text);
      return Promise.reject(error);
    }
    return Promise.reject(text);
  };
}

/**
 * Installs the stand-in of Tauri's IPC on the globals of the page, before the application reads
 * its runtime (`renderApplication`): each command goes to the shell that served the page.
 */
export function installJourneysRuntime(
  globals: object,
  fetchOf: Fetch = (input, init) => fetch(input, init),
): void {
  Object.defineProperty(globals, TAURI_GLOBAL, {
    value: { invoke: invokeThrough(fetchOf) },
    configurable: true,
  });
}
