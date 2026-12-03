import { invoke } from "@tauri-apps/api/core";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  CoreFailure,
  desktopApi,
  NOT_ANSWERED,
  NOT_ANSWERED_MESSAGE,
} from "../api/desktop-client.ts";
import { type Fetch, installJourneysRuntime } from "./journeys-runtime.ts";

// Examples: the shell is a stand-in of `fetch` that answers as `comptoir-journeys` does.
const ABOUT = { version: "0.0.0", station: "01936f3e-8a4b-7c2d-9e1f-0a1b2c3d4e5f" };
const FAILURE_OF_THE_DATABASE = { kind: "database", message: "An example of a message." } as const;
const EXAMPLE_ARGUMENTS = { name: "Tartelette citron", portions: 8 };

/** A call the page made to the shell: the path and what it sent. */
type Sent = { readonly path: string; readonly method: string | undefined; readonly body: unknown };

/** A page whose globals the journeys runtime is installed on, the shell answering `answer`. */
function pageAnswered(answer: () => Response): Sent[] {
  const sent: Sent[] = [];
  const page = {};
  vi.stubGlobal("window", page);
  const shell: Fetch = (path, init) => {
    sent.push({
      path,
      method: init.method,
      body: typeof init.body === "string" ? JSON.parse(init.body) : init.body,
    });
    return Promise.resolve(answer());
  };
  installJourneysRuntime(page, shell);
  return sent;
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("the journeys runtime", () => {
  it("CPT-05.7 AC4: a command a screen calls reaches the shell's address and answers what the shell answered", async () => {
    const sent = pageAnswered(() => Response.json(ABOUT));

    const about = await desktopApi.about();

    expect(about).toEqual(ABOUT);
    expect(sent).toEqual([{ path: "/invoke/about", method: "POST", body: {} }]);
  });

  it("CPT-05.7 AC4: a command reaches the shell with its arguments", async () => {
    const sent = pageAnswered(() => Response.json(null));

    await invoke("an_example", EXAMPLE_ARGUMENTS);

    expect(sent).toEqual([{ path: "/invoke/an_example", method: "POST", body: EXAMPLE_ARGUMENTS }]);
  });

  it("CPT-05.7 AC4: the error an operation answered is the typed error of the command", async () => {
    pageAnswered(() => Response.json(FAILURE_OF_THE_DATABASE, { status: 422 }));

    await expect(desktopApi.about()).rejects.toStrictEqual(
      new CoreFailure(FAILURE_OF_THE_DATABASE),
    );
  });

  it("CPT-05.7 AC4: a command the shell does not have is a call not answered, as Tauri refuses it", async () => {
    pageAnswered(() => new Response("command about not found", { status: 404 }));

    await expect(desktopApi.about()).rejects.toStrictEqual(
      new CoreFailure({ kind: NOT_ANSWERED, message: NOT_ANSWERED_MESSAGE }),
    );
  });
});
