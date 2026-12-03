import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { mkdir, mkdtemp, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { SAFARI_PROJECT } from "../scripts.ts";

/** The repository these tests run in, whose configurations the examples are checked with. */
const REPOSITORY = resolve(fileURLToPath(import.meta.url), "../../../../../..");
const WEB_CONFIG = "apps/web/tsconfig.json";

// Each commit is made with this identity and none of the machine's hooks or signing.
const GIT_SETTINGS = [
  ..."-c user.name=Example -c user.email=example@example.com".split(" "),
  ..."-c commit.gpgsign=false -c core.hooksPath=/dev/null".split(" "),
];

function git(root: string, ...args: readonly string[]): void {
  execFileSync("git", [...GIT_SETTINGS, ...args], { cwd: root, stdio: "pipe" });
}

const written: string[] = [];

/** Removes the repositories written since the last call. */
export async function removeScriptRepositories(): Promise<void> {
  await Promise.all(written.splice(0).map((root) => rm(root, { recursive: true })));
}

function realFile(path: string): string {
  return readFileSync(join(REPOSITORY, path), "utf8");
}

/**
 * A repository of examples checked with the real configurations of this one (its target, the
 * TypeScript project of Safari 13.1 and the one it extends), the packages of `apps/web` linked
 * from it; its files committed as `origin/main` and a branch of a ticket checked out on it, git
 * holding them as the check of `@comptoir/kernel` reads them. Gives its root.
 */
export async function aScriptRepository(files: ReadonlyMap<string, string>): Promise<string> {
  const root = await realpath(await mkdtemp(join(tmpdir(), "comptoir-scripts-")));
  written.push(root);
  const all = new Map([
    ["package.json", JSON.stringify({ browserslist: "safari >= 13.1" })],
    [WEB_CONFIG, realFile(WEB_CONFIG)],
    [SAFARI_PROJECT, realFile(SAFARI_PROJECT)],
    ...files,
  ]);
  for (const [path, text] of all) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), text);
  }
  await symlink(join(REPOSITORY, "apps/web/node_modules"), join(root, "apps/web/node_modules"));
  git(root, "init", "--quiet", "--initial-branch=main");
  git(root, "add", "--all");
  git(root, "commit", "--quiet", "--message=Base");
  git(root, "update-ref", "refs/remotes/origin/main", "HEAD");
  git(root, "checkout", "--quiet", "-b", "ticket");
  return root;
}
