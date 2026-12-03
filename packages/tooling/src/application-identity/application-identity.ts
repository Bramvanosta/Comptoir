import { readdir, readFile } from "node:fs/promises";
import { join, relative } from "node:path";

/**
 * The name, the binary and the identifier of the application, which `src-tauri/tauri.conf.json`
 * alone writes.
 */
export type ApplicationIdentity = {
  /** `productName`: the name of the bundle, of its menu, of its window and of the interface. */
  readonly productName: string;
  /** `mainBinaryName`: the name of the executable inside the bundle. */
  readonly mainBinaryName: string;
  /** `identifier`: the bundle identifier, which names the folder of the data and the socket of the single instance. */
  readonly identifier: string;
};

export const CONFIGURATION = "src-tauri/tauri.conf.json";

/** What a file is: a reader of the identity, or a configuration of a platform that must not restate it. */
const Kind = {
  Reader: "reader",
  PlatformConfiguration: "platformConfiguration",
} as const;
type Kind = (typeof Kind)[keyof typeof Kind];

type Scanned = {
  readonly folder: string;
  readonly named: RegExp;
  readonly recursive: boolean;
  /** A file of the folder that is not scanned. */
  readonly skipped?: RegExp;
  readonly kind: Kind;
};

/**
 * The files that read the name, the binary and the identifier rather than write them, by their
 * folder from the root of the repository: the workflows, the scripts, the sources of the app crate
 * and its build script, the configurations of Vite and Vitest, the pages and the sources of the
 * interface outside their tests; and the configurations of a platform beside `tauri.conf.json`,
 * which Tauri merges into it.
 */
const SCANNED: readonly Scanned[] = [
  { folder: ".github/workflows", named: /\.ya?ml$/u, recursive: false, kind: Kind.Reader },
  { folder: "scripts", named: /./u, recursive: true, kind: Kind.Reader },
  { folder: "src-tauri/src", named: /./u, recursive: true, kind: Kind.Reader },
  { folder: "src-tauri", named: /^build\.rs$/u, recursive: false, kind: Kind.Reader },
  {
    folder: "src-tauri",
    named: /^(?:.+\.conf\.json|Info\.plist)$/u,
    skipped: /^tauri\.conf\.json$/u,
    recursive: false,
    kind: Kind.PlatformConfiguration,
  },
  { folder: ".", named: /^vitest(?:\..+)?\.config\.ts$/u, recursive: false, kind: Kind.Reader },
  { folder: "apps/web", named: /\.(?:html|ts)$/u, recursive: false, kind: Kind.Reader },
  {
    folder: "apps/web/src",
    named: /./u,
    skipped: /\.test\.tsx?$/u,
    recursive: true,
    kind: Kind.Reader,
  },
];

/**
 * The keys of a configuration of a platform that would restate the identity: those of
 * `tauri.<platform>.conf.json` and those of an `Info.plist` merged into the bundle's.
 */
const RESTATING_KEYS = [
  "productName",
  "mainBinaryName",
  "identifier",
  "CFBundleName",
  "CFBundleDisplayName",
  "CFBundleExecutable",
  "CFBundleIdentifier",
] as const;

/** The name, the binary and the identifier the configuration of the application writes. */
export function identityOf(configuration: string): ApplicationIdentity {
  const read: unknown = JSON.parse(configuration);
  if (
    typeof read === "object" &&
    read !== null &&
    "productName" in read &&
    typeof read.productName === "string" &&
    read.productName !== "" &&
    "mainBinaryName" in read &&
    typeof read.mainBinaryName === "string" &&
    read.mainBinaryName !== "" &&
    "identifier" in read &&
    typeof read.identifier === "string" &&
    read.identifier !== ""
  ) {
    return {
      productName: read.productName,
      mainBinaryName: read.mainBinaryName,
      identifier: read.identifier,
    };
  }
  throw new Error(`${CONFIGURATION} names no productName, no mainBinaryName or no identifier`);
}

const escapedForRegExp = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");

// No letter, digit or underscore around a word.
const BEFORE = "(?<![\\p{L}\\p{N}_])";
const AFTER = "(?![\\p{L}\\p{N}_])";

/** What a line may write that it should read, each with what the failure says of it. */
function writtenForms(identity: ApplicationIdentity): readonly [RegExp, string][] {
  const binary = escapedForRegExp(identity.mainBinaryName);
  // The single instance plugin names its socket after the identifier, dots and hyphens made
  // underscores.
  const socket = identity.identifier.replaceAll(/[.-]/gu, "_");
  return [
    [
      new RegExp(`${BEFORE}${escapedForRegExp(identity.productName)}${AFTER}`, "u"),
      `the product name "${identity.productName}"`,
    ],
    [
      new RegExp(escapedForRegExp(identity.identifier), "u"),
      `the identifier "${identity.identifier}"`,
    ],
    [
      new RegExp(escapedForRegExp(socket), "u"),
      `the identifier "${identity.identifier}" as "${socket}"`,
    ],
    [
      new RegExp(`${BEFORE}${binary}\\.app${AFTER}`, "iu"),
      `the binary "${identity.mainBinaryName}" as its bundle`,
    ],
    [
      new RegExp(`Contents/MacOS/${binary}${AFTER}`, "u"),
      `the binary "${identity.mainBinaryName}" in its bundle`,
    ],
  ];
}

/**
 * Each line of a file that writes the name, the binary or the identifier itself, as `file:line:
 * what it writes`. The name counts as a whole word with its case (`COMPTOIR_DATA_FOLDER` or the
 * crate `comptoir_lib` do not write it), the identifier wherever it appears, as written or as the
 * socket of the single instance, and the binary only where it names the bundle (`<binary>.app`) or
 * the executable in it (`Contents/MacOS/<binary>`).
 */
export function writingsOf(
  file: string,
  text: string,
  identity: ApplicationIdentity,
): readonly string[] {
  const forms = writtenForms(identity);
  return text
    .split("\n")
    .flatMap((line, index) =>
      forms
        .filter(([form]) => form.test(line))
        .map(([, what]) => `${file}:${index + 1}: writes ${what}`),
    );
}

/** Each line of a configuration of a platform that restates a key of the identity. */
export function restatingsOf(file: string, text: string): readonly string[] {
  const keys = new RegExp(`(?:"|<key>)(${RESTATING_KEYS.join("|")})(?:"\\s*:|</key>)`, "u");
  return text.split("\n").flatMap((line, index) => {
    const [, key] = keys.exec(line) ?? [];
    return key === undefined
      ? []
      : [`${file}:${index + 1}: restates ${key}, which ${CONFIGURATION} alone writes`];
  });
}

type ScannedFile = { readonly file: string; readonly kind: Kind };

/** The files of a repository that must not write the identity, in a fixed order. */
export async function scannedIn(root: string): Promise<readonly ScannedFile[]> {
  const found = await Promise.all(
    SCANNED.map(async (scanned) => {
      const entries = await readdir(join(root, scanned.folder), {
        recursive: scanned.recursive,
        withFileTypes: true,
      }).catch(() => []);
      return entries
        .filter(
          (entry) =>
            entry.isFile() &&
            scanned.named.test(entry.name) &&
            !(scanned.skipped?.test(entry.name) ?? false),
        )
        .map((entry) => ({
          file: relative(root, join(entry.parentPath, entry.name)),
          kind: scanned.kind,
        }));
    }),
  );
  return found.flat().sort((one, other) => one.file.localeCompare(other.file));
}

/** Each line of the scanned files of a repository that writes or restates the identity. */
export async function writingsIn(root: string): Promise<readonly string[]> {
  const identity = identityOf(await readFile(join(root, CONFIGURATION), "utf8"));
  const files = await scannedIn(root);
  const writings = await Promise.all(
    files.map(async ({ file, kind }) => {
      const text = await readFile(join(root, file), "utf8");
      return [
        ...writingsOf(file, text, identity),
        ...(kind === Kind.PlatformConfiguration ? restatingsOf(file, text) : []),
      ];
    }),
  );
  return writings.flat();
}
