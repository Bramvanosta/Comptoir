import { posix } from "node:path";
import {
  type Architecture,
  besideLayersOf,
  DOMAIN_LAYER,
  isTestCode,
  isTestingEntry,
  PACKAGE_SCOPE,
  packageFolderOf,
  type Place,
  placeOf,
  publicEntryOf,
  sharedPackageOf,
} from "./architecture.ts";

export const Rule = {
  Layers: "layers",
  Contexts: "contexts",
  Domain: "domain",
  Testing: "testing",
  Dependencies: "dependencies",
} as const;
export type Rule = (typeof Rule)[keyof typeof Rule];

/** Why an import is refused. */
export type Refusal = {
  readonly rule: Rule;
  readonly message: string;
};

export type JudgedImport = {
  readonly architecture: Architecture;
  /** The importing file, by its path from the root of the repository. */
  readonly file: string;
  /** As the file writes it; none when it is not a plain string. */
  readonly specifier: string | undefined;
};

type FollowedImport = JudgedImport & { readonly specifier: string };

const PACKAGE_IMPORTS_PREFIX = "#";

/** The refusal of a file for the place it sits in, or nothing when the architecture allows it. */
export function judgeFile(architecture: Architecture, file: string): Refusal | undefined {
  const place = placeOf(architecture, file);
  if (
    place === undefined ||
    // Beside its source folder a package holds its own files (a configuration), not its code.
    !file.startsWith(place.layersFolder) ||
    place.layer !== undefined ||
    place.isPublicEntry ||
    place.isInTestingFolder
  ) {
    return undefined;
  }
  const { entry, testing } = besideLayersOf(place);
  return {
    rule: Rule.Layers,
    message: `this file is outside every layer of the ${place.context} context: beside the layers sit only the public entry ${entry} and the folder ${testing}`,
  };
}

/** The refusal of one import, or nothing when the architecture allows it. */
export function judgeImport(judged: JudgedImport): Refusal | undefined {
  const { architecture, file, specifier } = judged;
  if (specifier === undefined) {
    return {
      rule: Rule.Layers,
      message: "this import cannot be followed: its specifier is not a plain string",
    };
  }
  if (specifier.startsWith(PACKAGE_IMPORTS_PREFIX)) {
    return {
      rule: Rule.Layers,
      message: `"${specifier}" cannot be followed: a specifier that starts with ${PACKAGE_IMPORTS_PREFIX} is resolved by the \`imports\` of a package.json`,
    };
  }
  const followed = { architecture, file, specifier };
  const from = placeOf(architecture, file);
  return specifier.startsWith(".")
    ? judgeRelativeImport(followed, from)
    : (judgePackageImport(followed, from) ?? judgeInstalledPackage(followed));
}

function judgeRelativeImport(judged: FollowedImport, from: Place | undefined): Refusal | undefined {
  const { architecture, file, specifier } = judged;
  const target = posix.join(posix.dirname(file), specifier);
  const to = placeOf(architecture, target);
  if (to !== undefined && to.context !== from?.context) {
    return {
      rule: Rule.Contexts,
      message: `"${specifier}" enters the ${to.context} context by a relative path: import its public entry "${publicEntryOf(to.context)}"`,
    };
  }
  const shared = sharedPackageOf(architecture, target);
  if (shared !== undefined && shared !== sharedPackageOf(architecture, file)) {
    return {
      rule: Rule.Contexts,
      message: `"${specifier}" enters the shared package ${shared} by a relative path: import its public entry "${publicEntryOf(shared)}"`,
    };
  }
  const isTest = isTestCode(file);
  if (!isTest && isTestCode(target)) {
    return {
      rule: Rule.Testing,
      message: `"${specifier}" is test code: production code imports no test file and no file of a testing folder`,
    };
  }
  if (from === undefined) {
    return undefined;
  }
  if (to === undefined) {
    return from.layer === DOMAIN_LAYER
      ? {
          rule: Rule.Layers,
          message: `"${specifier}" is outside the ${DOMAIN_LAYER} layer: a ${DOMAIN_LAYER} layer imports only its own files`,
        }
      : undefined;
  }
  if (to.isPublicEntry) {
    return ownEntryRefusal(specifier, to.context);
  }
  if (to.layer === undefined) {
    return isTest && isTestCode(target)
      ? undefined
      : {
          rule: Rule.Layers,
          message: `"${specifier}" is outside every layer of the ${to.context} context`,
        };
  }
  if (isTest || from.layer === undefined) {
    return undefined;
  }
  const allowed = architecture.layers.slice(0, architecture.layers.indexOf(from.layer) + 1);
  return allowed.includes(to.layer)
    ? undefined
    : {
        rule: Rule.Layers,
        message: `"${specifier}" is in the ${to.layer} layer: the ${from.layer} layer imports only ${allowed.join(", ")}`,
      };
}

/** A context or a shared package a specifier enters, and by which entry: `.` is its public one. */
type EnteredPackage = {
  readonly name: string;
  readonly isContext: boolean;
  /** As a message names it: `the orders context`, `the shared package units`. */
  readonly owner: string;
  /** As the `exports` of a package.json write it: `.`, `./testing`. */
  readonly entry: string;
};

const MAIN_ENTRY = ".";

function enteredPackageOf(
  architecture: Architecture,
  specifier: string,
): EnteredPackage | undefined {
  const entryIn = (name: string): string | undefined => {
    const main = publicEntryOf(name);
    if (specifier === main) {
      return MAIN_ENTRY;
    }
    return specifier.startsWith(`${main}/`) ? `.${specifier.slice(main.length)}` : undefined;
  };
  for (const name of architecture.contexts) {
    const entry = entryIn(name);
    if (entry !== undefined) {
      return { name, isContext: true, owner: `the ${name} context`, entry };
    }
  }
  for (const name of architecture.shared) {
    const entry = entryIn(name);
    if (entry !== undefined) {
      return { name, isContext: false, owner: `the shared package ${name}`, entry };
    }
  }
  return undefined;
}

/**
 * A context and a shared package are entered through the entries their package.json declares in
 * `exports`, and through nothing else. The entry `./testing`, and one under it, is test code: only
 * test code imports it. Any other declared entry is public like the main one.
 */
function judgeEntry(judged: FollowedImport, entered: EnteredPackage): Refusal | undefined {
  const { architecture, file, specifier } = judged;
  if (entered.entry === MAIN_ENTRY) {
    return undefined;
  }
  const declared = architecture.entries.get(entered.name) ?? [];
  if (!declared.includes(entered.entry)) {
    const main = publicEntryOf(entered.name);
    const entries = [main, ...declared.map((entry) => `${main}${entry.slice(MAIN_ENTRY.length)}`)];
    return {
      rule: Rule.Contexts,
      message: `"${specifier}" is a deep path of ${entered.owner}: enter it through an entry its package.json declares (${entries.map((entry) => `"${entry}"`).join(", ")})`,
    };
  }
  if (isTestingEntry(entered.entry) && !isTestCode(file)) {
    return {
      rule: Rule.Testing,
      message: `"${specifier}" is the testing entry of ${entered.owner}: it is test code, which production code does not import`,
    };
  }
  return undefined;
}

function judgePackageImport(judged: FollowedImport, from: Place | undefined): Refusal | undefined {
  const { architecture, file, specifier } = judged;
  const entered = enteredPackageOf(architecture, specifier);
  // A shared package reaches its own files as it likes.
  const isOwnSharedPackage =
    entered !== undefined &&
    !entered.isContext &&
    entered.name === sharedPackageOf(architecture, file);
  const refusal =
    entered === undefined || isOwnSharedPackage ? undefined : judgeEntry(judged, entered);
  if (refusal !== undefined || from === undefined) {
    return refusal;
  }
  if (entered?.isContext === true && entered.name === from.context) {
    return ownEntryRefusal(specifier, from.context, entered.entry === MAIN_ENTRY);
  }
  if (from.layer !== DOMAIN_LAYER || entered?.isContext === false) {
    return undefined;
  }
  const sharedEntries = architecture.shared.map(publicEntryOf);
  if (!isTestCode(file)) {
    return {
      rule: Rule.Domain,
      message: `"${specifier}" is not allowed in a ${DOMAIN_LAYER} layer, which imports no framework, no ORM and no Node module: only its own files and the shared packages of ${PACKAGE_SCOPE} (${sharedEntries.join(", ")})`,
    };
  }
  const isAllowed =
    entered !== undefined ||
    architecture.testPackages.some(
      (name) => specifier === name || specifier.startsWith(`${name}/`),
    );
  return isAllowed
    ? undefined
    : {
        rule: Rule.Domain,
        message: `"${specifier}" is not allowed in the test code of a ${DOMAIN_LAYER} layer, which imports only the test packages (${architecture.testPackages.join(", ")}), the shared packages of ${PACKAGE_SCOPE} (${sharedEntries.join(", ")}) and the public entry of another context`,
      };
}

/**
 * Production code imports no test package and no package its own package.json lists in
 * `devDependencies` alone: neither is installed where the code runs. Test code may, and so may a
 * file that sits directly in the folder of its package, beside its source folders: the
 * configuration of a tool (`vite.config.ts`), which that tool runs.
 */
function judgeInstalledPackage(judged: FollowedImport): Refusal | undefined {
  const { architecture, file, specifier } = judged;
  const folder = packageFolderOf(file);
  if (isTestCode(file) || posix.dirname(file) === folder) {
    return undefined;
  }
  const names = (packages: readonly string[]): string | undefined =>
    packages.find((name) => specifier === name || specifier.startsWith(`${name}/`));
  const testPackage = names(architecture.testPackages);
  if (testPackage !== undefined) {
    return {
      rule: Rule.Testing,
      message: `"${specifier}" is a test package (${testPackage}): production code does not import it`,
    };
  }
  if (names(architecture.developmentOnly.get(folder) ?? []) === undefined) {
    return undefined;
  }
  return {
    rule: Rule.Dependencies,
    message: `"${specifier}" is in the devDependencies of ${folder}/package.json alone, installed for its tests and its tools: production code imports only a package its dependencies list`,
  };
}

function ownEntryRefusal(specifier: string, context: string, isPublicEntry = true): Refusal {
  const entry = isPublicEntry ? "the public entry" : "an entry";
  return {
    rule: Rule.Layers,
    message: `"${specifier}" is ${entry} of the ${context} context: a file of a context does not import the entry of its own context`,
  };
}
