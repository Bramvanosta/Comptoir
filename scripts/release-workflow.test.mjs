// node --test scripts/*.test.mjs (pnpm check:release)
//
// .github/workflows/release.yml read as data and held to the rules of docs/releasing.md ("What the
// workflow trusts"), after Ranch's: no secret, variable, token or environment where dependency
// code runs, the secrets seen as present or not in the job `release` and by value only in the
// steps of the signing job that use them, the job token only in the steps that call gh, Node 24 in
// the jobs that run this repository's scripts, a signing job that installs nothing and runs this
// repository's signing scripts and the system's tools only, the build's sha256 checked before the
// signing job unpacks it and the signing job's sums before its files are attached, the update
// archive made and signed in the signing job alone and only with the updater set, its feed
// published once the release is public, the signing material removed in a last step that always
// runs. Each rule is a function of the parsed workflow and comes with a
// mutation of the workflow it must catch, so a rule that stops biting fails here too. Then the
// step scripts themselves, run in bash against stand-ins (gh, plutil, lipo, node, bash), never the
// real GitHub, keychain or Apple. The generic rules of every workflow (pinned actions,
// checkouts without credentials, no `${{ }}` inside a script) are workflows.test.mjs's.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash, generateKeyPairSync } from "node:crypto";
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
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
const SIGN = "sign-macos";
const JOBS = ["release", BUILD, SIGN, "attach", "publish"];
/** The only steps that hold a secret's value, and which ones: the signing job's. */
const SECRET_STEPS = {
  [`${SIGN} › Signing material`]: [
    "APPLE_CERTIFICATE",
    "APPLE_CERTIFICATE_PASSWORD",
    "APPLE_SIGNING_IDENTITY",
    "APPLE_API_KEY_P8",
  ],
  [`${SIGN} › Sign, notarize, the DMG`]: [
    "APPLE_SIGNING_IDENTITY",
    "APPLE_TEAM_ID",
    "APPLE_API_KEY",
    "APPLE_API_ISSUER",
  ],
  [`${SIGN} › Sign the update archive`]: [
    "TAURI_SIGNING_PRIVATE_KEY",
    "TAURI_SIGNING_PRIVATE_KEY_PASSWORD",
  ],
};
/** What a step runs only when the updater set is there. */
const IF_UPDATES = "needs.release.outputs.updates == 'on'";
/** What the signing job may run: these scripts and the system's tools, nothing installed. */
const SIGN_NODE = ["scripts/apple-api-key.mjs", "scripts/sign-macos.mjs", "scripts/minisign.mjs"];
const SIGN_BASH = ["scripts/ci-keychain.sh"];
const SIGN_ACTIONS = [
  "actions/checkout",
  "actions/setup-node",
  "actions/download-artifact",
  "actions/upload-artifact",
];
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
  [SIGN]: { contents: "read" },
  attach: { contents: "write", "id-token": "write", attestations: "write" },
  publish: { contents: "write" },
};
const CALLS_GH = /(?:^|[\s;|&($])gh\s/m;
const SECRET_PRESENCE = /^\$\{\{ secrets\.([A-Z0-9_]+) != '' \}\}$/;
const SECRET_VALUE = /^\$\{\{ secrets\.([A-Z0-9_]+) \}\}$/;
/** The secrets a step binds by value, by the name of its env. */
const secretsOf = (s) =>
  Object.fromEntries(
    Object.entries(s.env ?? {}).flatMap(([k, v]) => {
      const m = SECRET_VALUE.exec(String(v));
      return m ? [[k, m[1]]] : [];
    }),
  );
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

  "environment: release on the job release and the signing job alone": (wf) => {
    const got = Object.entries(wf.jobs)
      .filter(([, j]) => j.environment)
      .map(([k, j]) => `${k}:${JSON.stringify(j.environment)}`);
    return JSON.stringify(got) === JSON.stringify(['release:"release"', `${SIGN}:"release"`])
      ? []
      : [`environments: ${got}`];
  },

  "a secret only in a step's env: as present or not in the job release, by value in the signing job alone":
    (wf) => {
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
          if (SECRET_PRESENCE.test(String(v))) {
            if (s.job !== "release") p.push(`${label(s)} ${k}: a presence outside the job release`);
          } else if (SECRET_VALUE.test(String(v))) {
            if (s.job !== SIGN) p.push(`${label(s)} ${k}: a value outside ${SIGN}`);
          } else p.push(`${label(s)} ${k}: ${v}`);
        }
      }
      if (/toJSON\(secrets\)/i.test(raw)) p.push("toJSON(secrets)");
      return p;
    },

  "each secret's value only in the step that uses it": (wf) => {
    const p = [];
    const got = {};
    for (const s of stepsOf(wf)) {
      const bound = secretsOf(s);
      if (Object.keys(bound).length) got[label(s)] = Object.values(bound).sort();
      for (const k of Object.keys(bound))
        if (!scriptOf(s).includes(k)) p.push(`${label(s)} binds ${k} and never reads it`);
    }
    const want = Object.fromEntries(
      Object.entries(SECRET_STEPS).map(([k, v]) => [k, [...v].sort()]),
    );
    const sorted = (o) => JSON.stringify(o, Object.keys(o).sort());
    if (sorted(got) !== sorted(want)) p.push(`secrets by step: ${JSON.stringify(got)}`);
    const sets = Object.values(SETS).flatMap((set) => set.names);
    const used = [...new Set(Object.values(SECRET_STEPS).flat())].sort();
    if (JSON.stringify(used) !== JSON.stringify([...sets].sort()))
      p.push(`the sets of the preflight and the secrets used differ: ${used}`);
    return p;
  },

  "the job token only in the steps that call gh, never in the build or signing job": (wf) => {
    const p = [];
    for (const s of stepsOf(wf)) {
      const gh = CALLS_GH.test(scriptOf(s));
      if (usesToken(s) !== gh) p.push(`${label(s)}: token ${usesToken(s)}, calls gh ${gh}`);
      if (usesToken(s) && [BUILD, SIGN].includes(s.job)) p.push(`${label(s)}: token in ${s.job}`);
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
      // The step's script and the scripts it runs: attach-release.sh runs minisign.mjs.
      const first = steps.findIndex((s) => /(?:^|[\s;|&(])node\s/m.test(scriptOf(s)));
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
        "pnpm tauri build --target universal-apple-darwin --no-bundle --features desktop -- --locked",
        "pnpm tauri bundle --target universal-apple-darwin --features desktop --bundles app --config src-tauri/tauri.bundle.conf.json",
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

  "each binary of the bundle, for both architectures, is the one cargo built under its name, before the pack":
    (wf) => {
      const steps = wf.jobs[BUILD]?.steps ?? [];
      const at = (name) => steps.findIndex((s) => s.name === name);
      const check = at("Check that each binary is the one cargo built");
      if (check < 0) return ["no check that each binary is the one cargo built"];
      const run = steps[check].run ?? "";
      const p = [];
      if (
        check < at("Check that it is universal") ||
        check > steps.findIndex((s) => s.id === "pack")
      )
        p.push("the check is not between the universal build's check and the pack");
      for (const needed of [
        'for f in "$APP"/Contents/MacOS/*; do',
        "for arch in arm64 x86_64; do",
        'lipo "$f" -thin "$arch" -output "$SLICE"',
        'if ! cmp -s "$SLICE" "src-tauri/target/$triple/release/$name"; then',
      ])
        if (!run.includes(needed)) p.push(`the check lacks ${needed}`);
      return p;
    },

  "High Sierra: the x86_64 slice of every binary binds nothing newer than macOS 10.13 at load, before the pack":
    (wf) => {
      const steps = wf.jobs[BUILD]?.steps ?? [];
      const at = (name) => steps.findIndex((s) => s.name === name);
      const check = at("Check that High Sierra binds nothing it lacks at load");
      if (check < 0) return ["no check of what High Sierra lacks"];
      const run = steps[check].run ?? "";
      const p = [];
      if (
        check < at("Check that it is universal") ||
        check > steps.findIndex((s) => s.id === "pack")
      )
        p.push("the check is not between the universal build's check and the pack");
      for (const needed of [
        'for f in "$APP"/Contents/MacOS/*; do',
        'fixups=$(dyld_info -arch x86_64 -fixups "$f")',
        'NEWER_THAN_10_13="_SecTrustEvaluateWithError"',
        '$4 != "lazy-bind"',
        "exit 1",
      ])
        if (!run.includes(needed)) p.push(`the check lacks ${needed}`);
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
        [SIGN]: ["release", BUILD],
        attach: ["release", SIGN],
        publish: ["release", "attach"],
      };
      const got = Object.fromEntries(Object.entries(wf.jobs).map(([k, j]) => [k, j.needs]));
      if (JSON.stringify(got) !== JSON.stringify(want)) p.push(`needs: ${JSON.stringify(got)}`);
      return p;
    },

  "the signing job checks the build's sha256 before it unpacks anything or holds a key": (wf) => {
    const p = [];
    const b = wf.jobs[BUILD];
    if (b?.outputs?.sha256 !== expr("steps.pack.outputs.sha256"))
      p.push(`${BUILD}: no sha256 output`);
    const pack = b?.steps.find((s) => s.id === "pack")?.run ?? "";
    if (
      !pack.includes(`echo "sha256=$(shasum -a 256 "$A/$F" | cut -d' ' -f1)" >> "$GITHUB_OUTPUT"`)
    )
      p.push(`${BUILD}: the sha256 is not the packed file's`);
    const steps = wf.jobs[SIGN]?.steps ?? [];
    const i = steps.findIndex((s) => s.env?.SHA256 === expr(`needs.${BUILD}.outputs.sha256`));
    const run = steps[i]?.run ?? "";
    const check = run.indexOf("shasum -a 256 -c");
    const unpack = run.indexOf("/usr/bin/tar -xzf");
    if (i < 0 || check < 0 || unpack < check || !/grep -Eqx '\[0-9a-f\]\{64\}'/.test(run))
      p.push(`${SIGN}: no sha256 check before the unpack`);
    const download = steps.findIndex((s) => s.uses?.startsWith("actions/download-artifact@"));
    if (!(download >= 0 && download < i)) p.push(`${SIGN}: the check is not after the download`);
    const before = steps.slice(0, i);
    if (before.some((s) => /artifact|unsigned/.test(s.run ?? "")))
      p.push(`${SIGN}: the artifact used before its check`);
    if (before.some((s) => Object.keys(secretsOf(s)).length))
      p.push(`${SIGN}: a key before the check`);
    return p;
  },

  "the attach job checks the signing job's sums, and each file against them, before it attaches anything":
    (wf) => {
      const p = [];
      const sign = wf.jobs[SIGN];
      if (sign?.outputs?.sums !== expr("steps.files.outputs.sums"))
        p.push(`${SIGN}: no sums output`);
      const keep = sign?.steps.find((s) => s.id === "files")?.run ?? "";
      if (
        !keep.includes(`(cd "$O" && shasum -a 256 -- "$@" > SHA256SUMS-macos.txt)`) ||
        !keep.includes(
          `echo "sums=$(shasum -a 256 "$O/SHA256SUMS-macos.txt" | cut -d' ' -f1)" >> "$GITHUB_OUTPUT"`,
        ) ||
        // biome-ignore lint/suspicious/noTemplateCurlyInString: a line of the step's bash script
        !keep.includes('set -- "${PRODUCT}_${VERSION}_universal.dmg"')
      )
        p.push(`${SIGN}: the sums are not those of the files kept`);
      const steps = wf.jobs.attach?.steps ?? [];
      const i = steps.findIndex((s) => s.env?.SUMS === expr(`needs.${SIGN}.outputs.sums`));
      const run = steps[i]?.run ?? "";
      for (const line of [
        `(cd "$D" && echo "$SUMS  $S" | shasum -a 256 -c)`,
        `(cd "$D" && shasum -a 256 -c "$S")`,
        `if [ "$found" != "$expected" ]; then`,
        `listed=$(sed -E 's/^[0-9a-f]{64}  //' "$D/$S" | LC_ALL=C sort)`,
      ])
        if (!run.includes(line)) p.push(`attach: no \`${line}\``);
      if (i < 0 || !/grep -Eqx '\[0-9a-f\]\{64\}'/.test(run))
        p.push("attach: no check of the sums");
      const download = steps.findIndex((s) => s.uses?.startsWith("actions/download-artifact@"));
      const attach = index(wf, "attach", "Attach to the release");
      if (!(download >= 0 && download < i && i < attach))
        p.push("attach: the check is not between download and attach");
      return p;
    },

  "the update archive: made and signed in the signing job alone, only with the updater set, its key in a 0600 file removed after":
    (wf) => {
      const p = [];
      const steps = wf.jobs[SIGN]?.steps ?? [];
      const at = (name) => steps.findIndex((s) => s.name === name);
      const make = steps[at("Sign, notarize, the DMG")];
      if (
        make?.env?.UPDATES !== expr("needs.release.outputs.updates") ||
        !(make.run ?? "").includes('if [ "$UPDATES" = on ]; then set -- "$@" --updater-archive; fi')
      )
        p.push("the archive is not made with the updater set");
      const sign = steps[at("Sign the update archive")];
      const run = sign?.run ?? "";
      if (sign?.if !== IF_UPDATES) p.push(`the archive signed under if: ${sign?.if}`);
      const trap = run.indexOf(`trap 'rm -f "$K"' EXIT`);
      const write = run.indexOf(`printf '%s\\n' "$TAURI_SIGNING_PRIVATE_KEY" > "$K"`);
      const unset = run.indexOf("unset TAURI_SIGNING_PRIVATE_KEY\n");
      const node = run.indexOf(
        'node scripts/minisign.mjs sign "$RUNNER_TEMP/out/$PRODUCT.app.tar.gz" --key-file "$K" --version "$VERSION"',
      );
      if (
        !run.includes("umask 077") ||
        !run.includes('S="$RUNNER_TEMP/signing"') ||
        !run.includes('K="$S/updater.key"') ||
        trap < 0 ||
        write < trap ||
        unset < write ||
        node < unset
      )
        p.push("the key is not a 0600 file of the signing folder, removed after its one command");
      if (!(at("Sign, notarize, the DMG") < at("Sign the update archive")))
        p.push("the archive signed before it is made");
      if (!(at("Sign the update archive") < at("Keep the files")))
        p.push("the files kept before the archive is signed");
      const keep = steps.find((s) => s.id === "files")?.run ?? "";
      if (
        !keep.includes(
          'if [ "$UPDATES" = on ]; then set -- "$@" "$PRODUCT.app.tar.gz" "$PRODUCT.app.tar.gz.sig"; fi',
        )
      )
        p.push("the archive and its .sig are not kept with the updater set");
      for (const s of stepsOf(wf))
        if (
          s.job !== SIGN &&
          /minisign\.mjs sign|--updater-archive|TAURI_SIGNING/.test(s.run ?? "")
        )
          p.push(`${label(s)}: makes or signs an update archive`);
      return p;
    },

  "the updates: published by publish once the release is public, with the updater set, the .sig attached":
    (wf) => {
      const p = [];
      const steps = wf.jobs.publish?.steps ?? [];
      const release = steps.findIndex((s) => s.name === "Publish the release");
      const updates = steps.findIndex((s) => s.name === "Publish the updates");
      if (!(release >= 0 && release < updates)) p.push("the updates published before the release");
      const s = steps[updates];
      if (s?.if !== IF_UPDATES) p.push(`the updates published under if: ${s?.if}`);
      const run = s?.run ?? "";
      if (
        !run.includes('gh release download "$GITHUB_REF_NAME" --dir "$S" --pattern "$A.sig"') ||
        !run.includes(
          'node scripts/publish-update.mjs "$GITHUB_REF_NAME" --platforms darwin-aarch64,darwin-x86_64 \\',
        )
      )
        p.push("the update is not published from the .sig attached, for both keys of macOS");
      for (const x of stepsOf(wf))
        if (/publish-update\.mjs/.test(x.run ?? "") && label(x) !== "publish › Publish the updates")
          p.push(`${label(x)}: publishes an update`);
      return p;
    },

  "the signing job installs nothing and runs this repository's signing scripts and the system's tools only":
    (wf) => {
      const j = wf.jobs[SIGN];
      if (!j) return [`no job ${SIGN}`];
      const p = [];
      if (j["runs-on"] !== "macos-15") p.push(`runs on ${j["runs-on"]}`);
      for (const s of j.steps.map((x) => ({ job: SIGN, ...x }))) {
        if (s.uses && !SIGN_ACTIONS.includes(s.uses.split("@")[0]))
          p.push(`${label(s)}: uses ${s.uses}`);
        const run = s.run ?? "";
        if (BUILD_TOOL.test(run)) p.push(`${label(s)}: a build tool`);
        for (const [, f] of run.matchAll(/\bnode (\S+)/g))
          if (!SIGN_NODE.includes(f)) p.push(`${label(s)}: node ${f}`);
        for (const [, f] of run.matchAll(/\bbash (\S+)/g))
          if (!SIGN_BASH.includes(f)) p.push(`${label(s)}: bash ${f}`);
        if (/\bnode\s+(?:-e|--eval|-p|--print|--input-type|--import|--require|-r)\b/.test(run))
          p.push(`${label(s)}: inline node`);
        if (/\/(?:unsigned|out|release)\/[^"\s]*\/(?:MacOS|bin)\//.test(run))
          p.push(`${label(s)}: runs what it was handed`);
      }
      return p;
    },

  "the App Store Connect key: written by apple-api-key.mjs from its step's environment, never by the shell or on a command line":
    (wf) => {
      const p = [];
      const run = wf.jobs[SIGN]?.steps.find((s) => s.name === "Signing material")?.run ?? "";
      const write = run.indexOf('node scripts/apple-api-key.mjs "$S/AuthKey.p8"\n');
      const out = run.indexOf('echo "api_key_path=$S/AuthKey.p8" >> "$GITHUB_OUTPUT"');
      if (write < 0 || out < write)
        p.push("the .p8 is not written by scripts/apple-api-key.mjs before its path is given");
      for (const s of stepsOf(wf))
        if (/\$\{?APPLE_API_KEY_P8\b/.test(s.run ?? ""))
          p.push(`${label(s)}: the shell expands APPLE_API_KEY_P8`);
      return p;
    },

  "the signing material is removed in a last step that always runs": (wf) => {
    const last = wf.jobs[SIGN]?.steps.at(-1);
    const run = last?.run ?? "";
    return last?.if === "always()" &&
      run.includes('bash scripts/ci-keychain.sh delete "$RUNNER_TEMP/signing" || status=$?') &&
      run.includes('rm -rf "$RUNNER_TEMP/signing"') &&
      !Object.keys(last.env ?? {}).length
      ? []
      : [`${SIGN}: the last step does not remove the signing material always`];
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
  "environment: release on the job release and the signing job alone": (wf) => {
    wf.jobs.publish.environment = "release";
  },
  "a secret only in a step's env: as present or not in the job release, by value in the signing job alone":
    (wf) => {
      step(wf, "attach", "Attach to the release").env.APPLE_API_KEY = expr(
        "secrets.APPLE_API_KEY != ''",
      );
    },
  "each secret's value only in the step that uses it": (wf) => {
    step(wf, SIGN, "Keep the files").env.APPLE_API_KEY_P8 = expr("secrets.APPLE_API_KEY_P8");
  },
  "the job token only in the steps that call gh, never in the build or signing job": (wf) => {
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
  "each binary of the bundle, for both architectures, is the one cargo built under its name, before the pack":
    (wf) => {
      wf.jobs[BUILD].steps.splice(
        index(wf, BUILD, "Check that each binary is the one cargo built"),
        1,
      );
    },
  "High Sierra: the x86_64 slice of every binary binds nothing newer than macOS 10.13 at load, before the pack":
    (wf) => {
      wf.jobs[BUILD].steps.splice(
        index(wf, BUILD, "Check that High Sierra binds nothing it lacks at load"),
        1,
      );
    },
  "the job release checks the tag, the commit and the secrets before it creates the release, and every job waits for it":
    (wf) => {
      const steps = wf.jobs.release.steps;
      const create = steps.splice(index(wf, "release", "Create the release (draft)"), 1)[0];
      steps.splice(index(wf, "release", "On main, with a green CI"), 0, create);
    },
  "the signing job checks the build's sha256 before it unpacks anything or holds a key": (wf) => {
    const s = step(wf, SIGN, "The build job's application");
    s.run = s.run.replace(`(cd "$D" && echo "$SHA256  $F" | shasum -a 256 -c)`, "true");
  },
  "the attach job checks the signing job's sums, and each file against them, before it attaches anything":
    (wf) => {
      const s = step(wf, "attach", "The signing job's files");
      s.run = s.run.replace(`(cd "$D" && shasum -a 256 -c "$S")`, "true");
    },
  "the update archive: made and signed in the signing job alone, only with the updater set, its key in a 0600 file removed after":
    (wf) => {
      const s = step(wf, SIGN, "Sign the update archive");
      s.run = s.run.replace(`trap 'rm -f "$K"' EXIT\n`, "");
    },
  "the updates: published by publish once the release is public, with the updater set, the .sig attached":
    (wf) => {
      const steps = wf.jobs.publish.steps;
      const updates = steps.splice(index(wf, "publish", "Publish the updates"), 1)[0];
      steps.splice(index(wf, "publish", "Publish the release"), 0, updates);
    },
  "the signing job installs nothing and runs this repository's signing scripts and the system's tools only":
    (wf) => {
      step(wf, SIGN, "Sign, notarize, the DMG").run += "\nnpx some-signer\n";
    },
  "the App Store Connect key: written by apple-api-key.mjs from its step's environment, never by the shell or on a command line":
    (wf) => {
      const s = step(wf, SIGN, "Signing material");
      s.run = s.run.replace(
        'node scripts/apple-api-key.mjs "$S/AuthKey.p8"',
        `printf '%s\\n' "$APPLE_API_KEY_P8" > "$S/AuthKey.p8"`,
      );
    },
  "the signing material is removed in a last step that always runs": (wf) => {
    delete wf.jobs[SIGN].steps.at(-1).if;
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

  test("the jobs are the five of this release", () => {
    assert.deepEqual(Object.keys(WF.jobs), JOBS);
  });

  test("more mutations the build and secret rules catch", () => {
    const cases = [
      ...[
        (s) => {
          s.run = s.run.replace('"$S/AuthKey.p8"\n', '"$S/AuthKey.p8" "$APPLE_API_KEY_P8"\n');
        },
        (s) => {
          s.run = s.run.replace(
            'node scripts/apple-api-key.mjs "$S/AuthKey.p8"',
            `APPLE_API_KEY_P8="\${APPLE_API_KEY_P8}" node scripts/apple-api-key.mjs "$S/AuthKey.p8"`,
          );
        },
        (s) => {
          s.run = s.run.replace('node scripts/apple-api-key.mjs "$S/AuthKey.p8"\n', "");
        },
      ].map((change) => [
        "the App Store Connect key: written by apple-api-key.mjs from its step's environment, never by the shell or on a command line",
        (wf) => change(step(wf, SIGN, "Signing material")),
      ]),
      [
        "the App Store Connect key: written by apple-api-key.mjs from its step's environment, never by the shell or on a command line",
        (wf) => {
          step(wf, SIGN, "Sign, notarize, the DMG").run +=
            '\necho "$APPLE_API_KEY_P8" > "$APPLE_API_KEY_PATH"\n';
        },
      ],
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
        "a secret only in a step's env: as present or not in the job release, by value in the signing job alone",
        (wf) => {
          step(wf, "release", "What is configured").env.HAS_APPLE_TEAM_ID =
            expr("secrets.APPLE_TEAM_ID");
        },
      ],
      [
        "a secret only in a step's env: as present or not in the job release, by value in the signing job alone",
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
        "a secret only in a step's env: as present or not in the job release, by value in the signing job alone",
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
          // The build without `desktop` takes comptoir-mcp as the main binary.
          const s = step(wf, BUILD, "Build the application");
          s.run = s.run.replace("--no-bundle --features desktop", "--no-bundle");
        },
      ],
      [
        "each binary of the bundle, for both architectures, is the one cargo built under its name, before the pack",
        (wf) => {
          const s = step(wf, BUILD, "Check that each binary is the one cargo built");
          s.run = s.run.replace("for arch in arm64 x86_64; do", "for arch in arm64; do");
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
      [
        "each secret's value only in the step that uses it",
        (wf) => {
          wf.jobs[SIGN].steps.at(-1).env = { K: expr("secrets.APPLE_CERTIFICATE") };
        },
      ],
      [
        "each secret's value only in the step that uses it",
        (wf) => {
          delete step(wf, SIGN, "Sign, notarize, the DMG").env.APPLE_TEAM_ID;
        },
      ],
      [
        "a secret only in a step's env: as present or not in the job release, by value in the signing job alone",
        (wf) => {
          step(wf, "attach", "Attach to the release").env.K = expr("secrets.APPLE_TEAM_ID");
        },
      ],
      [
        "the job token only in the steps that call gh, never in the build or signing job",
        (wf) => {
          step(wf, SIGN, "Keep the files").env.GH_TOKEN = expr("github.token");
          step(wf, SIGN, "Keep the files").run += "\ngh release view\n";
        },
      ],
      ...[
        (s) => {
          s.uses = "example/signing-action@0123456789012345678901234567890123456789";
        },
        (s) => {
          s.run += '\nnode -e "1"\n';
        },
        (s) => {
          s.run += "\nnode scripts/set-version.mjs v0.1.0\n";
        },
        (s) => {
          s.run += "\nbash scripts/attach-release.sh macos x\n";
        },
        (s) => {
          s.run += '\n"$RUNNER_TEMP/unsigned/X.app/Contents/MacOS/x"\n';
        },
        (s) => {
          s.run += "\nbrew install x\n";
        },
      ].map((change) => [
        "the signing job installs nothing and runs this repository's signing scripts and the system's tools only",
        (wf) => change(step(wf, SIGN, "Sign, notarize, the DMG")),
      ]),
      [
        "the signing job installs nothing and runs this repository's signing scripts and the system's tools only",
        (wf) => {
          wf.jobs[SIGN]["runs-on"] = "ubuntu-24.04";
        },
      ],
      [
        "the signing job checks the build's sha256 before it unpacks anything or holds a key",
        (wf) => {
          const steps = wf.jobs[SIGN].steps;
          const material = steps.splice(index(wf, SIGN, "Signing material"), 1)[0];
          steps.splice(index(wf, SIGN, "The build job's application"), 0, material);
        },
      ],
      [
        "the signing job checks the build's sha256 before it unpacks anything or holds a key",
        (wf) => {
          const s = step(wf, SIGN, "The build job's application");
          s.run = `/usr/bin/tar -xzf "$D/$F" -C "$U"\n${s.run}`;
        },
      ],
      [
        "the signing material is removed in a last step that always runs",
        (wf) => {
          wf.jobs[SIGN].steps.push({ name: "After", run: "true" });
        },
      ],
      [
        "the signing material is removed in a last step that always runs",
        (wf) => {
          const s = wf.jobs[SIGN].steps.at(-1);
          s.run = s.run.replace('rm -rf "$RUNNER_TEMP/signing"\n', "");
        },
      ],
      [
        "the attach job checks the signing job's sums, and each file against them, before it attaches anything",
        (wf) => {
          step(wf, "attach", "The signing job's files").env.SUMS = expr(
            `needs.${BUILD}.outputs.sha256`,
          );
        },
      ],
      [
        "the attach job checks the signing job's sums, and each file against them, before it attaches anything",
        (wf) => {
          const s = step(wf, "attach", "The signing job's files");
          s.run = s.run.replace(`(cd "$D" && echo "$SUMS  $S" | shasum -a 256 -c)`, "true");
        },
      ],
      [
        "the attach job checks the signing job's sums, and each file against them, before it attaches anything",
        (wf) => {
          const s = step(wf, SIGN, "Keep the files");
          s.run = s.run.replace(`shasum -a 256 -- "$@" > SHA256SUMS-macos.txt`, "true");
        },
      ],
      ...[
        (wf) => {
          delete step(wf, SIGN, "Sign the update archive").if;
        },
        (wf) => {
          const s = step(wf, SIGN, "Sign, notarize, the DMG");
          s.run = s.run.replace(
            'if [ "$UPDATES" = on ]; then set -- "$@" --updater-archive; fi\n',
            "",
          );
        },
        (wf) => {
          const s = step(wf, SIGN, "Sign the update archive");
          s.run = s.run.replace("umask 077\n", "");
        },
        (wf) => {
          const s = step(wf, SIGN, "Sign the update archive");
          s.run = s.run.replace("unset TAURI_SIGNING_PRIVATE_KEY\n", "");
        },
        (wf) => {
          const steps = wf.jobs[SIGN].steps;
          const sign = steps.splice(index(wf, SIGN, "Sign the update archive"), 1)[0];
          steps.splice(index(wf, SIGN, "Upload the files"), 0, sign);
        },
        (wf) => {
          const s = step(wf, SIGN, "Keep the files");
          s.run = s.run.replace(' "$PRODUCT.app.tar.gz.sig"', "");
        },
        (wf) => {
          step(wf, "attach", "Attach to the release").run +=
            "\nnode scripts/minisign.mjs sign x --key-file k --version 1\n";
        },
      ].map((mutate) => [
        "the update archive: made and signed in the signing job alone, only with the updater set, its key in a 0600 file removed after",
        mutate,
      ]),
      ...[
        (wf) => {
          delete step(wf, "publish", "Publish the updates").if;
        },
        (wf) => {
          const s = step(wf, "publish", "Publish the updates");
          s.run = s.run.replace("darwin-aarch64,darwin-x86_64", "darwin-aarch64");
        },
        (wf) => {
          step(wf, "attach", "Attach to the release").run +=
            '\nnode scripts/publish-update.mjs "$GITHUB_REF_NAME"\n';
        },
      ].map((mutate) => [
        "the updates: published by publish once the release is public, with the updater set, the .sig attached",
        mutate,
      ]),
      [
        "Node 24 in the jobs that run this repository's scripts, the build alone on .node-version",
        (wf) => {
          const steps = wf.jobs.attach.steps;
          steps.splice(
            steps.findIndex((s) => s.uses?.startsWith("actions/setup-node@")),
            1,
          );
        },
      ],
      [
        "each secret's value only in the step that uses it",
        (wf) => {
          delete step(wf, SIGN, "Sign the update archive").env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD;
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
      "scripts/apple-api-key.mjs",
      "scripts/minisign.mjs",
      "scripts/publish-update.mjs",
      "scripts/release-preflight.mjs",
      "scripts/set-version.mjs",
      "scripts/sign-macos.mjs",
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
const DMG = `${PRODUCT}_0.1.0-rc.1_universal.dmg`;
const ARCHIVE = `${PRODUCT}.app.tar.gz`;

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
    assert.deepEqual(Object.keys(WF.jobs.release.outputs), [
      "version",
      "prerelease",
      "product",
      "signed",
      "updates",
    ]);
    assert.equal(WF.jobs.release.outputs.signed, expr("steps.configured.outputs.signed"));
    assert.equal(WF.jobs.release.outputs.updates, expr("steps.configured.outputs.updates"));
    assert.equal(step(WF, "release", "What is configured").id, "configured");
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
    assert.deepEqual(off.outputs, { signed: "false", updates: "off" });
    assert.match(
      off.stdout,
      /::warning::No APPLE_CERTIFICATE, .*: the macOS application is not signed/,
    );
    assert.match(off.stdout, /::warning::No TAURI_SIGNING_PRIVATE_KEY, .*: no update archive/);
    const all = Object.fromEntries(names.map((x) => [`HAS_${x}`, "true"]));
    assert.deepEqual(runStep(s, all).outputs, { signed: "true", updates: "on" });
    const half = runStep(s, { ...all, HAS_TAURI_SIGNING_PRIVATE_KEY_PASSWORD: "false" });
    assert.equal(half.status, 1);
    assert.match(half.stdout, /::error::the signature of the update archive .* or none/);
    const partial = runStep(s, { ...all, HAS_APPLE_API_KEY_P8: "false" });
    assert.equal(partial.status, 1);
    assert.match(
      partial.stdout,
      /::error::the Developer ID signature .* or none: missing APPLE_API_KEY_P8/,
    );
    assert.deepEqual(partial.outputs, {});
  });

  test("release › Release notes: the DMG, signed and notarized or how to open it unsigned", () => {
    const notes = step(WF, "release", "Release notes");
    assert.equal(notes.env.SIGNED, expr("steps.configured.outputs.signed"));
    const write = (signed) => {
      const cwd = fresh("cwd");
      const r = runStep(notes, { PRODUCT, VERSION: "0.1.0-rc.1", SIGNED: signed }, { cwd });
      assert.equal(r.status, 0, r.stderr);
      return readFileSync(join(cwd, "notes.md"), "utf8");
    };
    for (const signed of ["true", "false"]) {
      const text = write(signed);
      assert.match(text, new RegExp(`Download \`${DMG}\`, open it and drag ${PRODUCT} onto`));
      assert.match(text, /gh attestation verify <file> --repo example\/salon/);
      assert.doesNotMatch(text, /^ /m);
      assert.doesNotMatch(text, /\.app\.tar\.gz/);
    }
    assert.match(write("true"), /Signed with a Developer ID and notarized by Apple/);
    assert.doesNotMatch(write("true"), /xattr/);
    const unsigned = write("false");
    assert.match(unsigned, /not signed with a Developer ID nor notarized/);
    assert.match(
      unsigned,
      new RegExp(`\`xattr -dr com\\.apple\\.quarantine "/Applications/${PRODUCT}\\.app"\``),
    );
  });

  test("release › Create the release (draft): created as a draft, edited by a re-run, stopped by a failure of gh", () => {
    const create = step(WF, "release", "Create the release (draft)");
    const cwd = fresh("cwd");
    const env = { PRODUCT, VERSION: "0.1.0-rc.1", PRERELEASE: "true" };
    writeFileSync(join(cwd, "notes.md"), "notes");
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

  test("build-macos › Check that each binary is the one cargo built: the slices cargo wrote pass; another binary under the main one's name fails naming it", () => {
    const s = step(WF, BUILD, "Check that each binary is the one cargo built");
    // `bundled` gives, for each binary of the bundle, the bytes of its slice for each
    // architecture; `built`, the bytes cargo wrote for each triple under each name. A `lipo`
    // that writes the slice it is asked for.
    const run = (bundled, built) => {
      const cwd = fresh("checkout");
      const macos = join(
        cwd,
        `src-tauri/target/universal-apple-darwin/release/bundle/macos/${PRODUCT}.app/Contents/MacOS`,
      );
      mkdirSync(macos, { recursive: true });
      for (const name of Object.keys(bundled)) writeFileSync(join(macos, name), "");
      for (const [triple, files] of Object.entries(built)) {
        const dir = join(cwd, `src-tauri/target/${triple}/release`);
        mkdirSync(dir, { recursive: true });
        for (const [name, bytes] of Object.entries(files)) writeFileSync(join(dir, name), bytes);
      }
      const fakes = fakeBin(fresh("fake-mac"), {
        lipo: `
const [file, thin, arch, output, out] = argv
if (thin !== "-thin" || output !== "-output") process.exit(2)
fs.writeFileSync(out, JSON.parse(env.FAKE_SLICES)[path.basename(file)][arch])`,
      });
      return runStep(s, { PRODUCT, FAKE_SLICES: JSON.stringify(bundled) }, { cwd, bin: fakes.bin });
    };
    const built = {
      "aarch64-apple-darwin": { salon: "app arm64", "salon-mcp": "mcp arm64" },
      "x86_64-apple-darwin": { salon: "app x86_64", "salon-mcp": "mcp x86_64" },
    };
    const ok = run(
      {
        salon: { arm64: "app arm64", x86_64: "app x86_64" },
        "salon-mcp": { arm64: "mcp arm64", x86_64: "mcp x86_64" },
      },
      built,
    );
    assert.equal(ok.status, 0, ok.stdout + ok.stderr);
    assert.match(ok.stdout, /salon: the salon cargo built, for arm64 and x86_64\n/);
    assert.match(ok.stdout, /salon-mcp: the salon-mcp cargo built, for arm64 and x86_64\n/);
    for (const [bundled, named] of [
      // The MCP server under the application's name, as v0.1.0-rc.2 shipped it.
      [{ salon: { arm64: "mcp arm64", x86_64: "mcp x86_64" } }, "salon for arm64"],
      [{ salon: { arm64: "app arm64", x86_64: "mcp x86_64" } }, "salon for x86_64"],
      [{ salon: { arm64: "app x86_64", x86_64: "app arm64" } }, "salon for arm64"],
    ]) {
      const r = run(bundled, built);
      assert.equal(r.status, 1, JSON.stringify(bundled));
      assert.match(r.stdout, new RegExp(`::error::${named} is not the salon cargo built`));
    }
    const missing = run({ "salon-other": { arm64: "x", x86_64: "x" } }, built);
    assert.equal(missing.status, 1);
  });

  test("build-macos › Check that High Sierra binds nothing it lacks at load: a lazy bind passes, a bind at load fails naming the binary and the symbol", () => {
    const s = step(WF, BUILD, "Check that High Sierra binds nothing it lacks at load");
    const line = (type, target) =>
      `        __DATA          __la_symbol_ptr  0x100046010  ${type}  ${target}`;
    // A `dyld_info` that prints the fixups of each binary of the bundle by its name, or fails.
    const run = (binaries) => {
      const cwd = fresh("checkout");
      const macos = join(
        cwd,
        `src-tauri/target/universal-apple-darwin/release/bundle/macos/${PRODUCT}.app/Contents/MacOS`,
      );
      mkdirSync(macos, { recursive: true });
      for (const name of Object.keys(binaries)) writeFileSync(join(macos, name), "");
      const fakes = fakeBin(fresh("fake-mac"), {
        dyld_info: `
const fixups = JSON.parse(env.FAKE_FIXUPS)[path.basename(argv.at(-1))]
if (fixups === null) process.exit(1)
console.log([argv.at(-1) + " [x86_64]:", "    -fixups:", ...fixups].join("\\n"))`,
      });
      const r = runStep(
        s,
        { PRODUCT, FAKE_FIXUPS: JSON.stringify(binaries) },
        { cwd, bin: fakes.bin },
      );
      return {
        ...r,
        dyld: fakes
          .calls()
          .filter((c) => c.tool === "dyld_info")
          .map((c) => c.argv.slice(0, 3).join(" ")),
      };
    };
    const stub = line("bind", "libSystem/dyld_stub_binder");
    const ok = run({
      salon: [stub, line("lazy-bind", "Security/_SecTrustEvaluateWithError")],
      "salon-mcp": [stub],
    });
    assert.equal(ok.status, 0, ok.stdout + ok.stderr);
    assert.deepEqual(ok.dyld, ["-arch x86_64 -fixups", "-arch x86_64 -fixups"]);
    assert.match(ok.stdout, /salon: nothing newer than macOS 10\.13 bound at load/);
    const atLoad = run({
      salon: [stub],
      "salon-mcp": [stub, line("bind", "Security/_SecTrustEvaluateWithError")],
    });
    assert.equal(atLoad.status, 1);
    assert.match(
      atLoad.stdout,
      /::error::salon-mcp binds _SecTrustEvaluateWithError at load on x86_64/,
    );
    const weak = run({ salon: [stub, line("weak-bind", "Security/_SecTrustEvaluateWithError")] });
    assert.equal(weak.status, 1);
    const nothing = run({ salon: [] });
    assert.equal(nothing.status, 1);
    assert.match(nothing.stdout, /::error::dyld_info read no bind of salon for x86_64/);
    assert.equal(run({ salon: null }).status, 1);
  });

  /** A folder of files, made under a fresh RUNNER_TEMP at `sub`. */
  const runnerTemp = (sub, files) => {
    const temp = fresh("runner");
    const d = join(temp, sub);
    mkdirSync(d, { recursive: true });
    for (const [name, content] of Object.entries(files)) writeFileSync(join(d, name), content);
    return temp;
  };

  test("sign-macos › The build job's application: the packed file with its sha256 is unpacked; another sha256, none, or another file stops before any unpack", () => {
    const s = step(WF, SIGN, "The build job's application");
    // A packed application, made by the system's tar as the build packs it.
    const src = fresh("app");
    mkdirSync(join(src, `${PRODUCT}.app`, "Contents"), { recursive: true });
    writeFileSync(join(src, `${PRODUCT}.app`, "Contents", "Info.plist"), "plist");
    const packed = join(fresh("packed"), PACKED);
    const tar = spawnSync("tar", ["-czf", packed, "-C", src, `${PRODUCT}.app`]);
    assert.equal(tar.status, 0);
    const bytes = readFileSync(packed);
    const env = { PRODUCT, VERSION: "0.1.0-rc.1" };
    const good = sha256(bytes);
    const ok = runStep(s, {
      ...env,
      SHA256: good,
      RUNNER_TEMP: runnerTemp("artifact", { [PACKED]: bytes }),
    });
    assert.equal(ok.status, 0, ok.stdout + ok.stderr);
    assert.equal(
      readFileSync(join(ok.temp, "unsigned", `${PRODUCT}.app`, "Contents", "Info.plist"), "utf8"),
      "plist",
    );
    for (const [sum, files] of [
      ["0".repeat(64), { [PACKED]: bytes }],
      ["", { [PACKED]: bytes }],
      ["not-a-sum", { [PACKED]: bytes }],
      [good, { [PACKED]: "swapped" }],
      [good, { "Other_0.1.0-rc.1_universal.app.tar.gz": bytes }],
      [good, { [PACKED]: bytes, "extra.txt": "x" }],
      [good, {}],
    ]) {
      const r = runStep(s, { ...env, SHA256: sum, RUNNER_TEMP: runnerTemp("artifact", files) });
      assert.notEqual(r.status, 0, `${sum} ${Object.keys(files)}`);
      assert.ok(!existsSync(join(r.temp, "unsigned")), `unpacked: ${sum} ${Object.keys(files)}`);
    }
  });

  test("sign-macos › Signing material: without the Apple set nothing is imported; with it the keychain and a 0600 .p8 in a 0700 folder, its key normalized and checked", () => {
    const s = step(WF, SIGN, "Signing material");
    const fakes = fakeBin(fresh("fake-bash"), {
      bash: 'console.log("keychain=/example/comptoir-signing.keychain-db")',
    });
    const off = runStep(s, { SIGNED: "false", APPLE_API_KEY_P8: "" }, { bin: fakes.bin });
    assert.equal(off.status, 0, off.stderr);
    assert.deepEqual(fakes.calls(), []);
    assert.deepEqual(readdirSync(join(off.temp, "signing")), []);
    assert.deepEqual(off.outputs, {});
    // A throwaway P-256 key, as a password manager may paste it: literal \n, in quotes.
    const pem = generateKeyPairSync("ec", {
      namedCurve: "prime256v1",
      privateKeyEncoding: { type: "pkcs8", format: "pem" },
    }).privateKey;
    const pasted = `"${pem.trimEnd().replaceAll("\n", "\\n")}"`;
    const on = runStep(s, { SIGNED: "true", APPLE_API_KEY_P8: pasted }, { bin: fakes.bin });
    assert.equal(on.status, 0, on.stderr);
    assert.deepEqual(fakes.calls()[0].argv, [
      "scripts/ci-keychain.sh",
      "import",
      join(on.temp, "signing"),
    ]);
    assert.deepEqual(on.outputs, {
      keychain: "/example/comptoir-signing.keychain-db",
      api_key_path: join(on.temp, "signing", "AuthKey.p8"),
    });
    assert.equal(readFileSync(on.outputs.api_key_path, "utf8"), pem);
    assert.equal(statSync(on.outputs.api_key_path).mode & 0o777, 0o600);
    assert.equal(statSync(join(on.temp, "signing")).mode & 0o777, 0o700);
    assert.equal(on.stdout + on.stderr, "");
    const bad = runStep(s, { SIGNED: "true", APPLE_API_KEY_P8: "p8-canary" }, { bin: fakes.bin });
    assert.notEqual(bad.status, 0);
    assert.equal(
      bad.stderr,
      "apple-api-key: APPLE_API_KEY_P8 has no PRIVATE KEY header and no valid base64 body\n",
    );
    assert.doesNotMatch(bad.stdout + bad.stderr, /canary/);
    assert.equal(bad.outputs.api_key_path, undefined);
    assert.ok(!existsSync(join(bad.temp, "signing", "AuthKey.p8")));
  });

  test("sign-macos › Sign, notarize, the DMG: --release with the Apple set, --updater-archive with the updater set; without the Apple set the APPLE_* values unset and a warning", () => {
    const s = step(WF, SIGN, "Sign, notarize, the DMG");
    const fakes = fakeBin(fresh("fake-node"), {
      node: 'console.log(JSON.stringify(Object.keys(env).filter((k) => k.startsWith("APPLE_")).sort()))',
    });
    const apple = Object.fromEntries(
      [
        ...SECRET_STEPS[`${SIGN} › Sign, notarize, the DMG`],
        "APPLE_KEYCHAIN",
        "APPLE_API_KEY_PATH",
      ].map((k) => [k, "x"]),
    );
    const base = { PRODUCT, VERSION: "0.1.0-rc.1", ...apple };
    const args = (temp) => [
      "scripts/sign-macos.mjs",
      "--app",
      join(temp, "unsigned", `${PRODUCT}.app`),
      "--out",
      join(temp, "out"),
      "--version",
      "0.1.0-rc.1",
    ];
    const on = runStep(s, { ...base, SIGNED: "true", UPDATES: "off" }, { bin: fakes.bin });
    assert.equal(on.status, 0, on.stderr);
    assert.deepEqual(fakes.calls()[0].argv, [...args(on.temp), "--release"]);
    assert.doesNotMatch(on.stdout, /::warning::/);
    const off = runStep(s, { ...base, SIGNED: "false", UPDATES: "off" }, { bin: fakes.bin });
    assert.equal(off.status, 0, off.stderr);
    assert.deepEqual(fakes.calls()[1].argv, args(off.temp));
    assert.match(off.stdout, /::warning::An ad hoc build: .* the DMG is unsigned \(no Apple set\)/);
    assert.match(off.stdout, /^\[\]$/m);
    const updates = runStep(s, { ...base, SIGNED: "true", UPDATES: "on" }, { bin: fakes.bin });
    assert.equal(updates.status, 0, updates.stderr);
    assert.deepEqual(fakes.calls()[2].argv, [
      ...args(updates.temp),
      "--updater-archive",
      "--release",
    ]);
    const adhoc = runStep(s, { ...base, SIGNED: "false", UPDATES: "on" }, { bin: fakes.bin });
    assert.deepEqual(fakes.calls()[3].argv, [...args(adhoc.temp), "--updater-archive"]);
  });

  test("sign-macos › Sign the update archive: the key in a 0600 file of the signing folder for one command, removed after, also when it fails", () => {
    const s = step(WF, SIGN, "Sign the update archive");
    assert.equal(s.if, IF_UPDATES);
    // A `node` that records the key file it was given, its mode and content, and whether the key
    // is still in its environment; FAKE_FAIL makes it fail.
    const fakes = fakeBin(fresh("fake-node"), {
      node: `
const k = argv[argv.indexOf("--key-file") + 1]
fs.writeFileSync(state + "/seen.json", JSON.stringify({ k, mode: fs.statSync(k).mode & 0o777, key: fs.readFileSync(k, "utf8"), inEnv: "TAURI_SIGNING_PRIVATE_KEY" in env, password: env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD }))
process.exit(env.FAKE_FAIL ? 1 : 0)`,
    });
    for (const fail of ["", "1"]) {
      const temp = fresh("runner");
      const r = runStep(
        s,
        {
          RUNNER_TEMP: temp,
          PRODUCT,
          VERSION: "0.1.0-rc.1",
          TAURI_SIGNING_PRIVATE_KEY: "key-canary",
          TAURI_SIGNING_PRIVATE_KEY_PASSWORD: "password-canary",
          FAKE_FAIL: fail,
        },
        { bin: fakes.bin },
      );
      assert.equal(r.status, fail ? 1 : 0, r.stderr);
      const call = fakes.calls().at(-1).argv;
      const key = join(temp, "signing", "updater.key");
      assert.deepEqual(call, [
        "scripts/minisign.mjs",
        "sign",
        join(temp, "out", `${PRODUCT}.app.tar.gz`),
        "--key-file",
        key,
        "--version",
        "0.1.0-rc.1",
      ]);
      const seen = JSON.parse(readFileSync(join(fakes.state, "seen.json"), "utf8"));
      assert.deepEqual(seen, {
        k: key,
        mode: 0o600,
        key: "key-canary\n",
        inEnv: false,
        password: "password-canary",
      });
      assert.ok(!existsSync(key), "the key file is removed");
      assert.doesNotMatch(r.stdout + r.stderr, /canary/);
    }
  });

  test("sign-macos › Keep the files: the DMG alone without the updater set, with the archive and its .sig with it, their sums, whose sha256 is the output; a file missing fails", () => {
    const s = step(WF, SIGN, "Keep the files");
    const env = { PRODUCT, VERSION: "0.1.0-rc.1" };
    const made = {
      [DMG]: "a dmg",
      [ARCHIVE]: "an archive",
      [`${ARCHIVE}.sig`]: "a sig",
      [`${PRODUCT}-notarize.zip`]: "zip",
    };
    const off = runStep(s, { ...env, UPDATES: "off", RUNNER_TEMP: runnerTemp("out", made) });
    assert.equal(off.status, 0, off.stderr);
    assert.deepEqual(
      readdirSync(join(off.temp, "release")).sort(),
      [DMG, "SHA256SUMS-macos.txt"].sort(),
    );
    const offSums = readFileSync(join(off.temp, "release", "SHA256SUMS-macos.txt"), "utf8");
    assert.equal(offSums, `${sha256("a dmg")}  ${DMG}\n`);
    assert.deepEqual(off.outputs, { sums: sha256(offSums) });
    const on = runStep(s, { ...env, UPDATES: "on", RUNNER_TEMP: runnerTemp("out", made) });
    assert.equal(on.status, 0, on.stderr);
    assert.deepEqual(
      readdirSync(join(on.temp, "release")).sort(),
      [DMG, ARCHIVE, `${ARCHIVE}.sig`, "SHA256SUMS-macos.txt"].sort(),
    );
    const onSums = readFileSync(join(on.temp, "release", "SHA256SUMS-macos.txt"), "utf8");
    assert.equal(
      onSums,
      `${sha256("a dmg")}  ${DMG}\n${sha256("an archive")}  ${ARCHIVE}\n${sha256("a sig")}  ${ARCHIVE}.sig\n`,
    );
    assert.deepEqual(on.outputs, { sums: sha256(onSums) });
    for (const [updates, files, missing] of [
      ["off", { [PACKED]: "x" }, DMG],
      ["on", { [DMG]: "d", [ARCHIVE]: "a" }, `${ARCHIVE}.sig`],
      ["on", { [DMG]: "d", [`${ARCHIVE}.sig`]: "s" }, ARCHIVE],
    ]) {
      const r = runStep(s, { ...env, UPDATES: updates, RUNNER_TEMP: runnerTemp("out", files) });
      assert.equal(r.status, 1, missing);
      assert.match(
        r.stdout,
        new RegExp(
          `::error::${missing.replace(/\./g, "\\.")} was not made \\(updates: ${updates}\\)`,
        ),
      );
      assert.deepEqual(r.outputs, {});
    }
  });

  test("sign-macos › Remove the signing material: the folder goes even when the delete fails, and the step fails then", () => {
    const s = WF.jobs[SIGN].steps.at(-1);
    assert.equal(s.name, "Remove the signing material");
    for (const [fail, status] of [
      ["", 0],
      ["1", 1],
    ]) {
      const fakes = fakeBin(fresh("fake-bash"), { bash: "process.exit(env.FAKE_FAIL ? 1 : 0)" });
      const temp = runnerTemp("signing", { "AuthKey.p8": "key", "x.keychain-db": "kc" });
      const r = runStep(s, { RUNNER_TEMP: temp, FAKE_FAIL: fail }, { bin: fakes.bin });
      assert.equal(r.status, status, r.stderr);
      assert.deepEqual(fakes.calls()[0].argv, [
        "scripts/ci-keychain.sh",
        "delete",
        join(temp, "signing"),
      ]);
      assert.ok(!existsSync(join(temp, "signing")));
    }
  });

  test("attach › The signing job's files: the files of the run with their sums pass; another sum, a missing, swapped or extra file, or sums that list otherwise fail", () => {
    const s = step(WF, "attach", "The signing job's files");
    const env = { PRODUCT, VERSION: "0.1.0-rc.1" };
    const sub = join("release", "macos");
    const sumsOf = (files) =>
      Object.entries(files)
        .map(([name, content]) => `${sha256(content)}  ${name}\n`)
        .join("");
    const check = (updates, files, sums = sumsOf(files), given = sha256(sums), extra = {}) =>
      runStep(s, {
        ...env,
        UPDATES: updates,
        SUMS: given,
        RUNNER_TEMP: runnerTemp(sub, { ...files, "SHA256SUMS-macos.txt": sums, ...extra }),
      });
    const dmgOnly = { [DMG]: "dmg" };
    const all = { [DMG]: "dmg", [ARCHIVE]: "archive", [`${ARCHIVE}.sig`]: "sig" };
    assert.equal(check("off", dmgOnly).status, 0);
    const ok = check("on", all);
    assert.equal(ok.status, 0, ok.stdout + ok.stderr);
    const cases = [
      ["off", dmgOnly, sumsOf(dmgOnly), "0".repeat(64)],
      ["off", dmgOnly, sumsOf(dmgOnly), ""],
      ["off", dmgOnly, sumsOf(dmgOnly), "not-a-sum"],
      ["on", dmgOnly],
      ["off", all],
      ["on", { ...all, [ARCHIVE]: "swapped" }, sumsOf(all)],
      ["off", dmgOnly, sumsOf(dmgOnly), undefined, { "extra.txt": "x" }],
      ["off", { [PACKED]: "dmg" }],
      ["on", all, sumsOf({ [DMG]: "dmg", [ARCHIVE]: "archive" })],
    ];
    for (const [updates, files, sums, given, extra] of cases) {
      const r = check(updates, files, sums, given, extra);
      assert.notEqual(r.status, 0, `${updates} ${Object.keys(files)} ${given}`);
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

  test("publish › Publish the updates: the .sig attached downloaded, publish-update.mjs run for both keys of macOS; no .sig fails before it", () => {
    const s = step(WF, "publish", "Publish the updates");
    assert.equal(s.if, IF_UPDATES);
    const run = (sig) => {
      const fakes = fakeBin(fresh("fake-publish"), {
        gh: `
const dir = argv[argv.indexOf("--dir") + 1], name = argv[argv.indexOf("--pattern") + 1]
if (env.FAKE_SIG !== undefined) fs.writeFileSync(path.join(dir, name), env.FAKE_SIG)`,
        node: "",
      });
      const r = runStep(
        s,
        { PRODUCT, ...(sig === undefined ? {} : { FAKE_SIG: sig }) },
        {
          bin: fakes.bin,
          cwd: fresh("cwd"),
        },
      );
      return { ...r, calls: fakes.calls() };
    };
    const ok = run("a signature");
    assert.equal(ok.status, 0, ok.stdout + ok.stderr);
    const u = join(ok.temp, "updates");
    assert.deepEqual(
      ok.calls.map((c) => [c.tool, ...c.argv]),
      [
        ["gh", "release", "download", "v0.1.0-rc.1", "--dir", u, "--pattern", `${ARCHIVE}.sig`],
        [
          "node",
          "scripts/publish-update.mjs",
          "v0.1.0-rc.1",
          "--platforms",
          "darwin-aarch64,darwin-x86_64",
          "--artifact",
          join(u, ARCHIVE),
          "--signature",
          join(u, `${ARCHIVE}.sig`),
        ],
      ],
    );
    for (const sig of [undefined, ""]) {
      const r = run(sig);
      assert.equal(r.status, 1);
      assert.match(r.stdout, /::error::the updates are on, but the release holds no/);
      assert.ok(!r.calls.some((c) => c.tool === "node"));
    }
  });

  test("every script the workflow names exists", () => {
    const paths = new Set([...raw.matchAll(/scripts\/[\w.-]+\.(?:mjs|sh)/g)].map((m) => m[0]));
    assert.ok(paths.size >= 4);
    for (const p of paths) assert.ok(existsSync(join(REPO, p)), p);
    assert.deepEqual(readdirSync(join(REPO, ".github", "workflows")).includes("ci.yml"), true);
  });
});
