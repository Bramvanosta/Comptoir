import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it } from "vitest";

const checkScript = fileURLToPath(
  new URL("../../../../scripts/check-migrations-unchanged.sh", import.meta.url),
);
const MIGRATIONS = "src-tauri/crates/sqlite/migrations";
// Example migrations, on fictional tables.
const FIRST = `${MIGRATIONS}/0001_create_example_note.sql`;
const SECOND = `${MIGRATIONS}/0002_create_example_tag.sql`;
const THIRD = `${MIGRATIONS}/0003_add_example_note_author.sql`;

let repository: string | undefined;

/** The throwaway repository of the running test. */
function root(): string {
  if (repository === undefined) throw new Error("no repository: beforeEach makes one");
  return repository;
}

// Git without the configuration of the machine (no signing, no hooks, no identity of its own),
// with an example identity.
const gitEnvironment = {
  ...process.env,
  GIT_CONFIG_GLOBAL: "/dev/null",
  GIT_CONFIG_NOSYSTEM: "1",
  GIT_AUTHOR_NAME: "Example Author",
  GIT_AUTHOR_EMAIL: "author@example.com",
  GIT_COMMITTER_NAME: "Example Author",
  GIT_COMMITTER_EMAIL: "author@example.com",
};

function git(...args: string[]): void {
  const run = spawnSync("git", args, { cwd: root(), encoding: "utf8", env: gitEnvironment });
  if (run.status !== 0) throw new Error(`git ${args.join(" ")}: ${run.stderr}`);
}

function write(file: string, text: string): void {
  writeFileSync(join(root(), file), text);
}

function commit(message: string): void {
  git("add", "--all");
  git("commit", "--quiet", "--message", message);
}

/** Runs the check against `main`, from the root of the throwaway repository. */
function check(): { printed: string; status: number | null } {
  const run = spawnSync("sh", [checkScript, "main"], {
    cwd: root(),
    encoding: "utf8",
    env: gitEnvironment,
  });
  return { printed: run.stdout + run.stderr, status: run.status };
}

// main holds two migrations: the first shipped in the release v0.1.0, the second, the newest, in
// no release yet. The test works on a branch cut from main, as a pull request does.
beforeEach(() => {
  repository = realpathSync(mkdtempSync(join(tmpdir(), "comptoir-migrations-")));
  git("init", "--quiet", "--initial-branch", "main");
  mkdirSync(join(root(), MIGRATIONS), { recursive: true });
  write(FIRST, "CREATE TABLE example_note (id INTEGER PRIMARY KEY);\n");
  commit("Add the first migration");
  git("tag", "v0.1.0");
  write(SECOND, "CREATE TABLE example_tag (id INTEGER PRIMARY KEY);\n");
  commit("Add the second migration");
  git("switch", "--quiet", "--create", "change");
});

afterEach(() => {
  if (repository !== undefined) rmSync(repository, { recursive: true, force: true });
  repository = undefined;
});

const refusal = (line: string) => ({
  printed: `${line}\nA migration that may be applied somewhere never changes, and a new one comes after it: add a new migration, numbered above the newest.\n`,
  status: 1,
});

describe("the check of the migrations", () => {
  it("AC4: fails naming a migration a release contains that was edited", () => {
    write(FIRST, "CREATE TABLE example_note (id INTEGER PRIMARY KEY, text TEXT);\n");
    commit("Edit the first migration");

    expect(check()).toEqual(refusal(`migrations: ${FIRST} changed or removed`));
  });

  it("AC4: fails naming a migration a release contains that was removed", () => {
    git("rm", "--quiet", FIRST);
    commit("Remove the first migration");

    expect(check()).toEqual(refusal(`migrations: ${FIRST} changed or removed`));
  });

  it("AC4: fails on an edit not yet committed", () => {
    write(FIRST, "-- An example comment.\nCREATE TABLE example_note (id INTEGER PRIMARY KEY);\n");

    expect(check()).toEqual(refusal(`migrations: ${FIRST} changed or removed`));
  });

  it("AC4: fails naming the newest migration once a release contains it", () => {
    git("tag", "v0.2.0", "main");
    write(SECOND, "CREATE TABLE example_tag (id INTEGER PRIMARY KEY, name TEXT);\n");
    commit("Edit the second migration");

    expect(check()).toEqual(
      refusal(`migrations: ${SECOND} changed or removed, but it shipped in v0.2.0`),
    );
  });

  it("AC4: fails naming the newest migration a release contains, cut before the branch's base", () => {
    git("switch", "--quiet", "main");
    git("tag", "v0.2.0");
    write("notes.txt", "An example change that is not a migration.\n");
    commit("Change something else on main");
    git("switch", "--quiet", "--force-create", "change");
    write(SECOND, "CREATE TABLE example_tag (id INTEGER PRIMARY KEY, name TEXT);\n");
    commit("Edit the second migration");

    expect(check()).toEqual(
      refusal(`migrations: ${SECOND} changed or removed, but it shipped in v0.2.0`),
    );
  });

  it("AC4: fails naming a migration a release contains that was renamed", () => {
    const renamed = `${MIGRATIONS}/0001_create_example_notes.sql`;
    git("mv", FIRST, renamed);
    commit("Rename the first migration");

    expect(check()).toEqual({
      printed: [
        `migrations: ${FIRST} changed or removed`,
        `migrations: ${renamed} is new but not numbered above ${SECOND}, the newest of the base`,
        "A migration that may be applied somewhere never changes, and a new one comes after it: add a new migration, numbered above the newest.",
        "",
      ].join("\n"),
      status: 1,
    });
  });

  it("AC4: passes the newest migration edited while only a tag that is not a release contains it", () => {
    git("tag", "example-mark", "main");
    write(SECOND, "CREATE TABLE example_tag (id INTEGER PRIMARY KEY, name TEXT);\n");
    commit("Edit the second migration");

    expect(check()).toEqual({ printed: "", status: 0 });
  });

  it("AC4: passes a new migration, in silence", () => {
    write(THIRD, "ALTER TABLE example_note ADD COLUMN author TEXT;\n");
    commit("Add the third migration");

    expect(check()).toEqual({ printed: "", status: 0 });
  });

  it("AC4: fails naming a new migration numbered at or below the newest of the base", () => {
    const renumbered = `${MIGRATIONS}/0002_add_example_note_author.sql`;
    write(renumbered, "ALTER TABLE example_note ADD COLUMN author TEXT;\n");
    commit("Add a migration under a number already taken");

    expect(check()).toEqual(
      refusal(
        `migrations: ${renumbered} is new but not numbered above ${SECOND}, the newest of the base`,
      ),
    );
  });

  it("AC4: passes the newest migration edited while no release contains it, in silence", () => {
    write(SECOND, "CREATE TABLE example_tag (id INTEGER PRIMARY KEY, name TEXT);\n");
    commit("Edit the second migration");

    expect(check()).toEqual({ printed: "", status: 0 });
  });

  it("AC4: passes a branch cut before main shipped a new migration, in silence", () => {
    git("switch", "--quiet", "main");
    write(THIRD, "ALTER TABLE example_note ADD COLUMN author TEXT;\n");
    commit("Add the third migration on main");
    git("tag", "v0.2.0");
    git("switch", "--quiet", "change");

    expect(check()).toEqual({ printed: "", status: 0 });
  });

  it("fails in one line when there is no base to compare with", () => {
    git("branch", "--quiet", "--delete", "--force", "main");

    expect(check()).toEqual({
      printed: 'migrations: no "main" to compare with (fetch it first)\n',
      status: 1,
    });
  });
});
