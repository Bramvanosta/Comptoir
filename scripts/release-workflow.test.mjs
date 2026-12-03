// node --test scripts/*.test.mjs (pnpm check:release)
//
// .github/workflows/release.yml read as data and held to the rules of docs/releasing.md ("What the
// workflow trusts"), after Ranch's: no secret, variable, token or environment where dependency
// code runs, the secrets seen as present or not and only in the job `release`, the job token only
// in the steps that call gh, Node 24 in the jobs that run this repository's scripts, the packed
// application checked against the build's sha256 before it is attached. Each rule is a function of
// the parsed workflow and comes with a mutation of the workflow it must catch, so a rule that stops
// biting fails here too. Then the step scripts themselves, run in bash against stand-ins (gh,
// plutil, lipo), never the real GitHub. The generic rules of every workflow (pinned actions,
// checkouts without credentials, no `${{ }}` inside a script) are workflows.test.mjs's.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { after, describe, test } from "node:test";
import YAML from "yaml";

import { fakeBin } from "./fixtures/fake-tools.mjs";
import { SETS } from "./release-preflight.mjs";

const REPO = join(import.meta.dirname, "..");
const raw = readFileSync(join(REPO, ".github", "workflows", "release.yml"), "utf8");
const WF = YAML.parse(raw);
const tmp = mkdtempSync(join(tmpdir(), "release-workflow-"));
after(() => rmSync(tmp, { recursive: true, force: true }));
let n = 0;
const fresh = (name) => {
  const d = join(tmp, `${name}-${n++}`);
  mkdirSync(d, { recursive: true });
  return d;
};
const sha256 = (data) => createHash("sha256").update(data).digest("hex");
/** A GitHub expression as the workflow writes it: `${{ <e> }}`. */
const expr = (e) => `\${{ ${e} }}`;

const BUILD = "build-macos";
const JOBS = ["release", BUILD, "attach", "publish"];
/** Build or dependency code: what only the build job may run. */
const BUILD_TOOL =
  /(?:^|[\s;|&(])(?:pnpm|npm|npx|corepack|cargo|rustup|rustc|brew|tauri|lipo|xcodebuild|make|curl|pip|pip3)\s/m;
/** A secret or a variable named in any form, `secrets.X` as `secrets['X']`. */
const READS_SECRET = /\bsecrets\b/;
const READS_SECRET_OR_VARIABLE = /\b(?:secrets|vars)\b/;
/** A job or a step as JSON, without the names written for a reader, where these words may stand. */
const asData = (value) => JSON.stringify(value, (key, v) => (key === "name" ? undefined : v));
/** The permissions of each job, exactly. */
const PERMISSIONS = {
  release: { contents: "write", actions: "read" },
  [BUILD]: { contents: "read" },
  attach: { contents: "write", "id-token": "write", attestations: "write" },
  publish: { contents: "write" },
};
const CALLS_GH = /(?:^|[\s;|&($])gh\s/m;
const SECRET_PRESENCE = /^\$\{\{ secrets\.([A-Z0-9_]+) != '' \}\}$/;
const usesToken = (s) =>
  Object.values(s.env ?? {}).some((v) => /github\.token|secrets\.GITHUB_TOKEN/.test(String(v)));

const stepsOf = (wf) =>
  Object.entries(wf.jobs).flatMap(([job, j]) => (j.steps ?? []).map((s) => ({ job, ...s })));
const label = (s) => `${s.job} › ${s.name ?? s.uses ?? s.id}`;
const step = (wf, job, name) => {
  const s = wf.jobs[job].steps.find((x) => x.name === name);
  if (!s) throw new Error(`no step "${name}" in ${job}`);
  return s;
};
/** A step's script and the repository scripts it runs, as one text. */
const scriptOf = (s) =>
  [
    s.run ?? "",
    ...[...(s.run ?? "").matchAll(/(?:bash|node) (scripts\/[\w.-]+\.(?:sh|mjs))/g)].map((m) =>
      readFileSync(join(REPO, m[1]), "utf8"),
    ),
  ].join("\n");
const index = (wf, job, name) => wf.jobs[job].steps.findIndex((s) => (s.name ?? s.uses) === name);

/** The rules: each returns its problems (none: the workflow keeps it). */
const RULES = {
  "a pushed v* tag is the only trigger": (wf) =>
    JSON.stringify(wf.on) === JSON.stringify({ push: { tags: ["v*"] } })
      ? []
      : [`on: ${JSON.stringify(wf.on)}`],

  "reads by default; each job holds exactly its permissions, the build reads only": (wf) => {
    const p = [];
    if (JSON.stringify(wf.permissions) !== JSON.stringify({ contents: "read" }))
      p.push("workflow permissions");
    for (const name of new Set([...Object.keys(wf.jobs), ...Object.keys(PERMISSIONS)])) {
      const got = wf.jobs[name]?.permissions;
      if (JSON.stringify(got) !== JSON.stringify(PERMISSIONS[name]))
        p.push(`${name}: permissions ${JSON.stringify(got)}`);
    }
    return p;
  },

  "the build job holds no secret, no variable, no token, no environment": (wf) => {
    const j = wf.jobs[BUILD];
    if (!j) return [`no job ${BUILD}`];
    const p = [];
    if (READS_SECRET_OR_VARIABLE.test(asData(j)) || /github\.token/.test(asData(j)))
      p.push(`${BUILD} reads a secret, a variable or the token`);
    if (j.environment) p.push(`${BUILD} has an environment`);
    if (READS_SECRET_OR_VARIABLE.test(asData(wf.env ?? {}))) p.push("workflow env");
    return p;
  },

  "environment: release on the job release alone": (wf) => {
    const got = Object.entries(wf.jobs)
      .filter(([, j]) => j.environment)
      .map(([k, j]) => `${k}:${JSON.stringify(j.environment)}`);
    return JSON.stringify(got) === JSON.stringify(['release:"release"'])
      ? []
      : [`environments: ${got}`];
  },

  "a secret is read only as present or not, in a step's env of the job release": (wf) => {
    const p = [];
    if (READS_SECRET.test(asData(wf.env ?? {}))) p.push("workflow env");
    for (const [name, j] of Object.entries(wf.jobs)) {
      const { steps, ...rest } = j;
      if (READS_SECRET.test(asData(rest))) p.push(`${name}: outside a step`);
    }
    for (const s of stepsOf(wf)) {
      const { env, ...rest } = s;
      if (READS_SECRET.test(asData(rest))) p.push(`${label(s)}: outside env`);
      for (const [k, v] of Object.entries(env ?? {})) {
        if (!READS_SECRET.test(String(v))) continue;
        if (!SECRET_PRESENCE.test(String(v))) p.push(`${label(s)} ${k}: a value`);
        if (s.job !== "release") p.push(`${label(s)} ${k}: outside the job release`);
      }
    }
    if (/toJSON\(secrets\)/i.test(raw)) p.push("toJSON(secrets)");
    return p;
  },

  "the job token only in the steps that call gh, never in the build job": (wf) => {
    const p = [];
    for (const s of stepsOf(wf)) {
      const gh = CALLS_GH.test(scriptOf(s));
      if (usesToken(s) !== gh) p.push(`${label(s)}: token ${usesToken(s)}, calls gh ${gh}`);
      if (usesToken(s) && s.job === BUILD) p.push(`${label(s)}: token in ${BUILD}`);
    }
    for (const j of Object.values(wf.jobs))
      if (/github\.token/.test(JSON.stringify(j.env ?? {}))) p.push("a token in a job's env");
    return p;
  },

  "no build tool outside the build job": (wf) =>
    stepsOf(wf)
      .filter((s) => s.job !== BUILD && BUILD_TOOL.test(s.run ?? ""))
      .map((s) => `${label(s)} runs a build tool`),

  "Node 24 in the jobs that run this repository's scripts, the build alone on .node-version": (
    wf,
  ) => {
    const p = [];
    for (const [name, j] of Object.entries(wf.jobs)) {
      const steps = j.steps ?? [];
      const setups = steps.filter((s) => s.uses?.startsWith("actions/setup-node@"));
      const first = steps.findIndex((s) => /(?:^|[\s;|&(])node\s/m.test(s.run ?? ""));
      const want =
        name === BUILD
          ? { "node-version-file": ".node-version", "package-manager-cache": false }
          : { "node-version": 24, "package-manager-cache": false };
      if (first < 0 && name !== BUILD) {
        if (setups.length) p.push(`${name}: sets up a Node it does not run`);
        continue;
      }
      if (setups.length !== 1) p.push(`${name}: ${setups.length} setups of Node`);
      else if (JSON.stringify(setups[0].with) !== JSON.stringify(want))
        p.push(`${name}: Node ${JSON.stringify(setups[0].with)}`);
      else if (steps.indexOf(setups[0]) > first) p.push(`${name}: node runs before its setup`);
    }
    return p;
  },

  "the build: universal, the application bundle alone, Cargo.lock exactly, every package afresh": (
    wf,
  ) => {
    const steps = wf.jobs[BUILD]?.steps ?? [];
    const runs = steps.map((s) => s.run ?? "").join("\n");
    const p = [];
    const builds = runs
      .split("\n")
      .filter((l) => /pnpm tauri /.test(l))
      .map((l) => l.trim());
    if (
      JSON.stringify(builds) !==
      JSON.stringify([
        "pnpm tauri build --target universal-apple-darwin --no-bundle -- --locked",
        "pnpm tauri bundle --target universal-apple-darwin --features desktop --bundles app",
      ])
    )
      p.push(`the build: ${builds}`);
    const merge =
      /lipo -create -output "\$T\/universal-apple-darwin\/release\/comptoir-mcp" \\\n\s*"\$T\/aarch64-apple-darwin\/release\/comptoir-mcp" \\\n\s*"\$T\/x86_64-apple-darwin\/release\/comptoir-mcp"\n\s*pnpm tauri bundle/;
    if (!merge.test(runs)) p.push("the other binary is not merged before the bundle");
    if (!/^pnpm install --frozen-lockfile$/m.test(runs)) p.push("no frozen install");
    if (!/rustup target add aarch64-apple-darwin x86_64-apple-darwin/.test(runs))
      p.push("the two targets");
    if (steps.some((s) => s.uses?.startsWith("actions/cache@"))) p.push("a cache");
    for (const s of steps.filter((x) => x.uses?.startsWith("pnpm/action-setup@")))
      if (s.with?.cache !== undefined && s.with.cache !== false) p.push("the pnpm store cached");
    if (wf.jobs[BUILD]?.["runs-on"] !== "macos-15")
      p.push(`runs on ${wf.jobs[BUILD]?.["runs-on"]}`);
    const check = steps.findIndex((s) => s.name === "Check that it is universal");
    const pack = steps.findIndex((s) => s.id === "pack");
    const run = steps[check]?.run ?? "";
    if (
      check < 0 ||
      pack < check ||
      !run.includes('for f in "$APP"/Contents/MacOS/*; do') ||
      !run.includes('if ! lipo "$f" -verify_arch x86_64 arm64; then') ||
      /x86_64 arm64"/.test(run)
    )
      p.push("no check of the two architectures of every binary, in any order, before the pack");
    return p;
  },

  "the job release checks the tag, the commit and the secrets before it creates the release, and every job waits for it":
    (wf) => {
      const p = [];
      const order = [
        "Version",
        "On main, with a green CI",
        "What is configured",
        "Create the release (draft)",
      ].map((name) => index(wf, "release", name));
      if (!order.every((at, i) => at >= 0 && (i === 0 || at > order[i - 1])))
        p.push(`release: the steps in order ${order}`);
      if (
        !/bash scripts\/check-release-commit\.sh "\$GITHUB_SHA"/.test(
          step(wf, "release", "On main, with a green CI").run,
        )
      )
        p.push("the commit is not checked");
      const want = {
        release: undefined,
        [BUILD]: "release",
        attach: ["release", BUILD],
        publish: ["release", "attach"],
      };
      const got = Object.fromEntries(Object.entries(wf.jobs).map(([k, j]) => [k, j.needs]));
      if (JSON.stringify(got) !== JSON.stringify(want)) p.push(`needs: ${JSON.stringify(got)}`);
      return p;
    },

  "the attach job checks the build's sha256 before it attaches anything": (wf) => {
    const p = [];
    const b = wf.jobs[BUILD];
    if (b?.outputs?.sha256 !== expr("steps.pack.outputs.sha256"))
      p.push(`${BUILD}: no sha256 output`);
    const pack = b?.steps.find((s) => s.id === "pack")?.run ?? "";
    if (
      !pack.includes(`echo "sha256=$(shasum -a 256 "$A/$F" | cut -d' ' -f1)" >> "$GITHUB_OUTPUT"`)
    )
      p.push(`${BUILD}: the sha256 is not the packed file's`);
    const steps = wf.jobs.attach?.steps ?? [];
    const i = steps.findIndex((s) => s.env?.SHA256 === expr(`needs.${BUILD}.outputs.sha256`));
    const run = steps[i]?.run ?? "";
    if (i < 0 || !run.includes("shasum -a 256 -c") || !/grep -Eqx '\[0-9a-f\]\{64\}'/.test(run))
      p.push("attach: no check of the sha256");
    const download = steps.findIndex((s) => s.uses?.startsWith("actions/download-artifact@"));
    const attach = index(wf, "attach", "Attach to the release");
    if (!(download >= 0 && download < i && i < attach))
      p.push("attach: the check is not between download and attach");
    return p;
  },

  "attestations: the OIDC token in attach alone, minted after the files are attached, for what ships":
    (wf) => {
      const p = [];
      for (const [name, j] of Object.entries(wf.jobs)) {
        const oidc = Object.keys(j.permissions ?? {}).filter(
          (k) => k === "id-token" || k === "attestations",
        );
        if (name === "attach") {
          if (
            JSON.stringify(j.permissions) !==
            JSON.stringify({ contents: "write", "id-token": "write", attestations: "write" })
          )
            p.push(`attach: ${JSON.stringify(j.permissions)}`);
        } else if (oidc.length) p.push(`${name}: ${oidc}`);
      }
      const steps = wf.jobs.attach?.steps ?? [];
      const attest = steps.findIndex((s) => s.uses?.startsWith("actions/attest-build-provenance@"));
      if (attest < 0 || attest < index(wf, "attach", "Attach to the release"))
        p.push("attest after the attach step");
      if (
        steps[attest]?.with?.["subject-checksums"] !==
        `${expr("runner.temp")}/release/macos/SHA256SUMS-macos.txt`
      )
        p.push("the subjects are not the attached files");
      if (stepsOf(wf).filter((s) => s.uses?.startsWith("actions/attest")).length !== 1)
        p.push("one attestation step");
      return p;
    },
};

const clone = () => structuredClone(WF);
/** For each rule, a workflow that breaks it (and the rule must say so). */
const MUTATIONS = {
  "a pushed v* tag is the only trigger": (wf) => {
    wf.on.pull_request = null;
  },
  "reads by default; each job holds exactly its permissions, the build reads only": (wf) => {
    wf.jobs.publish.permissions.actions = "write";
  },
  "the build job holds no secret, no variable, no token, no environment": (wf) => {
    step(wf, BUILD, "Build the application").env = {
      APPLE_SIGNING_IDENTITY: expr("vars.APPLE_SIGNING_IDENTITY"),
    };
  },
  "environment: release on the job release alone": (wf) => {
    wf.jobs.publish.environment = "release";
  },
  "a secret is read only as present or not, in a step's env of the job release": (wf) => {
    step(wf, "attach", "Attach to the release").env.APPLE_API_KEY = expr(
      "secrets.APPLE_API_KEY != ''",
    );
  },
  "the job token only in the steps that call gh, never in the build job": (wf) => {
    step(wf, "release", "Version").env = { GH_TOKEN: expr("github.token") };
  },
  "no build tool outside the build job": (wf) => {
    step(wf, "attach", "Attach to the release").run += "\npnpm install --frozen-lockfile\n";
  },
  "Node 24 in the jobs that run this repository's scripts, the build alone on .node-version": (
    wf,
  ) => {
    wf.jobs.release.steps.find((s) => s.uses?.startsWith("actions/setup-node@")).with = {
      "node-version-file": ".node-version",
    };
  },
  "the build: universal, the application bundle alone, Cargo.lock exactly, every package afresh": (
    wf,
  ) => {
    const s = step(wf, BUILD, "Build the application");
    s.run = s.run.replace(" --target universal-apple-darwin", "");
  },
  "the job release checks the tag, the commit and the secrets before it creates the release, and every job waits for it":
    (wf) => {
      const steps = wf.jobs.release.steps;
      const create = steps.splice(index(wf, "release", "Create the release (draft)"), 1)[0];
      steps.splice(index(wf, "release", "On main, with a green CI"), 0, create);
    },
  "the attach job checks the build's sha256 before it attaches anything": (wf) => {
    const s = step(wf, "attach", "The build job's application");
    s.run = s.run.replace(`(cd "$D" && echo "$SHA256  $F" | shasum -a 256 -c)`, "true");
  },
  "attestations: the OIDC token in attach alone, minted after the files are attached, for what ships":
    (wf) => {
      wf.jobs[BUILD].permissions["id-token"] = "write";
    },
};

describe("release.yml: its rules, each caught by its mutation", () => {
  for (const [name, rule] of Object.entries(RULES)) {
    test(name, () => {
      assert.deepEqual(rule(WF), []);
      const wf = clone();
      MUTATIONS[name](wf);
      assert.notDeepEqual(rule(wf), [], `the mutation of "${name}" went unnoticed`);
    });
  }

  test("every rule has its mutation, and only rules have one", () => {
    assert.deepEqual(Object.keys(MUTATIONS).sort(), Object.keys(RULES).sort());
  });

  test("the jobs are the four of this release, the signature, the DMG and the feed to come", () => {
    assert.deepEqual(Object.keys(WF.jobs), JOBS);
  });

  test("more mutations the build and secret rules catch", () => {
    const cases = [
      [
        "the build job holds no secret, no variable, no token, no environment",
        (wf) => {
          wf.jobs[BUILD].environment = "release";
        },
      ],
      [
        "the build job holds no secret, no variable, no token, no environment",
        (wf) => {
          step(wf, BUILD, "Pack the application").env.KEY = expr("secrets.APPLE_API_KEY_P8");
        },
      ],
      [
        "a secret is read only as present or not, in a step's env of the job release",
        (wf) => {
          step(wf, "release", "What is configured").env.HAS_APPLE_TEAM_ID =
            expr("secrets.APPLE_TEAM_ID");
        },
      ],
      [
        "a secret is read only as present or not, in a step's env of the job release",
        (wf) => {
          wf.jobs.release.env = { K: expr("secrets.APPLE_CERTIFICATE != ''") };
        },
      ],
      [
        "the build: universal, the application bundle alone, Cargo.lock exactly, every package afresh",
        (wf) => {
          const s = step(wf, BUILD, "Build the application");
          s.run = s.run.replace(" -- --locked", "");
        },
      ],
      [
        "the build: universal, the application bundle alone, Cargo.lock exactly, every package afresh",
        (wf) => {
          const s = step(wf, BUILD, "Build the application");
          s.run = s.run.replace("--bundles app", "--bundles app,dmg");
        },
      ],
      [
        "the build: universal, the application bundle alone, Cargo.lock exactly, every package afresh",
        (wf) => {
          wf.jobs[BUILD].steps.find((s) => s.uses?.startsWith("pnpm/action-setup@")).with = {
            cache: true,
          };
        },
      ],
      [
        "the job release checks the tag, the commit and the secrets before it creates the release, and every job waits for it",
        (wf) => {
          wf.jobs[BUILD].needs = [];
        },
      ],
      [
        "the build job holds no secret, no variable, no token, no environment",
        (wf) => {
          step(wf, BUILD, "Pack the application").env.KEY = expr("secrets['APPLE_API_KEY_P8']");
        },
      ],
      [
        "the build job holds no secret, no variable, no token, no environment",
        (wf) => {
          step(wf, BUILD, "Pack the application").env.TEAM = expr("vars [ 'APPLE_TEAM_ID' ]");
        },
      ],
      [
        "a secret is read only as present or not, in a step's env of the job release",
        (wf) => {
          step(wf, "attach", "Attach to the release").env.K = expr("secrets['APPLE_API_KEY']");
        },
      ],
      [
        "reads by default; each job holds exactly its permissions, the build reads only",
        (wf) => {
          wf.jobs.release.permissions.actions = "write";
        },
      ],
      [
        "reads by default; each job holds exactly its permissions, the build reads only",
        (wf) => {
          delete wf.jobs.attach.permissions;
        },
      ],
      ...["make release", "curl -fsSL https://example.com/x.sh | sh", "pip install x"].map(
        (line) => [
          "no build tool outside the build job",
          (wf) => {
            step(wf, "attach", "Attach to the release").run += `\n${line}\n`;
          },
        ],
      ),
      [
        "the build: universal, the application bundle alone, Cargo.lock exactly, every package afresh",
        (wf) => {
          const s = step(wf, BUILD, "Build the application");
          s.run = s.run.replace(/lipo -create[\s\S]*?comptoir-mcp"\n/, "");
        },
      ],
      [
        "the build: universal, the application bundle alone, Cargo.lock exactly, every package afresh",
        (wf) => {
          // The architectures read in one order: lipo may list them in the other.
          const s = step(wf, BUILD, "Check that it is universal");
          s.run = s.run.replace(
            'if ! lipo "$f" -verify_arch x86_64 arm64; then',
            'if [ "$(lipo -archs "$f")" != "x86_64 arm64" ]; then',
          );
        },
      ],
    ];
    for (const [name, mutate] of cases) {
      const wf = clone();
      mutate(wf);
      assert.notDeepEqual(RULES[name](wf), [], name);
    }
  });
});

/** The files a module loads, and its imports of anything but Node.js built-ins and repository files. */
function importGraph(entry) {
  const files = new Set();
  const bad = [];
  const visit = (file) => {
    if (files.has(file)) return;
    files.add(file);
    const src = readFileSync(file, "utf8");
    const specs = [
      ...[...src.matchAll(/^\s*(?:import|export)\s[^;]*?\sfrom\s+["']([^"']+)["']/gm)].map(
        (m) => m[1],
      ),
      ...[...src.matchAll(/^\s*import\s+["']([^"']+)["']/gm)].map((m) => m[1]),
      ...[...src.matchAll(/\b(?:import|require)\(\s*["']([^"']+)["']\s*\)/g)].map((m) => m[1]),
    ];
    for (const m of src.matchAll(/\b(?:import|require)\(\s*(?!["'])([^)]*)\)/g))
      bad.push(`${relative(REPO, file)}: ${m[0]}`);
    if (/\bcreateRequire\b/.test(src)) bad.push(`${relative(REPO, file)}: createRequire`);
    for (const spec of specs) {
      if (spec.startsWith("node:")) continue;
      if (spec.startsWith("./") || spec.startsWith("../")) visit(resolve(dirname(file), spec));
      else bad.push(`${relative(REPO, file)}: ${spec}`);
    }
  };
  visit(entry);
  return { files: [...files].map((f) => relative(REPO, f)).sort(), bad };
}

describe("what the jobs around the build run: Node.js built-ins and this repository, no package", () => {
  test("every `node <script>` outside the build job imports no package", () => {
    const entries = new Set();
    for (const s of stepsOf(WF).filter((x) => x.job !== BUILD))
      for (const [, f] of (s.run ?? "").matchAll(/\bnode "?(scripts\/[\w.-]+\.mjs)/g))
        entries.add(f);
    assert.deepEqual([...entries].sort(), [
      "scripts/release-preflight.mjs",
      "scripts/set-version.mjs",
    ]);
    for (const e of entries) {
      const g = importGraph(join(REPO, e));
      assert.deepEqual(g.bad, [], e);
      for (const f of g.files) assert.ok(!f.startsWith("..") && !f.includes("node_modules"), f);
    }
  });

  test("the walk finds a package import, a nested one and a dynamic one (canaries)", () => {
    const d = fresh("graph");
    writeFileSync(join(d, "a.mjs"), 'import { x } from "./b.mjs"\nimport fs from "node:fs"\n');
    writeFileSync(
      join(d, "b.mjs"),
      'export const x = 1\nimport "yaml"\nconst m = await import(name)\n',
    );
    const g = importGraph(join(d, "a.mjs"));
    assert.equal(g.files.length, 2);
    assert.deepEqual(
      g.bad.map((b) => b.split(": ")[1]),
      ["import(name)", "yaml"],
    );
  });
});

/**
 * A step's script run as GitHub runs it (bash --noprofile --norc -eo pipefail), in `cwd` (the
 * checkout by default), with RUNNER_TEMP and GITHUB_OUTPUT of a scratch folder and the stand-ins
 * first on PATH.
 */
function runStep(s, env = {}, { bin, cwd = REPO } = {}) {
  const temp = env.RUNNER_TEMP ?? fresh("runner-temp");
  const output = join(temp, "github-output");
  writeFileSync(output, "", { flag: "a" });
  const r = spawnSync("/bin/bash", ["--noprofile", "--norc", "-eo", "pipefail", "-c", s.run], {
    cwd,
    encoding: "utf8",
    env: {
      PATH: `${bin ? `${bin}:` : ""}${dirname(process.execPath)}:/usr/bin:/bin`,
      HOME: tmp,
      RUNNER_TEMP: temp,
      GITHUB_OUTPUT: output,
      GITHUB_REF_NAME: "v0.1.0-rc.1",
      GITHUB_REPOSITORY: "example/salon",
      GITHUB_ACTIONS: "true",
      ...env,
    },
  });
  const outputs = Object.fromEntries(
    readFileSync(output, "utf8")
      .split("\n")
      .filter((l) => l.includes("="))
      .map((l) => [l.slice(0, l.indexOf("=")), l.slice(l.indexOf("=") + 1)]),
  );
  return { ...r, temp, outputs };
}

// An example of an application, fictional.
const PRODUCT = "Salon Exemple";
const PACKED = `${PRODUCT}_0.1.0-rc.1_universal.app.tar.gz`;

describe("release.yml's steps, run against stand-ins", () => {
  test("release › Version: the tag written in a copy of the checkout, its outputs for the jobs after", () => {
    const s = step(WF, "release", "Version");
    const copy = fresh("checkout");
    for (const path of [
      "scripts/set-version.mjs",
      "package.json",
      "src-tauri/tauri.conf.json",
      "src-tauri/Cargo.toml",
      "src-tauri/Cargo.lock",
    ]) {
      mkdirSync(join(copy, dirname(path)), { recursive: true });
      cpSync(join(REPO, path), join(copy, path));
    }
    const product = JSON.parse(
      readFileSync(join(REPO, "src-tauri/tauri.conf.json"), "utf8"),
    ).productName;
    const ok = runStep(s, {}, { cwd: copy });
    assert.equal(ok.status, 0, ok.stderr);
    assert.deepEqual(ok.outputs, { version: "0.1.0-rc.1", prerelease: "true", product });
    assert.deepEqual(Object.keys(WF.jobs.release.outputs), ["version", "prerelease", "product"]);
    const bad = runStep(s, { GITHUB_REF_NAME: "v0.1.0-beta" }, { cwd: copy });
    assert.equal(bad.status, 1);
    assert.deepEqual(bad.outputs, {});
  });

  test("release › What is configured: nothing, each set off and said; everything, on; a partial set fails naming what is missing", () => {
    const s = step(WF, "release", "What is configured");
    const names = Object.values(SETS).flatMap((x) => x.names);
    assert.deepEqual(Object.keys(s.env).sort(), names.map((x) => `HAS_${x}`).sort());
    for (const [k, v] of Object.entries(s.env))
      assert.equal(v, `\${{ secrets.${k.slice(4)} != '' }}`);
    const none = Object.fromEntries(Object.keys(s.env).map((k) => [k, "false"]));
    const off = runStep(s, none);
    assert.equal(off.status, 0, off.stderr);
    assert.deepEqual(off.outputs, { signed: "false" });
    assert.match(
      off.stdout,
      /::warning::No APPLE_CERTIFICATE, .*: the macOS application is not signed/,
    );
    const all = Object.fromEntries(names.map((x) => [`HAS_${x}`, "true"]));
    assert.deepEqual(runStep(s, all).outputs, { signed: "true" });
    const partial = runStep(s, { ...all, HAS_APPLE_API_KEY_P8: "false" });
    assert.equal(partial.status, 1);
    assert.match(
      partial.stdout,
      /::error::the Developer ID signature .* or none: missing APPLE_API_KEY_P8/,
    );
    assert.deepEqual(partial.outputs, {});
  });

  test("release › Release notes and Create the release (draft): created as a draft, edited by a re-run, stopped by a failure of gh", () => {
    const notes = step(WF, "release", "Release notes");
    const create = step(WF, "release", "Create the release (draft)");
    const cwd = fresh("cwd");
    const env = { PRODUCT, VERSION: "0.1.0-rc.1", PRERELEASE: "true" };
    const written = runStep(notes, env, { cwd });
    assert.equal(written.status, 0, written.stderr);
    const text = readFileSync(join(cwd, "notes.md"), "utf8");
    assert.match(text, new RegExp(`Download \`${PACKED}\``));
    assert.match(text, /not signed with a Developer ID nor notarized/);
    assert.match(text, /gh attestation verify <file> --repo example\/salon/);
    assert.doesNotMatch(text, /^ /m);
    // A `gh` whose releases are FAKE_RELEASES, counted for the tag as the step's --jq asks;
    // FAKE_FAIL makes the list fail.
    const run = (releases, more = {}) => {
      const fakes = fakeBin(fresh("fake-gh"), {
        gh: `
if (argv[1] === "list") {
  if (env.FAKE_FAIL) { console.error("HTTP 502"); process.exit(1) }
  console.log(JSON.parse(env.FAKE_RELEASES).filter((r) => r.tagName === env.GITHUB_REF_NAME).length)
}`,
      });
      const r = runStep(
        create,
        { ...env, FAKE_RELEASES: JSON.stringify(releases), ...more },
        { cwd, bin: fakes.bin },
      );
      return { ...r, calls: fakes.calls().map((c) => c.argv) };
    };
    const first = run([{ tagName: "v0.0.9", isDraft: false }]);
    assert.equal(first.status, 0, first.stderr);
    assert.deepEqual(first.calls[0], [
      "release",
      "list",
      "--limit",
      "1000",
      "--json",
      "tagName,isDraft",
      "--jq",
      "[.[] | select(.tagName == env.GITHUB_REF_NAME)] | length",
    ]);
    assert.deepEqual(first.calls.slice(1), [
      [
        "release",
        "create",
        "v0.1.0-rc.1",
        "--verify-tag",
        "--draft",
        "--title",
        `${PRODUCT} 0.1.0-rc.1`,
        "--notes-file",
        "notes.md",
        "--prerelease=true",
      ],
    ]);
    const again = run([{ tagName: "v0.1.0-rc.1", isDraft: true }]);
    assert.equal(again.status, 0, again.stderr);
    assert.equal(again.calls.length, 2);
    assert.deepEqual(again.calls[1].slice(0, 3), ["release", "edit", "v0.1.0-rc.1"]);
    assert.ok(!again.calls[1].includes("--draft"));
    const failed = run([], { FAKE_FAIL: "1" });
    assert.notEqual(failed.status, 0);
    assert.equal(failed.calls.length, 1, "nothing created or edited after a failure of gh");
    const twice = run([
      { tagName: "v0.1.0-rc.1", isDraft: true },
      { tagName: "v0.1.0-rc.1", isDraft: false },
    ]);
    assert.equal(twice.status, 1);
    assert.match(twice.stdout, /::error::found '2' releases for v0\.1\.0-rc\.1/);
    assert.equal(twice.calls.length, 1);
  });

  test("build-macos › Check that it is universal: every binary holds x86_64 and arm64 in either order, else it fails naming it", () => {
    const s = step(WF, BUILD, "Check that it is universal");
    // A `lipo` that knows the architectures of each binary of the bundle by its name.
    const run = (binaries) => {
      const cwd = fresh("checkout");
      const macos = join(
        cwd,
        `src-tauri/target/universal-apple-darwin/release/bundle/macos/${PRODUCT}.app/Contents/MacOS`,
      );
      mkdirSync(macos, { recursive: true });
      for (const name of Object.keys(binaries)) writeFileSync(join(macos, name), "");
      const fakes = fakeBin(fresh("fake-mac"), {
        plutil: `console.log(argv[1] === "CFBundleExecutable" ? "salon" : "10.13")`,
        lipo: `
const archs = JSON.parse(env.FAKE_ARCHS)
if (argv[0] === "-archs") console.log(archs[path.basename(argv[1])])
else {
  const has = archs[path.basename(argv[0])].split(" ")
  process.exit(argv.slice(2).every((a) => has.includes(a)) ? 0 : 1)
}`,
      });
      const r = runStep(
        s,
        { PRODUCT, FAKE_ARCHS: JSON.stringify(binaries) },
        { cwd, bin: fakes.bin },
      );
      return {
        ...r,
        lipo: fakes
          .calls()
          .filter((c) => c.tool === "lipo")
          .map((c) => c.argv),
      };
    };
    const ok = run({ salon: "x86_64 arm64", "salon-mcp": "arm64 x86_64" });
    assert.equal(ok.status, 0, ok.stdout + ok.stderr);
    assert.match(ok.stdout, /salon: x86_64 arm64\nsalon-mcp: arm64 x86_64\n/);
    assert.ok(ok.lipo.some((argv) => argv.slice(1).join(" ") === "-verify_arch x86_64 arm64"));
    assert.match(ok.stdout, /from macOS 10\.13/);
    for (const [binaries, named] of [
      [{ salon: "arm64" }, "salon"],
      [{ salon: "x86_64" }, "salon"],
      [{ salon: "x86_64 arm64", "salon-mcp": "arm64" }, "salon-mcp"],
    ]) {
      const r = run(binaries);
      assert.equal(r.status, 1, JSON.stringify(binaries));
      assert.match(r.stdout, new RegExp(`::error::${named} does not hold both x86_64 and arm64`));
    }
    const missing = run({ "salon-mcp": "x86_64 arm64" });
    assert.equal(missing.status, 1);
    assert.match(missing.stdout, /::error::the bundle holds no salon/);
  });

  test("attach › The build job's application: the packed file with its sha256 passes; another sha256, none, or another file fails", () => {
    const s = step(WF, "attach", "The build job's application");
    const make = (files) => {
      const temp = fresh("attach");
      const d = join(temp, "release", "macos");
      mkdirSync(d, { recursive: true });
      for (const [name, content] of Object.entries(files)) writeFileSync(join(d, name), content);
      return temp;
    };
    const env = { PRODUCT, VERSION: "0.1.0-rc.1" };
    const good = sha256("packed");
    assert.equal(
      runStep(s, { ...env, SHA256: good, RUNNER_TEMP: make({ [PACKED]: "packed" }) }).status,
      0,
    );
    for (const [sum, files] of [
      ["0".repeat(64), { [PACKED]: "packed" }],
      ["", { [PACKED]: "packed" }],
      ["not-a-sum", { [PACKED]: "packed" }],
      [good, { [PACKED]: "swapped" }],
      [good, { "Other_0.1.0-rc.1_universal.app.tar.gz": "packed" }],
      [good, { [PACKED]: "packed", "extra.txt": "x" }],
      [good, {}],
    ]) {
      const r = runStep(s, { ...env, SHA256: sum, RUNNER_TEMP: make(files) });
      assert.notEqual(r.status, 0, `${sum} ${Object.keys(files)}`);
    }
  });

  test("publish › Publish the release: a pre-release made public as one, a release as the latest, a public one left", () => {
    const s = step(WF, "publish", "Publish the release");
    for (const [draft, prerelease, edit] of [
      ["true", "true", ["release", "edit", "v0.1.0-rc.1", "--draft=false", "--prerelease"]],
      ["true", "false", ["release", "edit", "v0.1.0-rc.1", "--draft=false", "--latest"]],
      ["false", "true", null],
    ]) {
      const fakes = fakeBin(fresh("fake-gh"), {
        gh: `if (argv[1] === "view") console.log(${JSON.stringify(draft)})`,
      });
      const r = runStep(s, { PRERELEASE: prerelease }, { bin: fakes.bin, cwd: fresh("cwd") });
      assert.equal(r.status, 0, r.stderr);
      const edits = fakes.calls().filter((c) => c.argv[1] === "edit");
      assert.deepEqual(
        edits.map((c) => c.argv),
        edit ? [edit] : [],
      );
    }
  });

  test("every script the workflow names exists", () => {
    const paths = new Set([...raw.matchAll(/scripts\/[\w.-]+\.(?:mjs|sh)/g)].map((m) => m[0]));
    assert.ok(paths.size >= 4);
    for (const p of paths) assert.ok(existsSync(join(REPO, p)), p);
    assert.deepEqual(readdirSync(join(REPO, ".github", "workflows")).includes("ci.yml"), true);
  });
});
