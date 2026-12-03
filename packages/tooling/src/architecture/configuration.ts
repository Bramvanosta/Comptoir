import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { parse } from "yaml";
import {
  type Architecture,
  CONTEXT_SLOT,
  contextFolderOf,
  DOMAIN_LAYER,
  LAYER_SLOT,
} from "./architecture.ts";
import { CheckFault } from "./fault.ts";
import { listPackageFolders } from "./source-files.ts";

const ARCHITECTURE_FILE = ".paddock/architecture.yaml";
const MANIFEST_FILE = "package.json";
const MISSING_FILE = "ENOENT";
const SUBPATH_PREFIX = "./";
const DEVELOPMENT_FIELD = "devDependencies";
/** Where a package.json lists what the package needs where it runs. */
const RUN_TIME_FIELDS = ["dependencies", "peerDependencies", "optionalDependencies"];

/**
 * Reads the architecture a repository declares, the entries the package.json of each context and
 * shared package declares, and what the package.json of each package and application lists in
 * `devDependencies` alone; a `CheckFault` when the declaration is missing, is not YAML or declares
 * something the check cannot hold, or when one of those package.json is not JSON.
 */
export async function readArchitecture(root: string): Promise<Architecture> {
  const declared = parseDeclaration(await readDeclaration(root));
  const keys = new Map<string, unknown>(
    typeof declared === "object" && declared !== null ? Object.entries(declared) : [],
  );
  const namesOf = (key: string): readonly string[] => {
    const value = keys.get(key);
    if (Array.isArray(value) && value.every((name): name is string => typeof name === "string")) {
      return value;
    }
    throw fault(`\`${key}\` needs a list of names, such as [domain, application]`);
  };
  const declaration = {
    contexts: namesOf("contexts"),
    layers: namesOf("layers"),
    shared: namesOf("shared"),
    testPackages: namesOf("test-packages"),
    paths: namesOf("paths"),
  };
  const packages = [...declaration.contexts, ...declaration.shared];
  const entries = await Promise.all(
    packages.map(async (name) => [name, await entriesOf(root, declaration.paths, name)] as const),
  );
  const architecture = {
    ...declaration,
    entries: new Map(entries),
    developmentOnly: await developmentOnlyIn(root),
  };
  if (!architecture.layers.includes(DOMAIN_LAYER)) {
    throw fault(`\`layers\` needs the layer ${DOMAIN_LAYER}`);
  }
  if (architecture.paths.length === 0) {
    throw fault(
      `\`paths\` needs at least one path, such as packages/${CONTEXT_SLOT}/src/${LAYER_SLOT}`,
    );
  }
  for (const path of architecture.paths) {
    if (!path.includes(CONTEXT_SLOT) || !path.includes(LAYER_SLOT)) {
      throw fault(`the path "${path}" needs ${CONTEXT_SLOT} and ${LAYER_SLOT}`);
    }
  }
  return architecture;
}

/**
 * The entries a package declares beside its public one: the keys of the `exports` of its
 * package.json that name a subpath. None for a package without a package.json or without such
 * keys, as when `exports` is the one file of the public entry.
 */
async function entriesOf(
  root: string,
  paths: readonly string[],
  name: string,
): Promise<readonly string[]> {
  for (const template of paths) {
    const file = `${contextFolderOf(template, name)}${MANIFEST_FILE}`;
    const text = await readFile(join(root, file), "utf8").catch(() => undefined);
    if (text !== undefined) {
      return subpathsOf(manifestOf(file, text));
    }
  }
  return [];
}

/** By the folder of each package and application, what its package.json lists in `devDependencies` alone. */
async function developmentOnlyIn(root: string): Promise<ReadonlyMap<string, readonly string[]>> {
  const folders = await listPackageFolders(root);
  const listed = await Promise.all(
    folders.map(async (folder) => {
      const file = `${folder}/${MANIFEST_FILE}`;
      const text = await readFile(join(root, file), "utf8").catch(() => undefined);
      const manifest = text === undefined ? undefined : manifestOf(file, text);
      const atRunTime = RUN_TIME_FIELDS.flatMap((field) => namesIn(manifest, field));
      const alone = namesIn(manifest, DEVELOPMENT_FIELD).filter(
        (name) => !atRunTime.includes(name),
      );
      return [folder, alone] as const;
    }),
  );
  return new Map(listed);
}

function manifestOf(file: string, text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    throw new CheckFault(`${file}: this file is not JSON`);
  }
}

function subpathsOf(manifest: unknown): readonly string[] {
  return namesIn(manifest, "exports").filter((key) => key.startsWith(SUBPATH_PREFIX));
}

/** The keys of the object a package.json holds under a field; none without that object. */
function namesIn(manifest: unknown, field: string): readonly string[] {
  const listed: unknown =
    typeof manifest === "object" && manifest !== null ? Reflect.get(manifest, field) : undefined;
  return typeof listed === "object" && listed !== null ? Object.keys(listed) : [];
}

async function readDeclaration(root: string): Promise<string> {
  try {
    return await readFile(join(root, ARCHITECTURE_FILE), "utf8");
  } catch (error) {
    const isMissing = error instanceof Error && "code" in error && error.code === MISSING_FILE;
    throw fault(
      isMissing ? "this file is missing" : `this file cannot be read: ${firstLineOf(error)}`,
    );
  }
}

function parseDeclaration(text: string): unknown {
  try {
    return parse(text);
  } catch (error) {
    throw fault(`this file is not YAML: ${firstLineOf(error)}`);
  }
}

function fault(message: string): CheckFault {
  return new CheckFault(`${ARCHITECTURE_FILE}: ${message}`);
}

function firstLineOf(error: unknown): string {
  const [line = ""] = String(error instanceof Error ? error.message : error).split("\n");
  return line;
}
