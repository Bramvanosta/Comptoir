import { posix } from "node:path";

/** What `.paddock/architecture.yaml` declares. */
export type Architecture = {
  readonly contexts: readonly string[];
  /** From the inside out: a layer may import itself and the layers before it. */
  readonly layers: readonly string[];
  /** The packages any domain layer may import; entered like a context, by their declared entries only. */
  readonly shared: readonly string[];
  /** The packages test code may import, also in a domain layer. */
  readonly testPackages: readonly string[];
  /** Where the layers of a context live, such as `packages/{context}/src/{layer}`. */
  readonly paths: readonly string[];
  /**
   * For a context or a shared package, the entries its package.json declares in `exports` beside
   * its public one, as `exports` writes them: `./password-rule`, `./testing`. A package is entered
   * through its public entry and through these, nothing else; `./testing` and what is under it are
   * test code.
   */
  readonly entries: ReadonlyMap<string, readonly string[]>;
  /**
   * For a package or an application, by its folder (`packages/ui`), the packages its
   * package.json lists in `devDependencies` alone: installed for its tests and its tools, absent
   * where it runs.
   */
  readonly developmentOnly: ReadonlyMap<string, readonly string[]>;
};

/** Where a file sits: in the package of a context, and in one of its layers or beside them. */
export type Place = {
  readonly context: string;
  readonly layer: string | undefined;
  /** The folder that holds the layers of the context, such as `packages/orders/src/`. */
  readonly layersFolder: string;
  /** Beside the layers, the two places a context allows: its public entry and its testing folder. */
  readonly isPublicEntry: boolean;
  readonly isInTestingFolder: boolean;
};

export const PACKAGE_SCOPE = "@comptoir";
export const DOMAIN_LAYER = "domain";

const TESTING_FOLDER = "testing";
const TESTING_ENTRY = `./${TESTING_FOLDER}`;
const PUBLIC_ENTRY = "index";
const SOURCE_EXTENSION = /\.[cm]?[jt]sx?$/;
const TEST_FILE = /\.test(-d)?(\.[cm]?[jt]sx?)?$/;
// `packages/ui`: the folder of the workspace, then the one of the package.
const PACKAGE_FOLDER_DEPTH = 2;
export const CONTEXT_SLOT = "{context}";
export const LAYER_SLOT = "{layer}";

/** The name under which other packages import a context or a shared package. */
export function publicEntryOf(name: string): string {
  return `${PACKAGE_SCOPE}/${name}`;
}

/**
 * Test code is a test file, a type test (`*.test-d.ts`) among them, or any file under a folder named
 * `testing`; the rest is production code.
 */
export function isTestCode(path: string): boolean {
  return TEST_FILE.test(path) || posix.dirname(path).split("/").includes(TESTING_FOLDER);
}

/** The folder of the package or of the application that holds a file, such as `packages/ui`. */
export function packageFolderOf(file: string): string {
  return file.split("/").slice(0, PACKAGE_FOLDER_DEPTH).join("/");
}

/** Whether an entry a package declares, such as `./testing`, is its test code. */
export function isTestingEntry(entry: string): boolean {
  return entry === TESTING_ENTRY || entry.startsWith(`${TESTING_ENTRY}/`);
}

/** The file a context is entered by, and the folder of the test code it keeps beside its layers. */
export function besideLayersOf(place: Place): { readonly entry: string; readonly testing: string } {
  return {
    entry: `${place.layersFolder}${PUBLIC_ENTRY}.ts`,
    testing: `${place.layersFolder}${TESTING_FOLDER}/`,
  };
}

/** The place of a file or of a folder, given by its path from the root of the repository; none outside a context. */
export function placeOf(architecture: Architecture, path: string): Place | undefined {
  for (const template of architecture.paths) {
    const context = architecture.contexts.find((name) =>
      `${path}/`.startsWith(contextFolderOf(template, name)),
    );
    if (context !== undefined) {
      const layersFolder = layersFolderOf(template, context);
      const layer = architecture.layers.find((name) =>
        `${path}/`.startsWith(`${layersFolder}${name}/`),
      );
      return {
        context,
        layer,
        layersFolder,
        // By its file, or by its folder where the resolver reads the index of a folder.
        isPublicEntry:
          path.replace(SOURCE_EXTENSION, "") === `${layersFolder}${PUBLIC_ENTRY}` ||
          `${path}/` === layersFolder,
        isInTestingFolder: path.startsWith(`${layersFolder}${TESTING_FOLDER}/`),
      };
    }
  }
  return undefined;
}

/** The shared package that holds a file or a folder, its folder found as a context's is. */
export function sharedPackageOf(architecture: Architecture, path: string): string | undefined {
  return architecture.shared.find((name) =>
    architecture.paths.some((template) => `${path}/`.startsWith(contextFolderOf(template, name))),
  );
}

/** `packages/{context}/src/{layer}` gives `packages/orders/` for the context `orders`. */
export function contextFolderOf(template: string, context: string): string {
  const [beforeContext = ""] = template.split(CONTEXT_SLOT);
  return `${beforeContext}${context}/`;
}

/** `packages/{context}/src/{layer}` gives `packages/orders/src/` for the context `orders`. */
function layersFolderOf(template: string, context: string): string {
  const [beforeLayer = ""] = template.split(LAYER_SLOT);
  return beforeLayer.replace(CONTEXT_SLOT, context);
}
