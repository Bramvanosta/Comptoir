import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it } from "vitest";

const quietScript = fileURLToPath(new URL("../../../../scripts/quiet.sh", import.meta.url));
const recorded = (name: string): string =>
  readFileSync(new URL(`./recorded/${name}`, import.meta.url), "utf8");

// What cargo exits with when a check fails.
const CARGO_FAILURE = 101;

let folder: string | undefined;

afterEach(() => {
  if (folder !== undefined) rmSync(folder, { recursive: true, force: true });
  folder = undefined;
});

/**
 * Runs scripts/quiet.sh, from a folder of the test that stands for the root of the repository,
 * over a command that prints a recorded output of cargo and fails as cargo does. The recording
 * names that root `{root}`.
 */
function reduce(name: string): { printed: string; status: number | null } {
  folder = realpathSync(mkdtempSync(join(tmpdir(), "comptoir-quiet-")));
  const output = join(folder, "cargo-output.txt");
  writeFileSync(output, recorded(name).replaceAll("{root}", folder));
  const run = spawnSync(
    "sh",
    [quietScript, "sh", "-c", `cat "$1"; exit ${CARGO_FAILURE}`, "sh", output],
    { cwd: folder, encoding: "utf8", env: { ...process.env, npm_lifecycle_event: "check:rust" } },
  );
  return { printed: run.stdout + run.stderr, status: run.status };
}

describe("the output of cargo, reduced", () => {
  it("AC2: keeps the file, the line and the difference of a badly formatted file", () => {
    expect(reduce("cargo-fmt.txt")).toEqual({
      printed: [
        "Diff in src-tauri/crates/kernel/src/clock.rs:5:",
        "     /// The time now.",
        "     fn now(&self) -> DateTime<Utc>;",
        " }",
        "-pub fn  example( ) -> u8 { 1 }",
        "+pub fn example() -> u8 {",
        "+    1",
        "+}",
        "",
      ].join("\n"),
      status: CARGO_FAILURE,
    });
  });

  it("AC2: keeps the message and the place of each clippy warning, without excerpt or summary", () => {
    expect(reduce("cargo-clippy.txt")).toEqual({
      printed: [
        "error: function `example` is never used",
        "  --> src-tauri/crates/kernel/src/clock.rs:10:8",
        "error: unneeded `return` statement",
        "  --> src-tauri/crates/kernel/src/clock.rs:12:5",
        "help: remove `return`",
        "",
      ].join("\n"),
      status: CARGO_FAILURE,
    });
  });

  it("AC2: keeps the test, the place and the message of a failing test, without progress", () => {
    expect(reduce("cargo-test.txt")).toEqual({
      printed: [
        "---- clock::tests::an_example_that_fails stdout ----",
        "thread 'clock::tests::an_example_that_fails' (49020179) panicked at src-tauri/crates/kernel/src/clock.rs:13:9:",
        "assertion `left == right` failed: an example value",
        "  left: 2",
        " right: 3",
        "",
      ].join("\n"),
      status: CARGO_FAILURE,
    });
  });

  it("keeps the test, the place and the message of a test failing under cargo-nextest", () => {
    expect(reduce("cargo-nextest.txt")).toEqual({
      printed: [
        "        FAIL [   0.003s] (2/2) comptoir-kernel clock::tests::an_example_that_fails",
        "        FAIL [   0.003s] (2/2) comptoir-kernel clock::tests::an_example_that_fails",
        "    thread 'clock::tests::an_example_that_fails' (2514) panicked at src-tauri/crates/kernel/src/clock.rs:13:9:",
        "    assertion `left == right` failed: an example value",
        "      left: 2",
        "     right: 3",
        "",
      ].join("\n"),
      status: CARGO_FAILURE,
    });
  });
});
