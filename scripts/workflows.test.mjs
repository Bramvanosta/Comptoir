// node --test scripts/*.test.mjs (pnpm check:release)
//
// Every workflow of .github/workflows held to the rules that are not release.yml's own
// (release-workflow.test.mjs has those), after Ranch's: actions pinned to the commit of an exact
// release, checkouts without credentials, no `${{ }}` inside a script, write permissions on jobs
// only, no secret outside release.yml. Each rule comes with a mutation of the files it must catch.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, test } from "node:test";
import YAML from "yaml";

import { PINS } from "./fixtures/action-pins.mjs";

const REPO = join(import.meta.dirname, "..");
const WORKFLOWS = join(REPO, ".github", "workflows");
/** The workflows the rules read, by path. */
const FILES = Object.fromEntries(
  readdirSync(WORKFLOWS)
    .filter((f) => /\.ya?ml$/.test(f))
    .sort()
    .map((f) => [`.github/workflows/${f}`, readFileSync(join(WORKFLOWS, f), "utf8")]),
);
const workflowsOf = (files) =>
  Object.entries(files).map(([path, text]) => ({ path, text, wf: YAML.parse(text) }));
const stepsOf = (files) =>
  workflowsOf(files).flatMap(({ path, wf }) =>
    Object.entries(wf.jobs).flatMap(([job, j]) =>
      (j.steps ?? []).map((s) => ({ where: `${path} › ${job}`, ...s })),
    ),
  );
/** A GitHub expression as a workflow writes it: `${{ <e> }}`. */
const expr = (e) => `\${{ ${e} }}`;

const RULES = {
  "every action is pinned to the commit of an exact release, the tag beside it, and is a known one":
    (files) => {
      const p = [];
      const used = new Set();
      for (const [path, text] of Object.entries(files)) {
        for (const line of text.split("\n").filter((l) => /^\s*-?\s*uses:/.test(l))) {
          const m =
            /uses:\s*([\w.-]+\/[\w.-]+)(?:\/[\w.-]+)*@([0-9a-f]{40})\s+#\s+(v\d+\.\d+\.\d+)\s*$/.exec(
              line,
            );
          if (!m) p.push(`${path}: not pinned to an exact release: ${line.trim()}`);
          else if (JSON.stringify(PINS[m[1]]) !== JSON.stringify([m[2], m[3]]))
            p.push(`${path}: unexpected pin: ${line.trim()}`);
          else used.add(m[1]);
        }
      }
      for (const a of Object.keys(PINS))
        if (!used.has(a)) p.push(`${a} is pinned but used nowhere`);
      return p;
    },

  "every checkout keeps no credential": (files) =>
    stepsOf(files)
      .filter(
        (s) => s.uses?.startsWith("actions/checkout@") && s.with?.["persist-credentials"] !== false,
      )
      .map((s) => `${s.where}: persist-credentials`),

  "no ${{ }} inside a script: values come through env": (files) =>
    stepsOf(files)
      .filter((s) => s.run?.includes("${{"))
      .map((s) => `${s.where} › ${s.name ?? s.id}: \${{ in run`),

  "the workflow reads by default; a write permission belongs to the job that needs it": (files) =>
    workflowsOf(files).flatMap(({ path, wf }) =>
      JSON.stringify(wf.permissions) === JSON.stringify({ contents: "read" })
        ? []
        : [`${path}: ${JSON.stringify(wf.permissions)}`],
    ),

  "no secret outside release.yml, and the job token as github.token": (files) =>
    workflowsOf(files).flatMap(({ path, text }) => {
      const p = [];
      if (path !== ".github/workflows/release.yml" && /\bsecrets\s*[.[]/.test(text))
        p.push(`${path} reads a secret`);
      if (/\bsecrets\s*(?:\.\s*GITHUB_TOKEN|\[\s*['"]GITHUB_TOKEN)/.test(text))
        p.push(`${path}: secrets.GITHUB_TOKEN`);
      return p;
    }),
};

const mutate = (path, from, to) => (files) => {
  assert.ok(
    files[path].includes(from),
    `${path}: "${from}" is not there any more, update the mutation`,
  );
  files[path] = files[path].replace(from, to);
};
const MUTATIONS = {
  "every action is pinned to the commit of an exact release, the tag beside it, and is a known one":
    mutate(
      ".github/workflows/ci.yml",
      "949feb2413d6458794dcd2491c4babbbce0c15c1 # v7.1.0",
      "949feb2413d6458794dcd2491c4babbbce0c15c1 # v7",
    ),
  "every checkout keeps no credential": mutate(
    ".github/workflows/ci.yml",
    "persist-credentials: false",
    "persist-credentials: true",
  ),
  "no ${{ }} inside a script: values come through env": mutate(
    ".github/workflows/ci.yml",
    "run: pnpm check:format\n",
    `run: pnpm check:format ${expr("github.head_ref")}\n`,
  ),
  "the workflow reads by default; a write permission belongs to the job that needs it": mutate(
    ".github/workflows/ci.yml",
    "permissions:\n  contents: read\n",
    "permissions:\n  contents: read\n  actions: write\n",
  ),
  "no secret outside release.yml, and the job token as github.token": mutate(
    ".github/workflows/ci.yml",
    `BASE_REF: ${expr("github.base_ref")}`,
    `BASE_REF: ${expr("secrets.BASE_REF")}`,
  ),
};

describe("every workflow: its rules, each caught by its mutation", () => {
  for (const [name, rule] of Object.entries(RULES)) {
    test(name, () => {
      assert.deepEqual(rule(FILES), []);
      const files = { ...FILES };
      MUTATIONS[name](files);
      assert.notDeepEqual(rule(files), [], `the mutation of "${name}" went unnoticed`);
    });
  }

  test("every rule has its mutation, and only rules have one", () => {
    assert.deepEqual(Object.keys(MUTATIONS).sort(), Object.keys(RULES).sort());
  });

  test("a secret named in its bracket form is caught too", () => {
    const rule = RULES["no secret outside release.yml, and the job token as github.token"];
    const ci = ".github/workflows/ci.yml";
    const mutated = (to) =>
      rule({ ...FILES, [ci]: FILES[ci].replace(`BASE_REF: ${expr("github.base_ref")}`, to) });
    assert.notDeepEqual(mutated(`BASE_REF: ${expr("secrets['BASE_REF']")}`), []);
    const release = ".github/workflows/release.yml";
    const token = `GH_TOKEN: ${expr("github.token")}`;
    assert.ok(FILES[release].includes(token));
    assert.notDeepEqual(
      rule({
        ...FILES,
        [release]: FILES[release].replace(token, `GH_TOKEN: ${expr("secrets['GITHUB_TOKEN']")}`),
      }),
      [],
    );
  });

  test("the rules read every workflow there is", () => {
    assert.deepEqual(Object.keys(FILES), [
      ".github/workflows/ci.yml",
      ".github/workflows/release.yml",
    ]);
  });

  test("the pins: a moved tag, a short tag, a branch or a local action is caught", () => {
    const pin =
      RULES[
        "every action is pinned to the commit of an exact release, the tag beside it, and is a known one"
      ];
    const release = ".github/workflows/release.yml";
    const mutated = (from, to) => pin({ ...FILES, [release]: FILES[release].replace(from, to) });
    assert.notDeepEqual(mutated("# v8.0.2", "# v8.0.3"), []);
    assert.notDeepEqual(mutated("# v8.0.2", "# v8"), []);
    assert.notDeepEqual(
      mutated(
        "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2",
        "actions/download-artifact@v8",
      ),
      [],
    );
    assert.notDeepEqual(
      mutated(
        "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2",
        "./.github/actions/download",
      ),
      [],
    );
  });
});
