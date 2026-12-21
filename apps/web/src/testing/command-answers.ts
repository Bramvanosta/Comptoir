import { isDeepStrictEqual } from "node:util";
import type { Page } from "@playwright/test";
import type { InvokeOptions } from "@tauri-apps/api/core";
import { commands } from "../api/bindings.ts";

type Commands = typeof commands;

/** A command of the core, by its name in the generated bindings (`about`). */
export type CommandName = keyof Commands;

/** A name of the bindings as the core writes it: `listOffersOfArticle` is `list_offers_of_article`. */
type InTheCore<Name extends string> = Name extends `${infer First}${infer Rest}`
  ? `${First extends Lowercase<First> ? First : `_${Lowercase<First>}`}${InTheCore<Rest>}`
  : "";

/** A command of the core, by its name in the core, as the window calls it (`list_offers_of_article`). */
export type CoreCommandName = InTheCore<CommandName>;

/** The names of the commands in the core, written from those of the bindings as `InTheCore` writes them. */
const CORE_COMMAND_NAMES: readonly string[] = Object.keys(commands).map((name) =>
  name.replace(/[A-Z]/gu, (letter) => `_${letter.toLowerCase()}`),
);

/** Whether a command the window called is one of the core. */
function isACoreCommand(command: string): command is CoreCommandName {
  return CORE_COMMAND_NAMES.includes(command);
}

type OutcomeOf<Name extends CommandName> = Awaited<ReturnType<Commands[Name]>>;

/** What a command answers when it succeeds, as the bindings type it. */
export type AnswerOf<Name extends CommandName> = Extract<OutcomeOf<Name>, { status: "ok" }>["data"];

/** The refusal a command answers when it fails, as the bindings type it: its kind and its message. */
export type RefusalOf<Name extends CommandName> = Extract<
  OutcomeOf<Name>,
  { status: "error" }
>["error"];

/** The arguments of a command, as its function in the bindings takes them, without its options. */
export type ArgumentsOf<Name extends CommandName> =
  Required<Parameters<Commands[Name]>> extends [...infer Given, InvokeOptions] ? Given : never;

/**
 * A call of a command, by its name in the bindings and the arguments the screen calls it with:
 * only a call with these arguments is answered. A name or arguments the bindings do not describe
 * fail the type check.
 */
export type CommandCall<Name extends CommandName> = {
  readonly command: Name;
  readonly arguments: ArgumentsOf<Name>;
};

/** An answer to a call of a command, of the shape the bindings give its success. */
export type CommandAnswer<Name extends CommandName> = CommandCall<Name> & {
  readonly answer: AnswerOf<Name>;
};

/** A refusal of a call of a command, of the shape the bindings give its failure. */
export type CommandRefusal<Name extends CommandName> = CommandCall<Name> & {
  readonly refusal: RefusalOf<Name>;
};

/**
 * `unknown` for one name, `never` for a union of names: an answer is to one command, so that the
 * arguments and the answer of one command are never given to another.
 */
type SingleName<Name, All = Name> = Name extends unknown
  ? [All] extends [Name]
    ? unknown
    : never
  : never;

/** What the stage hands back to the stand-in of `invoke` for one call, as the IPC carries it. */
type HandedBack = (
  | { readonly answer: unknown }
  | { readonly refusal: unknown }
  | { readonly notAnswered: string }
) & {
  /** What names the answer that was held, which the page keeps once handed back. */
  readonly held?: string;
};

declare global {
  interface Window {
    /** Given by the stage to each page before it loads: hands a call of a command to its test. */
    comptoirStageInvoke?: (command: string, args: unknown) => Promise<HandedBack>;
    /**
     * How many calls of each command, by its name in the core, the page has had handed back,
     * whatever the test gave. Kept in the page, so a reload starts it again from nothing.
     */
    comptoirStageHandedBack?: Record<string, number>;
    /** The held answers the page has had handed back, by what names them. */
    comptoirStageHeldHandedBack?: string[];
  }
}

/**
 * A call as the window makes it to Tauri's IPC: the name of the command in the core and its
 * arguments, as the IPC carries them.
 */
type Invocation = { readonly command: string; readonly args: unknown };

/**
 * An answer a test gave: the call it answers, whatever its arguments for an answer to every call,
 * and what it hands back to each such call.
 */
type Given = {
  readonly invocation: Invocation;
  readonly isForEveryCall?: true;
  /** Hands back the answer to a call, given its arguments as the IPC carries them. */
  readonly handBack: (args: unknown) => Promise<HandedBack>;
};

const THE_IPC = "__TAURI_INTERNALS__";

/**
 * The arguments of a call as the IPC carries them, through JSON: two calls then compare by their
 * structure, whatever the order of their keys.
 */
function wireOf(args: unknown): unknown {
  return JSON.parse(JSON.stringify(args ?? {}));
}

/**
 * The call a command of the bindings makes to the IPC with these arguments: its function is run
 * against a stand-in of the IPC that keeps the call and answers nothing, so that the name of the
 * command in the core and the shape of its arguments are those the bindings write, never a rule of
 * this file.
 */
function invocationOf<Name extends CommandName>(call: CommandCall<Name>): Invocation {
  let invoked: Invocation | undefined;
  const ipc = {
    [THE_IPC]: {
      invoke: (command: string, args: unknown) => {
        invoked = { command, args: wireOf(args) };
        return new Promise<never>(() => undefined);
      },
    },
  };
  const before = Object.getOwnPropertyDescriptor(globalThis, "window");
  // The process of the tests has no window: the function of the bindings reads the IPC from it.
  Object.defineProperty(globalThis, "window", { value: ipc, configurable: true });
  try {
    void Reflect.apply(commands[call.command], commands, call.arguments);
  } finally {
    if (before === undefined) {
      Reflect.deleteProperty(globalThis, "window");
    } else {
      Object.defineProperty(globalThis, "window", before);
    }
  }
  if (invoked === undefined) {
    throw new Error(`The command ${call.command} of the bindings made no call to the IPC.`);
  }
  return invoked;
}

/** The answers each page was given, in the order given: the last one that matches a call answers it. */
const answersOf = new WeakMap<Page, Given[]>();
/** The commands each page called, by their name in the core, in the order called. */
const callsOf = new WeakMap<Page, CoreCommandName[]>();

/**
 * Keeps the commands of a page for the answers of this file, from now on: the stand-in of `invoke`
 * of the stage hands each call to the test, a call none of the answers matches is
 * refused as Tauri refuses a command it does not know, and told to `onUnanswered` with the name of
 * the command and its arguments. Called once per page, by the stage, before the page loads.
 */
export async function keepTheCommandsForTypedAnswers(
  page: Page,
  onUnanswered: (call: string) => void,
): Promise<void> {
  const given: Given[] = [];
  const calls: CoreCommandName[] = [];
  answersOf.set(page, given);
  callsOf.set(page, calls);
  await page.exposeFunction(
    "comptoirStageInvoke",
    (command: string, args: unknown): Promise<HandedBack> => {
      if (isACoreCommand(command)) {
        calls.push(command);
      }
      const called = { command, args: wireOf(args) };
      const answering = given.findLast(
        ({ invocation, isForEveryCall }) =>
          invocation.command === called.command &&
          (isForEveryCall === true || isDeepStrictEqual(invocation.args, called.args)),
      );
      if (answering === undefined) {
        const written = JSON.stringify(called.args);
        const call = written === "{}" ? command : `${command} ${written}`;
        onUnanswered(call);
        return Promise.resolve({
          notAnswered: `The test gave no answer to the command of the core ${call}.`,
        });
      }
      return answering.handBack(called.args);
    },
  );
}

/**
 * The stand-in of Tauri's IPC on the stage, run in the page before its own scripts
 * as Tauri's own script is in its webview: `invoke` hands each call to the test and answers what
 * the test gave, rejects with the refusal it gave, or rejects with a bare text, as Tauri does for a
 * command it refuses, when the test gave nothing.
 */
export async function standInForTheIpc(page: Page): Promise<void> {
  await page.addInitScript((ipc) => {
    Object.defineProperty(window, ipc, {
      value: {
        // The window and the webview the page is in, as Tauri's own script names them: the
        // window's own API reads them.
        metadata: {
          currentWindow: { label: "stage" },
          currentWebview: { windowLabel: "stage", label: "stage" },
        },
        invoke: async (command: string, args: unknown) => {
          const handOver = window.comptoirStageInvoke;
          if (handOver === undefined) {
            throw new Error("The page is not the one of the stage: no test answers its commands.");
          }
          const handedBack = await handOver(command, args);
          const counts = window.comptoirStageHandedBack ?? {};
          counts[command] = (counts[command] ?? 0) + 1;
          window.comptoirStageHandedBack = counts;
          if (handedBack.held !== undefined) {
            window.comptoirStageHeldHandedBack = [
              ...(window.comptoirStageHeldHandedBack ?? []),
              handedBack.held,
            ];
          }
          if ("answer" in handedBack) {
            return handedBack.answer;
          }
          // What the IPC rejects with is no error of JavaScript: the refusal of the core, or a
          // text.
          return Promise.reject(
            "refusal" in handedBack ? handedBack.refusal : handedBack.notAnswered,
          );
        },
      },
    });
  }, THE_IPC);
}

/**
 * The commands the page called, by their name in the core, in the order it called them: for a
 * screen that sends its changes one after the other.
 */
export function commandsCalledBy(page: Page): readonly CoreCommandName[] {
  return [...(callsOf.get(page) ?? [])];
}

/**
 * How many calls of this command, by its name in the core, the page has had handed back since it
 * last loaded, whatever the test gave: what follows in the page once it reads an answer has run by
 * the next frame.
 */
export function callsHandedBackTo(page: Page, command: CoreCommandName): Promise<number> {
  return page.evaluate((called) => window.comptoirStageHandedBack?.[called] ?? 0, command);
}

/** How many answers were held, each named by its number. */
let heldAnswers = 0;

/** Gives the page an answer to the calls of a command, from now on; returns the arguments of each call it answered. */
function give<Name extends CommandName>(
  page: Page,
  call: CommandCall<Name>,
  handBack: () => Promise<HandedBack>,
): readonly ArgumentsOf<Name>[] {
  const given = answersOf.get(page);
  if (given === undefined) {
    throw new Error(
      "A component test of a screen takes `test` from src/testing/stage.ts, whose page keeps the commands for the typed answers.",
    );
  }
  const received: ArgumentsOf<Name>[] = [];
  given.push({
    invocation: invocationOf(call),
    handBack: () => {
      received.push(call.arguments);
      return handBack();
    },
  });
  return received;
}

/**
 * Answers every call of a command with nothing, or with the answer given, from now on, whatever
 * its arguments: for the stage, which answers `enable_menu_items` to every screen since it shows
 * no menu bar, a test answering a call of its own after it. The command is named as the core
 * names it.
 */
export function answerEveryCall(
  page: Page,
  command: CoreCommandName,
  answer: unknown = null,
): void {
  const given = answersOf.get(page);
  if (given === undefined) {
    throw new Error(
      "A component test of a screen takes `test` from src/testing/stage.ts, whose page keeps the commands for the typed answers.",
    );
  }
  given.push({
    invocation: { command, args: {} },
    isForEveryCall: true,
    handBack: () => Promise.resolve({ answer }),
  });
}

/**
 * Answers every call of a command with the answer given, whatever its arguments, unless an answer
 * given before or after it matches the call: the answer a screen gets when its test cares for
 * none, as the offers of each line of a recipe, read once the line shows. The command is named as
 * the core names it.
 */
export function answerEveryCallUnlessAnswered(
  page: Page,
  command: CoreCommandName,
  answer: unknown,
): void {
  const given = answersOf.get(page);
  if (given === undefined) {
    throw new Error(
      "A component test of a screen takes `test` from src/testing/stage.ts, whose page keeps the commands for the typed answers.",
    );
  }
  given.unshift({
    invocation: { command, args: {} },
    isForEveryCall: true,
    handBack: () => Promise.resolve({ answer }),
  });
}

/** The commands of Tauri's own window that a page calls, by their name on the IPC. */
export const WindowCommand = {
  /** `setSize` of the window the page is in. */
  SetSize: "plugin:window|set_size",
} as const;

export type WindowCommand = (typeof WindowCommand)[keyof typeof WindowCommand];

/**
 * Answers every call of a command of Tauri's own window with nothing, from now on, whatever its
 * arguments; returns the arguments of each call answered, as the IPC carries them.
 */
export function answerTheWindow(page: Page, command: WindowCommand): readonly unknown[] {
  const given = answersOf.get(page);
  if (given === undefined) {
    throw new Error(
      "A component test of a screen takes `test` from src/testing/stage.ts, whose page keeps the commands for the typed answers.",
    );
  }
  const received: unknown[] = [];
  given.push({
    invocation: { command, args: {} },
    isForEveryCall: true,
    handBack: (args) => {
      received.push(args);
      return Promise.resolve({ answer: null });
    },
  });
  return received;
}

/** Answers the calls of a command with these arguments from now on; returns the arguments of each call answered. */
export function answerCommand<Name extends CommandName>(
  page: Page,
  answered: CommandAnswer<Name> & SingleName<Name>,
): readonly ArgumentsOf<Name>[] {
  return give(page, answered, () => Promise.resolve({ answer: answered.answer }));
}

/**
 * Keeps the calls of a command without an answer until the test releases them: what it returns
 * gives the answer, and `handedBack` waits for the page to have been handed this answer, never
 * another one. For a screen shown while its command is under way.
 */
export function answerCommandOnceReleased<Name extends CommandName>(
  page: Page,
  answered: CommandAnswer<Name> & SingleName<Name>,
) {
  heldAnswers += 1;
  const name = `held ${heldAnswers}`;
  const held = Promise.withResolvers<void>();
  const received = give(page, answered, async () => {
    await held.promise;
    return { answer: answered.answer, held: name };
  });
  return {
    received,
    release: () => held.resolve(),
    handedBack: async (): Promise<void> => {
      await page.waitForFunction(
        (named) => window.comptoirStageHeldHandedBack?.includes(named) === true,
        name,
      );
    },
  };
}

/** Makes the calls of a command with these arguments fail with a refusal of the core, from now on. */
export function failCommand<Name extends CommandName>(
  page: Page,
  refused: CommandRefusal<Name> & SingleName<Name>,
): readonly ArgumentsOf<Name>[] {
  return give(page, refused, () => Promise.resolve({ refusal: refused.refusal }));
}

/**
 * Makes the calls of a command with these arguments meet no answer of the core, from now on, as
 * Tauri refuses a call before the command runs: the client takes it for a call not answered. For a
 * screen that says it could not reach the core.
 */
export function failToReachCommand<Name extends CommandName>(
  page: Page,
  called: CommandCall<Name> & SingleName<Name>,
): readonly ArgumentsOf<Name>[] {
  return give(page, called, () =>
    Promise.resolve({ notAnswered: `The test made the command ${called.command} meet no answer.` }),
  );
}

/**
 * Keeps the calls of a command without an answer until the test releases them, then makes them
 * meet none, as `failToReachCommand` does: for a screen that moves on while the call is under way.
 */
export function failToReachCommandOnceReleased<Name extends CommandName>(
  page: Page,
  called: CommandCall<Name> & SingleName<Name>,
) {
  heldAnswers += 1;
  const name = `held ${heldAnswers}`;
  const held = Promise.withResolvers<void>();
  const received = give(page, called, async () => {
    await held.promise;
    return {
      notAnswered: `The test made the command ${called.command} meet no answer.`,
      held: name,
    };
  });
  return {
    received,
    release: () => held.resolve(),
    handedBack: async (): Promise<void> => {
      await page.waitForFunction(
        (named) => window.comptoirStageHeldHandedBack?.includes(named) === true,
        name,
      );
    },
  };
}
