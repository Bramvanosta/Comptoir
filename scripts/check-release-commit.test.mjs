// node --test scripts/*.test.mjs (pnpm check:release)
//
// scripts/check-release-commit.sh against a `gh` that answers what the test gives it (GitHub's
// comparison of main with the commit, then the runs of ci.yml one call after the other) and a
// `sleep` that returns at once: never the real GitHub.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, describe, test } from "node:test";

import { fakeBin } from "./fixtures/fake-tools.mjs";

const SCRIPT = join(import.meta.dirname, "check-release-commit.sh");
const SHA = "0123456789abcdef0123456789abcdef01234567";
const URL = "https://github.com/example/salon/actions/runs/1";
const tmp = mkdtempSync(join(tmpdir(), "check-release-commit-"));
after(() => rmSync(tmp, { recursive: true, force: true }));
let n = 0;

/**
 * The check run with GitHub answering `compare` for the comparison and `runs`, one per call of
 * `gh run list`, the last repeated: each `"<status> <conclusion>"`, or `null` for no run.
 */
function check({ compare, runs = [] }, env = {}) {
  const dir = join(tmp, `case-${n++}`);
  mkdirSync(dir);
  const fakes = fakeBin(dir, {
    gh: `
if (argv[0] === "api") { console.log(${JSON.stringify(compare)}); process.exit(0) }
const runs = ${JSON.stringify(runs)}
const count = path.join(state, "runs")
const i = fs.existsSync(count) ? Number(fs.readFileSync(count, "utf8")) : 0
fs.writeFileSync(count, String(i + 1))
const run = runs[Math.min(i, runs.length - 1)]
if (run) console.log(run + " ${URL}")`,
    sleep: "",
  });
  const r = spawnSync("/bin/bash", [SCRIPT, SHA], {
    encoding: "utf8",
    env: { PATH: fakes.path(), GH_REPO: "example/salon", ...env },
  });
  const gh = fakes.calls().filter((c) => c.tool === "gh");
  return { ...r, gh, sleeps: fakes.calls().filter((c) => c.tool === "sleep").length };
}

describe("check-release-commit.sh", () => {
  for (const compare of ["identical", "behind"]) {
    test(`a commit of main (${compare}) whose CI on main passed is let through`, () => {
      const r = check({ compare, runs: ["completed success"] });
      assert.equal(r.status, 0, r.stdout + r.stderr);
      assert.match(r.stdout, new RegExp(`release: ${SHA} is on main`));
      assert.match(r.stdout, new RegExp(`release: CI passed on ${SHA} \\(${URL}\\)`));
      assert.deepEqual(r.gh[0].argv, [
        "api",
        `repos/example/salon/compare/main...${SHA}`,
        "--jq",
        ".status",
      ]);
      assert.deepEqual(r.gh[1].argv.slice(0, 11), [
        "run",
        "list",
        "--workflow",
        "ci.yml",
        "--branch",
        "main",
        "--event",
        "push",
        "--commit",
        SHA,
        "--limit",
      ]);
    });
  }

  for (const compare of ["ahead", "diverged"]) {
    test(`a commit that is not on main (${compare}) stops before its CI is read`, () => {
      const r = check({ compare, runs: ["completed success"] });
      assert.equal(r.status, 1);
      assert.match(
        r.stdout,
        new RegExp(
          `::error::${SHA} is not on main \\(compare: ${compare}\\)\\. Tag a commit of main\\.`,
        ),
      );
      assert.equal(r.gh.length, 1);
    });
  }

  for (const conclusion of ["failure", "cancelled", "timed_out"]) {
    test(`a commit of main whose CI on main ended ${conclusion} stops and names the run`, () => {
      const r = check({ compare: "identical", runs: [`completed ${conclusion}`] });
      assert.equal(r.status, 1);
      assert.match(
        r.stdout,
        new RegExp(`::error::CI did not pass on ${SHA} \\(${conclusion}\\): ${URL}`),
      );
    });
  }

  test("a CI still running is waited for, then let through once it passed", () => {
    const r = check({
      compare: "identical",
      runs: ["queued ", "in_progress ", "completed success"],
    });
    assert.equal(r.status, 0, r.stdout + r.stderr);
    assert.match(r.stdout, /CI on .* is queued, waiting\n.*CI on .* is in_progress, waiting\n/);
    assert.equal(r.sleeps, 2);
  });

  test("a CI still running past the wait stops and says to re-run", () => {
    const r = check({ compare: "identical", runs: ["in_progress "] }, { WAIT_MINUTES: "0" });
    assert.equal(r.status, 1);
    assert.match(
      r.stdout,
      /::error::CI on .* is not done \(in_progress\) after 0 min: re-run this job once it is\./,
    );
  });

  test("a commit whose push to main ran no CI stops and says so", () => {
    const r = check({ compare: "identical", runs: [null] }, { WAIT_MINUTES: "0" });
    assert.equal(r.status, 1);
    assert.match(r.stdout, /::error::No run of ci\.yml for a push of .* to main after 0 min/);
  });

  test("without a commit it stops with its usage", () => {
    const r = spawnSync("/bin/bash", [SCRIPT], {
      encoding: "utf8",
      env: { PATH: "/usr/bin:/bin" },
    });
    assert.equal(r.status, 1);
    assert.match(r.stderr, /usage: check-release-commit\.sh <sha>/);
  });
});
