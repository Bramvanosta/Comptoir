import { readdir } from "node:fs/promises";
import { join } from "node:path";

const WORKSPACE_FOLDERS = ["apps", "packages"];
export const INSTALLED_PACKAGES = "node_modules";
/** What a build writes: the sources are there again, bundled, and are not the project's to check. */
export const BUILD_OUTPUT = "dist";
const SOURCE_FILE = /\.[cm]?[jt]sx?$/;

/**
 * The TypeScript and JavaScript files of every application and package of a repository, by their path from its
 * root, with `/` between folders, in a fixed order: neither an installed package nor what a build wrote.
 */
export function listSourceFiles(root: string): Promise<readonly string[]> {
  return listWorkspaceFiles(root, {
    named: SOURCE_FILE,
    outside: [INSTALLED_PACKAGES, BUILD_OUTPUT],
  });
}

/** The folders of the applications and packages of a repository, such as `packages/ui`, in a fixed order. */
export async function listPackageFolders(root: string): Promise<readonly string[]> {
  const found = await Promise.all(
    WORKSPACE_FOLDERS.map(async (folder) => {
      const entries = await readdir(join(root, folder), { withFileTypes: true }).catch(() => []);
      return entries
        .filter((entry) => entry.isDirectory())
        .map((entry) => `${folder}/${entry.name}`);
    }),
  );
  return found.flat().sort();
}

type Wanted = {
  /** What the name of a wanted file matches. */
  readonly named: RegExp;
  /** The names of the folders that are not entered. */
  readonly outside: readonly string[];
};

/** The wanted files of every application and package of a repository, listed as the source files are. */
export async function listWorkspaceFiles(root: string, wanted: Wanted): Promise<readonly string[]> {
  const found = await Promise.all(WORKSPACE_FOLDERS.map((folder) => filesIn(root, folder, wanted)));
  return found.flat().sort();
}

async function filesIn(root: string, folder: string, wanted: Wanted): Promise<readonly string[]> {
  const entries = await readdir(join(root, folder), { withFileTypes: true }).catch(() => []);
  const found = await Promise.all(
    entries.map(async (entry) => {
      const path = `${folder}/${entry.name}`;
      if (entry.isDirectory()) {
        return wanted.outside.includes(entry.name) ? [] : filesIn(root, path, wanted);
      }
      return wanted.named.test(entry.name) ? [path] : [];
    }),
  );
  return found.flat();
}
