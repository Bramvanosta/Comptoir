import { isAbsolute, relative, resolve } from "node:path";
import parser from "@typescript-eslint/parser";
import { TSESLint } from "@typescript-eslint/utils";
import compat from "eslint-plugin-compat";
import { declaredRule, eventRule, memberRule } from "./rules.ts";
import { TargetFault, targetBrowsers } from "./support.ts";

/** Which rule found it. */
export const WebApiRule = {
  /** A global or a static `eslint-plugin-compat` knows: `structuredClone`, `Object.hasOwn()`. */
  Compat: "compat",
  /** A member of an interface of the DOM, read on the type of its receiver: `Element.replaceChildren`. */
  Member: "member",
  /** An event the target never sends, as a React prop or a listener: `onPointerMove`, `pointerdown`. */
  Event: "event",
  /** A declaration by hand, which would hide a global from the others: `crypto`. */
  Declared: "declared",
} as const;
export type WebApiRule = (typeof WebApiRule)[keyof typeof WebApiRule];

/** A Web API a file uses that a browser of the target lacks, or a declaration that would hide one. */
export type UnsupportedWebApi = {
  /** From the root given, with `/` between folders. */
  readonly file: string;
  readonly line: number;
  readonly rule: WebApiRule;
  /**
   * `structuredClone`, `Crypto.randomUUID()`, `HTMLDialogElement.showModal`,
   * `Element.pointermove_event`, `crypto`.
   */
  readonly api: string;
  /** Its sentence: `structuredClone is not supported in Safari 13.1`. */
  readonly message: string;
};

/** What to read: the TypeScript project the types come from, and its files to check. */
export type WebApiReading = {
  /**
   * The root of the repository, whose browserslist (that of its `package.json`) is the target.
   * `eslint-plugin-compat` reads the one it finds above each file, the same one here.
   */
  readonly root: string;
  /** The `tsconfig.json` of the project, from the root: every file read must be in its program. */
  readonly project: string;
  /** The files, from the root or absolute. */
  readonly files: readonly string[];
  /**
   * The members of the DOM the data says a browser of the target has in part, taken as support,
   * each by its interface and its name: `Window.devicePixelRatio`.
   */
  readonly partialTaken?: readonly string[];
};

/** What stops the reading of a file: it does not parse, a comment would turn a rule off, or the target is unknown. */
export class WebApiReadingFault extends Error {}

const RULES: ReadonlyMap<string, WebApiRule> = new Map([
  ["compat/compat", WebApiRule.Compat],
  ["web-api/member", WebApiRule.Member],
  ["web-api/event", WebApiRule.Event],
  ["web-api/declared", WebApiRule.Declared],
]);
const UNSUPPORTED = " is not supported in ";
const DECLARED = " is declared by hand";

/**
 * The rule of `eslint-plugin-compat`, its ES built-ins read too (`lintAllEsApis`), the members of
 * the DOM on the types of the project, the events the target never sends, and the declarations
 * by hand. No comment in a file turns
 * a rule off: ESLint says such a comment, which is a fault here.
 */
function configOf(reading: WebApiReading): TSESLint.FlatConfig.ConfigArray {
  return [
    {
      files: ["**/*.ts", "**/*.tsx", "**/*.mts", "**/*.cts"],
      languageOptions: {
        parser,
        parserOptions: {
          project: resolve(reading.root, reading.project),
          tsconfigRootDir: reading.root,
        },
      },
      linterOptions: { noInlineConfig: true, reportUnusedDisableDirectives: "off" },
      plugins: {
        compat,
        "web-api": { rules: { member: memberRule, event: eventRule, declared: declaredRule } },
      },
      rules: {
        "compat/compat": "error",
        "web-api/member": "error",
        "web-api/event": "error",
        "web-api/declared": "error",
      },
      settings: {
        webApiBrowsers: targetBrowsers(reading.root),
        webApiPartialTaken: reading.partialTaken ?? [],
        lintAllEsApis: true,
      },
    },
  ];
}

function pathFrom(root: string, file: string): string {
  return relative(root, file).split("\\").join("/");
}

function apiOf(rule: WebApiRule, message: string): string | undefined {
  const end = message.indexOf(rule === WebApiRule.Declared ? DECLARED : UNSUPPORTED);
  return end < 0 ? undefined : message.slice(0, end);
}

/**
 * The Web APIs the TypeScript files of a project use that a browser of the target lacks, and
 * the declarations by hand among them, in the order of the files and of their lines. A
 * `WebApiReadingFault` when a file cannot be read. Calls browserslist, which warns on the error
 * output when its data is old: a caller that wants silence sets `BROWSERSLIST_IGNORE_OLD_DATA`
 * first.
 */
export async function findUnsupportedWebApis(
  reading: WebApiReading,
): Promise<readonly UnsupportedWebApi[]> {
  if (reading.files.length === 0) {
    return [];
  }
  let config: TSESLint.FlatConfig.ConfigArray;
  try {
    config = configOf(reading);
  } catch (error) {
    throw error instanceof TargetFault ? new WebApiReadingFault(error.message) : error;
  }
  const eslint = new TSESLint.FlatESLint({
    cwd: reading.root,
    overrideConfigFile: true,
    overrideConfig: config,
    errorOnUnmatchedPattern: true,
  });
  const absolute = reading.files.map((file) =>
    isAbsolute(file) ? file : resolve(reading.root, file),
  );
  const results = await eslint.lintFiles(absolute);
  return results
    .flatMap((result) =>
      result.messages.map((message) => {
        const file = pathFrom(reading.root, result.filePath);
        // A message of the whole file, as one of its configuration, has no line.
        const line = message.line ?? 1;
        const rule = RULES.get(message.ruleId ?? "");
        const api = rule === undefined ? undefined : apiOf(rule, message.message);
        if (rule === undefined || api === undefined) {
          throw new WebApiReadingFault(`${file}:${line}: ${message.message}`);
        }
        return { file, line, rule, api, message: message.message };
      }),
    )
    .sort((left, right) => left.file.localeCompare(right.file) || left.line - right.line);
}
