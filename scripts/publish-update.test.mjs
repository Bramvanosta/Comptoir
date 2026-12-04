// node --test scripts/*.test.mjs (pnpm check:release)
//
// scripts/publish-update.mjs, after Ranch's, against an in-memory GitHub: never the real one.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import {
  assetDownloadUrl,
  buildManifest,
  channelsFor,
  compareVersions,
  createGitHub,
  FEED_TAG,
  KNOWN_PLATFORMS,
  parseArgs,
  parseVersion,
  publishUpdate,
  supersedes,
  uploadUrl,
} from "./publish-update.mjs";

const REPO = join(import.meta.dirname, "..");
const SCRIPT = join(import.meta.dirname, "publish-update.mjs");
// An example of an application and its repository, fictional.
const PRODUCT = "Salon";
const REPOSITORY = "example/salon";
const ARCHIVE = `${PRODUCT}.app.tar.gz`;
const MAC = ["darwin-aarch64", "darwin-x86_64"];

test("versions parse with or without the v, and anything else does not", () => {
  assert.deepEqual(parseVersion("v0.2.0"), { core: [0, 2, 0], pre: [] });
  assert.deepEqual(parseVersion("0.2.0-rc.10"), { core: [0, 2, 0], pre: ["rc", "10"] });
  assert.equal(parseVersion("latest"), null);
  assert.equal(parseVersion(undefined), null);
});

test("semver precedence: a release is newer than its own release candidates", () => {
  const sorted = ["0.2.0", "0.2.0-rc.10", "0.10.0", "0.2.0-rc.2", "0.2.1-rc.1", "0.2.0-rc.9"].sort(
    compareVersions,
  );
  assert.deepEqual(sorted, [
    "0.2.0-rc.2",
    "0.2.0-rc.9",
    "0.2.0-rc.10",
    "0.2.0",
    "0.2.1-rc.1",
    "0.10.0",
  ]);
  assert.equal(compareVersions("v0.2.0", "0.2.0"), 0);
  assert.throws(() => compareVersions("0.2.0", "soon"));
});

test("the feed is the static JSON Tauri's updater reads, for the two keys of macOS", () => {
  assert.deepEqual(KNOWN_PLATFORMS, MAC);
  const entry = { signature: "c2ln", url: `https://github.com/${REPOSITORY}/x` };
  assert.deepEqual(
    buildManifest({
      version: "0.2.0",
      notes: "Salon 0.2.0",
      pubDate: "2026-09-21T16:00:00.000Z",
      platforms: { "darwin-aarch64": entry, "darwin-x86_64": entry },
    }),
    {
      version: "0.2.0",
      notes: "Salon 0.2.0",
      pub_date: "2026-09-21T16:00:00.000Z",
      platforms: { "darwin-aarch64": entry, "darwin-x86_64": entry },
    },
  );
});

test("the arguments: one archive serves both Mac architectures", () => {
  assert.deepEqual(
    parseArgs([
      "v0.2.0",
      "--platforms",
      "darwin-aarch64,darwin-x86_64",
      "--artifact",
      "a.tar.gz",
      "--signature",
      "a.tar.gz.sig",
    ]),
    { tag: "v0.2.0", platforms: MAC, artifact: "a.tar.gz", signature: "a.tar.gz.sig" },
  );
  assert.deepEqual(parseArgs(["v0.2.0"]).platforms, []);
});

test("download URLs, upload URLs and channels", () => {
  assert.equal(
    assetDownloadUrl(REPOSITORY, "v0.3.0-rc.1", ARCHIVE),
    `https://github.com/${REPOSITORY}/releases/download/v0.3.0-rc.1/Salon.app.tar.gz`,
  );
  assert.equal(
    uploadUrl("https://uploads.github.com/repos/o/r/releases/7/assets{?name,label}", "rc.json"),
    "https://uploads.github.com/repos/o/r/releases/7/assets?name=rc.json",
  );
  assert.deepEqual(channelsFor("0.3.0-rc.1"), ["rc.json"]);
  assert.deepEqual(channelsFor("0.3.0"), ["rc.json", "latest.json"]);
  assert.ok(supersedes("0.3.0", undefined));
  assert.ok(supersedes("0.3.0", "0.3.0")); // a re-run rewrites its own feed
  assert.ok(supersedes("0.3.0", "0.3.0-rc.4"));
  assert.ok(!supersedes("0.3.0-rc.2", "0.3.0"));
});

test("the endpoint of tauri.conf.json is the feed's latest.json on the repository's update-feed", () => {
  const conf = JSON.parse(readFileSync(join(REPO, "src-tauri", "tauri.conf.json"), "utf8"));
  // The repository, Bramvanosta/<product name>, read from the configuration: the product name is
  // written in tauri.conf.json alone (CPT-18.2).
  assert.deepEqual(conf.plugins.updater.endpoints, [
    assetDownloadUrl(`Bramvanosta/${conf.productName}`, FEED_TAG, "latest.json"),
  ]);
  assert.equal(conf.bundle.createUpdaterArtifacts, false);
});

/** An in-memory GitHub with the surface `publishUpdate` uses. */
function fakeGitHub() {
  const releases = new Map();
  let nextId = 1;
  const created = [];
  const find = (asset) =>
    [...releases.values()].flatMap((r) => r.assets).find((a) => a.id === asset.id);
  const gh = {
    releases,
    created,
    addRelease(tag, fields = {}) {
      const id = nextId++;
      const release = {
        id,
        tag_name: tag,
        upload_url: `https://uploads.example/releases/${id}/assets{?name,label}`,
        assets: [],
        ...fields,
      };
      releases.set(tag, release);
      return release;
    },
    feed: (name) => {
      const asset = releases.get("update-feed")?.assets.find((a) => a.name === name);
      return asset && JSON.parse(asset.body);
    },
    async releaseByTag(tag) {
      return releases.get(tag) ?? null;
    },
    async createRelease(fields) {
      if (releases.has(fields.tag_name)) return null;
      created.push(fields);
      return gh.addRelease(fields.tag_name, fields);
    },
    async assets(release) {
      return releases.get(release.tag_name).assets.map(({ id, name }) => ({ id, name }));
    },
    async download(asset) {
      return find(asset).body;
    },
    async upload(release, name, body) {
      const asset = { id: nextId++, name, body: String(body) };
      releases.get(release.tag_name).assets.push(asset);
      return { id: asset.id, name };
    },
    async remove(asset) {
      for (const r of releases.values()) r.assets = r.assets.filter((a) => a.id !== asset.id);
      return null;
    },
    async rename(asset, name) {
      const owner = [...releases.values()].find((r) => r.assets.some((a) => a.id === asset.id));
      if (owner.assets.some((a) => a.name === name)) return null;
      find(asset).name = name;
      return { id: asset.id, name };
    },
  };
  return gh;
}

const publish = (gh, tag, overrides = {}) =>
  publishUpdate({
    gh,
    repository: REPOSITORY,
    product: PRODUCT,
    tag,
    platforms: MAC,
    artifact: { name: ARCHIVE, read: () => `bytes of ${tag}` },
    signature: `sig of ${tag}`,
    notes: `${PRODUCT} ${tag.slice(1)}`,
    now: new Date("2026-10-27T12:00:00.000Z"),
    log: () => {},
    wait: async () => {},
    ...overrides,
  });

const names = (gh, tag) =>
  gh.releases
    .get(tag)
    .assets.map((a) => a.name)
    .sort();

test("AC3 a stable tag: latest.json and rc.json name it, each key pointing at its archive and signature", async () => {
  const gh = fakeGitHub();
  const release = gh.addRelease("v0.3.0");
  // The job attach put the archive on the release before: it is not uploaded twice.
  await gh.upload(release, ARCHIVE, "attached");
  await publish(gh, "v0.3.0");
  const entry = {
    signature: "sig of v0.3.0",
    url: `https://github.com/${REPOSITORY}/releases/download/v0.3.0/${ARCHIVE}`,
  };
  assert.deepEqual(gh.feed("latest.json"), {
    version: "0.3.0",
    notes: "Salon 0.3.0",
    pub_date: "2026-10-27T12:00:00.000Z",
    platforms: { "darwin-aarch64": entry, "darwin-x86_64": entry },
  });
  assert.deepEqual(gh.feed("rc.json"), gh.feed("latest.json"));
  assert.deepEqual(names(gh, "v0.3.0"), [
    ARCHIVE,
    "platform-darwin-aarch64.json",
    "platform-darwin-x86_64.json",
  ]);
  assert.equal(gh.releases.get("v0.3.0").assets.find((a) => a.name === ARCHIVE).body, "attached");
  // The feed: created once, a pre-release never marked the latest, one asset per channel.
  assert.equal(gh.created.length, 1);
  assert.equal(gh.created[0].tag_name, "update-feed");
  assert.equal(gh.created[0].prerelease, true);
  assert.equal(gh.created[0].make_latest, "false");
  assert.deepEqual(names(gh, "update-feed"), ["latest.json", "rc.json"]);
});

test("AC3 a stable tag then a candidate: latest.json the stable, rc.json the candidate; no channel ever goes back", async () => {
  const gh = fakeGitHub();
  for (const tag of ["v0.3.0-rc.1", "v0.3.0", "v0.3.1-rc.1"]) gh.addRelease(tag);

  await publish(gh, "v0.3.0");
  await publish(gh, "v0.3.1-rc.1");
  assert.equal(gh.feed("latest.json").version, "0.3.0");
  assert.equal(gh.feed("rc.json").version, "0.3.1-rc.1");
  assert.match(gh.feed("latest.json").platforms["darwin-x86_64"].url, /\/v0\.3\.0\/Salon\.app/);
  assert.equal(gh.feed("latest.json").platforms["darwin-x86_64"].signature, "sig of v0.3.0");
  assert.match(gh.feed("rc.json").platforms["darwin-aarch64"].url, /\/v0\.3\.1-rc\.1\/Salon\.app/);
  assert.equal(gh.feed("rc.json").platforms["darwin-aarch64"].signature, "sig of v0.3.1-rc.1");

  // Later runs of older tags, a re-run of the stable one included: nothing moves back.
  await publish(gh, "v0.3.0-rc.1");
  await publish(gh, "v0.3.0");
  assert.equal(gh.feed("latest.json").version, "0.3.0");
  assert.equal(gh.feed("rc.json").version, "0.3.1-rc.1");
  assert.deepEqual(names(gh, "update-feed"), ["latest.json", "rc.json"]);
});

test("a candidate alone moves rc.json only", async () => {
  const gh = fakeGitHub();
  gh.addRelease("v0.3.0-rc.1");
  await publish(gh, "v0.3.0-rc.1");
  assert.equal(gh.feed("rc.json").version, "0.3.0-rc.1");
  assert.equal(gh.feed("latest.json"), undefined);
});

test("a re-run heals a feed that misses a platform, and uploads an archive the release lacks", async () => {
  const gh = fakeGitHub();
  const release = gh.addRelease("v0.3.0");
  const feed = gh.addRelease("update-feed", { prerelease: true });
  await gh.upload(
    feed,
    "rc.json",
    JSON.stringify({ version: "0.3.0", platforms: { "darwin-aarch64": {} } }),
  );
  await publish(gh, "v0.3.0");
  assert.deepEqual(Object.keys(gh.feed("rc.json").platforms), MAC);
  assert.equal(release.assets.find((a) => a.name === ARCHIVE).body, "bytes of v0.3.0");
  assert.equal(gh.created.length, 0);
});

test("no release for the tag: it says so instead of publishing a feed", async () => {
  const gh = fakeGitHub();
  await assert.rejects(publish(gh, "v0.3.0"), /no release for v0\.3\.0/);
  assert.equal(gh.releases.has("update-feed"), false);
});

test("downloads follow GitHub's redirect without sending the token there", async () => {
  const calls = [];
  const fetch = async (url, init = {}) => {
    calls.push({ url, authorization: init.headers?.authorization });
    if (url.endsWith("/releases/assets/42"))
      return new Response(null, {
        status: 302,
        headers: { location: "https://objects.example/x?sig=1" },
      });
    return new Response('{"version":"0.3.0"}', { status: 200 });
  };
  const gh = createGitHub({ token: "t0ken", repository: "o/r", fetch });
  assert.equal(await gh.download({ id: 42, name: "rc.json" }), '{"version":"0.3.0"}');
  assert.deepEqual(calls, [
    { url: "https://api.github.com/repos/o/r/releases/assets/42", authorization: "Bearer t0ken" },
    { url: "https://objects.example/x?sig=1", authorization: undefined },
  ]);
});

test("the command line stops before any call on a missing token, tag, argument or platform", () => {
  const run = (args, env = {}) =>
    spawnSync(process.execPath, [SCRIPT, ...args], {
      encoding: "utf8",
      env: { PATH: "/usr/bin:/bin", GITHUB_TOKEN: "t", GITHUB_REPOSITORY: REPOSITORY, ...env },
    });
  const ok = ["--platforms", "darwin-aarch64", "--artifact", "a", "--signature", "a.sig"];
  for (const [args, env, said] of [
    [["main", ...ok], {}, /"main" is not a version tag/],
    [["v0.1.0", ...ok], { GITHUB_TOKEN: "" }, /GITHUB_TOKEN is not set/],
    [["v0.1.0", ...ok], { GITHUB_REPOSITORY: "" }, /GITHUB_REPOSITORY is not set/],
    [["v0.1.0", "--artifact", "a", "--signature", "a.sig"], {}, /--platforms, --artifact/],
    [
      ["v0.1.0", "--platforms", "linux-x86_64", "--artifact", "a", "--signature", "a.sig"],
      {},
      /unknown platform "linux-x86_64"/,
    ],
  ]) {
    const r = run(args, env);
    assert.equal(r.status, 1, args.join(" "));
    assert.match(r.stderr, said);
  }
});
