import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { CheckFault } from "../architecture/fault.ts";
import type { ScriptFinding } from "./scripts.ts";

/**
 * The configuration of Biome for the interface that only shows: in the production code of
 * `apps/web` and `packages/ui`, no `BigInt` or `Intl`, held by an object or not, and no `toLocale*` or `localeCompare` (its plugin, `showing-interface.grit`);
 * test code (`*.test.*`, `*.test-d.*`, a `testing` folder) is outside it. A file of its own, since
 * an override of `biome.json` would change the rules `pnpm check:lint` holds there.
 */
const SHOWING_INTERFACE_CONFIG = join(
  dirname(fileURLToPath(import.meta.url)),
  "showing-interface.biome.json",
);

/** The production code of the interface, by its folders from the root. */
export const INTERFACE_FOLDERS: readonly string[] = ["apps/web/src", "packages/ui/src"];

/** The categories of the diagnostics of the configuration, by the name a finding gives them. */
const CATEGORIES: ReadonlyMap<string, string> = new Map([
  ["lint/style/noRestrictedGlobals", "noRestrictedGlobals"],
  ["plugin", "showing-interface"],
]);
/**
 * A suppression comment that suppresses nothing here: it names a rule of `biome.json`, which
 * `pnpm check:lint` reads.
 */
const NOT_OURS = "suppressions/unused";
const BIOME = join(
  dirname(fileURLToPath(import.meta.resolve("@biomejs/biome/package.json"))),
  "bin/biome",
);

type Position = { readonly line: number; readonly column: number };

type Location = { readonly path: string; readonly start: Position; readonly end: Position };

type Diagnostic = {
  readonly category: string;
  readonly message: string;
  readonly location: Location | undefined;
};

function isRecord(value: unknown): value is Readonly<Record<string, unknown>> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isPosition(value: unknown): value is Position {
  return isRecord(value) && typeof value.line === "number" && typeof value.column === "number";
}

function locationOf(value: unknown): Location | undefined {
  if (!isRecord(value) || typeof value.path !== "string") {
    return undefined;
  }
  const { path, start, end } = value;
  return isPosition(start) && isPosition(end) ? { path, start, end } : undefined;
}

function diagnosticOf(value: unknown): Diagnostic {
  if (!isRecord(value)) {
    throw new CheckFault(`${SHOWING_INTERFACE_CONFIG}: Biome gave a diagnostic that is not one`);
  }
  return {
    category: typeof value.category === "string" ? value.category : "",
    message: typeof value.message === "string" ? value.message : "",
    location: locationOf(value.location),
  };
}

/** The diagnostics of Biome's JSON report; a `CheckFault` when it wrote none. */
function diagnosticsOf(output: string, said: string): readonly Diagnostic[] {
  let report: unknown;
  try {
    report = JSON.parse(output);
  } catch {
    throw new CheckFault(`${SHOWING_INTERFACE_CONFIG}: Biome gave no report: ${said.trim()}`);
  }
  if (!isRecord(report) || !Array.isArray(report.diagnostics)) {
    throw new CheckFault(`${SHOWING_INTERFACE_CONFIG}: Biome gave no diagnostics`);
  }
  return report.diagnostics.map(diagnosticOf);
}

// A comment of Biome that suppresses a diagnostic, its kind and the category it names.
const SUPPRESSION = /biome-ignore(?:-all|-start|-end)?\s+([^\s:]+)/gu;

// The categories a suppression could silence this check with: its rule, its plugin, and the groups
// that hold them.
const SILENCING: readonly RegExp[] = [
  /^lint$/u,
  /^lint\/style$/u,
  /^lint\/style\/noRestrictedGlobals$/u,
  /^(?:lint\/)?plugin(?:\/.*)?$/u,
];

const SCRIPT = /\.[cm]?[jt]sx?$/u;
const TEST_CODE = /\.test(?:-d)?\.[cm]?[jt]sx?$/u;

/** The production code of the interface under a folder, by its paths from the root. */
function productionFilesIn(root: string, folder: string): readonly string[] {
  return readdirSync(join(root, folder), { withFileTypes: true }).flatMap((entry) => {
    const path = `${folder}/${entry.name}`;
    if (entry.isDirectory()) {
      return entry.name === "node_modules" || entry.name === "testing"
        ? []
        : productionFilesIn(root, path);
    }
    return SCRIPT.test(entry.name) && !TEST_CODE.test(entry.name) ? [path] : [];
  });
}

/**
 * A comment of the production code of the interface that would suppress what this check refuses
 * (`biome-ignore lint/style/noRestrictedGlobals`): it reads no comment, so none may turn it
 * off, as `@comptoir/web-api-support` reads none.
 */
function findSuppressions(root: string, folders: readonly string[]): readonly ScriptFinding[] {
  return folders
    .flatMap((folder) => productionFilesIn(root, folder))
    .flatMap((file) =>
      readFileSync(join(root, file), "utf8")
        .split("\n")
        .flatMap((text, at) =>
          [...text.matchAll(SUPPRESSION)]
            .map(([, category]) => category ?? "")
            .filter((category) => SILENCING.some((silencing) => silencing.test(category)))
            .map((category) => ({
              file,
              line: at + 1,
              message: `suppression: a comment that would turn off ${category}, which this check does not read: the interface only shows what the core answers.`,
            })),
        ),
    );
}

/**
 * What the production code of the interface uses that only the core may: the global `BigInt` or
 * `Intl`, one an object holds or a member that formats or orders by a language
 * (`toLocaleUpperCase`), and a comment that would suppress one of them, in the order of the files
 * and their lines. Any other diagnostic, a file Biome cannot parse among them, is a `CheckFault`.
 */
export function findShowingInterfaceFindings(root: string): readonly ScriptFinding[] {
  const folders = INTERFACE_FOLDERS.filter((folder) => existsSync(join(root, folder)));
  if (folders.length === 0) {
    return [];
  }
  const run = spawnSync(
    process.execPath,
    [
      BIOME,
      "lint",
      `--config-path=${SHOWING_INTERFACE_CONFIG}`,
      "--reporter=json",
      "--max-diagnostics=none",
      ...folders,
    ],
    { cwd: root, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 },
  );
  const diagnosed = diagnosticsOf(run.stdout, run.stderr)
    .filter(({ category }) => category !== NOT_OURS)
    .map(({ category, message, location }) => {
      const rule = CATEGORIES.get(category);
      if (rule === undefined || location === undefined) {
        const where = location === undefined ? "" : `${location.path}:${location.start.line}: `;
        throw new CheckFault(`${where}${category}: ${message}`);
      }
      return {
        file: location.path,
        line: location.start.line,
        message: `${category}: ${message}`,
      };
    });
  return [...diagnosed, ...findSuppressions(root, folders)].sort(
    (left, right) => left.file.localeCompare(right.file) || left.line - right.line,
  );
}
