import type { Page } from "@playwright/test";
import {
  answerCommand,
  answerCommandOnceReleased,
  failCommand,
  failToReachCommand,
} from "./command-answers.ts";

// Type assertions, read by the type check of `pnpm check` and run by nothing: each line under a
// `@ts-expect-error` must fail to compile, so an answer the bindings do not describe is refused.
// Examples of what the core answers its command `about`.
declare const page: Page;
const ABOUT = { version: "1.4.0", station: "01936f3e-8a4b-7c2d-9e1f-0a1b2c3d4e5f" };
const REFUSAL = { kind: "database", message: "An example of a message." } as const;

// What the bindings describe compiles.
answerCommand(page, { command: "about", arguments: [], answer: ABOUT });
answerCommandOnceReleased(page, { command: "about", arguments: [], answer: ABOUT });
failCommand(page, { command: "about", arguments: [], refusal: REFUSAL });
failToReachCommand(page, { command: "about", arguments: [] });

// CPT-05.6 AC3: a command the bindings do not have.
// @ts-expect-error The bindings have no command `aboutTheVenue`.
answerCommand(page, { command: "aboutTheVenue", arguments: [], answer: ABOUT });
// @ts-expect-error A command is named as the bindings name it, not as the core does.
failCommand(page, { command: "about_inner", arguments: [], refusal: REFUSAL });

// CPT-05.6 AC3: arguments the command does not take.
// @ts-expect-error `about` takes no argument.
answerCommand(page, { command: "about", arguments: ["exemple"], answer: ABOUT });
// @ts-expect-error The arguments of a call are given, even when there are none.
answerCommand(page, { command: "about", answer: ABOUT });

// CPT-05.6 AC3: an answer of another shape than the bindings give.
// @ts-expect-error The version is a text.
answerCommand(page, { command: "about", arguments: [], answer: { ...ABOUT, version: 1 } });
// @ts-expect-error The answer of `about` has a station.
answerCommandOnceReleased(page, { command: "about", arguments: [], answer: { version: "1.4.0" } });
// @ts-expect-error The answer of `about` has nothing else.
answerCommand(page, { command: "about", arguments: [], answer: { ...ABOUT, venue: "Exemple" } });

// CPT-05.6 AC3: a refusal of another shape than the bindings give.
// @ts-expect-error The core has no failure of the kind `network`.
failCommand(page, { command: "about", arguments: [], refusal: { ...REFUSAL, kind: "network" } });
// @ts-expect-error A refusal has a message.
failCommand(page, { command: "about", arguments: [], refusal: { kind: "database" } });

// CPT-06.18: a union of names, whose arguments and answer could be those of another command.
declare const listing: "listArticles" | "listSuppliers";
declare const creating: "createArticle" | "createSupplier";
const NAMED = { name: "Exemple" };
// @ts-expect-error An answer is to one command, never to a union of names.
answerCommand(page, { command: listing, arguments: [], answer: { articles: [] } });
// @ts-expect-error A held answer is to one command, never to a union of names.
answerCommandOnceReleased(page, { command: listing, arguments: [], answer: { suppliers: [] } });
// @ts-expect-error A refusal is of one command, never of a union of names.
failCommand(page, { command: listing, arguments: [], refusal: REFUSAL });
// @ts-expect-error A call met with no answer is of one command, never of a union of names.
failToReachCommand(page, { command: creating, arguments: [NAMED] });
