import { afterEach, describe, expect, it, vi } from "vitest";
import type { ErrorDto } from "./bindings.ts";
import {
  answerOrError,
  CoreFailure,
  desktopApi,
  NOT_ANSWERED,
  NOT_ANSWERED_MESSAGE,
  refusedArgument,
} from "./desktop-client.ts";

// Examples: the commands generated from the core call `invoke` of @tauri-apps/api, which calls the
// IPC of the window, `window.__TAURI_INTERNALS__.invoke`. The stand-in answers in its place.
const ABOUT = { version: "0.0.0", station: "01936f3e-8a4b-7c2d-9e1f-0a1b2c3d4e5f" };
const FAILURE_OF_THE_DATABASE = { kind: "database", message: "An example of a message." } as const;
const SUPPLIER = "00000000-0000-4000-8000-0000000007f1";
const SUPPLIER_IN_USE: ErrorDto = {
  kind: "supplier_in_use",
  message: "An example of a message.",
  data: {
    offers: [
      {
        offerId: "00000000-0000-4000-8000-0000000007b1",
        articleId: "00000000-0000-4000-8000-0000000007a1",
        articleName: "Farine exemple",
        pack: "sac, 25 kg",
        packSize: { value: { numerator: "25", denominator: "1" }, unit: "kilogram" },
        packName: "sac",
        packShown: "sac de 25 kg",
      },
    ],
    offersShown: "1 offre",
    removalShown: "Supprime-la d'abord depuis la page de son article",
  },
};
const NOT_ANSWERED_FAILURE = new CoreFailure({ kind: NOT_ANSWERED, message: NOT_ANSWERED_MESSAGE });
const REFUSED_BY_TAURI = "Command about not allowed by ACL";
const MESSAGE_OF_JAVASCRIPT = "An example of an error of JavaScript.";

/** A call the window made to the IPC: the name of the command and its arguments. */
type Called = { readonly command: string; readonly args: unknown };

/** The IPC of a window whose every call is answered by `answer`, and the calls it was given. */
function ipcAnswering(answer: () => Promise<unknown>): Called[] {
  const called: Called[] = [];
  vi.stubGlobal("window", {
    __TAURI_INTERNALS__: {
      invoke: (command: string, args: unknown) => {
        called.push({ command, args });
        return answer();
      },
    },
  });
  return called;
}

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("the calls of the desktop runtime", () => {
  it("answers what the command answered, typed by the generated bindings", async () => {
    const called = ipcAnswering(async () => ABOUT);

    const about = await desktopApi.about();

    expect(about).toEqual(ABOUT);
    expect(called.map(({ command }) => command)).toEqual(["about"]);
  });

  it("CPT-18.3 AC3: rejects a failure of the core as one typed error with its kind and its message", async () => {
    ipcAnswering(() => Promise.reject(FAILURE_OF_THE_DATABASE));

    await expect(desktopApi.about()).rejects.toStrictEqual(
      new CoreFailure(FAILURE_OF_THE_DATABASE),
    );
  });

  it("CPT-18.3 AC3: rejects a call Tauri refused with a bare text as a typed error not answered, without that text", async () => {
    ipcAnswering(() => Promise.reject(REFUSED_BY_TAURI));

    await expect(desktopApi.about()).rejects.toStrictEqual(NOT_ANSWERED_FAILURE);
  });

  it("CPT-18.3 AC3: rejects a call made where there is no core as a typed error not answered, without the error of JavaScript", async () => {
    await expect(desktopApi.about()).rejects.toStrictEqual(NOT_ANSWERED_FAILURE);
  });

  it("CPT-18.3 AC3: rejects an error of JavaScript met during the call as a typed error not answered, without its message", async () => {
    ipcAnswering(() => Promise.reject(new TypeError(MESSAGE_OF_JAVASCRIPT)));

    await expect(desktopApi.about()).rejects.toStrictEqual(NOT_ANSWERED_FAILURE);
  });

  it("CPT-06.18: rejects a refusal of the core with the data of its kind, the offers of a supplier in use", async () => {
    const called = ipcAnswering(() => Promise.reject(SUPPLIER_IN_USE));

    await expect(desktopApi.deleteSupplier(SUPPLIER)).rejects.toStrictEqual(
      new CoreFailure(SUPPLIER_IN_USE),
    );
    expect(called).toEqual([{ command: "delete_supplier", args: { id: SUPPLIER } }]);
  });

  it("CPT-06.18: rejects an error of a kind the core does not answer as a typed error not answered", async () => {
    ipcAnswering(() => Promise.reject({ kind: "network", message: "An example of a message." }));

    await expect(desktopApi.about()).rejects.toStrictEqual(NOT_ANSWERED_FAILURE);
  });
});

describe("what the core answered a call, or its error", () => {
  it("CPT-06.18: is what the call answered", async () => {
    ipcAnswering(async () => ABOUT);

    await expect(answerOrError(desktopApi.about())).resolves.toStrictEqual({ data: ABOUT });
  });

  it("CPT-06.18: is the error the core answered, with the data of its kind", async () => {
    ipcAnswering(() => Promise.reject(SUPPLIER_IN_USE));

    await expect(answerOrError(desktopApi.deleteSupplier(SUPPLIER))).resolves.toStrictEqual({
      error: SUPPLIER_IN_USE,
    });
  });

  it("CPT-06.18: rejects as the call did when the core did not answer it", async () => {
    ipcAnswering(() => Promise.reject(REFUSED_BY_TAURI));

    await expect(answerOrError(desktopApi.about())).rejects.toStrictEqual(NOT_ANSWERED_FAILURE);
  });
});

describe("the argument a refusal of the arguments is about", () => {
  it("CPT-06.19: is the field the refusal names, or the argument a part of it belongs to", () => {
    expect(refusedArgument({ field: "amount" })).toBe("amount");
    expect(refusedArgument({ field: "amount.numerator" })).toBe("amount");
    expect(refusedArgument({ field: "pieceWeight.value.denominator" })).toBe("pieceWeight");
  });
});
