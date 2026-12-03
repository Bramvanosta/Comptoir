# Releasing

Comptoir is released from a version tag by `.github/workflows/release.yml`, after Ranch's release
workflow and its `docs/releasing.md`. The workflow builds one universal macOS application without
any secret and attaches it to the tag's GitHub release. Since CPT-18.5 that application is unsigned
and packed as `Comptoir_<version>_universal.app.tar.gz`. The Developer ID signature, the
notarization and the DMG come with CPT-18.6, on a fresh runner between the build and the
attachment; the signed update archive and its feed with CPT-18.7. CI is described in
[`../.github/workflows/README.md`](../.github/workflows/README.md).

The release uses the workflow's own `GITHUB_TOKEN`: there is no token to create or rotate.

## How to tag

```sh
git tag -a v0.1.0-rc.1 -m "Comptoir 0.1.0-rc.1" && git push origin v0.1.0-rc.1   # pre-release
git tag -a v0.1.0 -m "Comptoir 0.1.0" && git push origin v0.1.0                   # release
```

(Examples.) Tags are annotated (`-a`): they keep who tagged and when. Only the admin role may
create, move or delete a `v*` tag (the ruleset "Release", [`tickets/18-desktop-shell-release/public-repository.md`](tickets/18-desktop-shell-release/public-repository.md)).

Tag a commit of `main` once its CI on `main` has passed. A change reaches `main` by a pull request
merged by squash, and the push of that merge runs `ci.yml` on `main`: the job `release` asks for
that run, of that very commit, and stops otherwise (`scripts/check-release-commit.sh`). A tag pushed
right after the merge waits for that CI, up to 25 minutes; past that, re-run the failed jobs once it
is green. A push GitHub took during an outage can start no run, and nothing starts one afterwards:
the check then stops saying no run was found, and the next merged change is tagged instead.

The tag is the version. `scripts/set-version.mjs` writes it into `package.json`,
`src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and the app crate's entry of
`src-tauri/Cargo.lock` inside each job that needs it: nothing to bump by hand, nothing committed
back. It accepts `vX.Y.Z` (a release) and `vX.Y.Z-rc.N` (a pre-release, `N` from 1) and refuses
any other tag, which stops the release before anything is built.

## The jobs

The build runs the code of every dependency, so it holds nothing; the jobs that hold the token run
no build tool ([What the workflow trusts](#what-the-workflow-trusts)).

| Job | Runner | Holds | Does |
|---|---|---|---|
| **release** | `ubuntu-24.04`, Node 24 | the `release` environment, whose secrets it sees only as set or not; `contents: write`, `actions: read` | the version from the tag (`scripts/set-version.mjs`); the commit on `main` with a green CI on `main` (`scripts/check-release-commit.sh`); what the environment holds, each set of secrets all or nothing (`scripts/release-preflight.mjs`: a partial set fails here, naming what is missing, before anything is built; an absent set is a warning that says what ships without it); the release created as a **draft**, a pre-release for `-rc.N`, or updated by a re-run. Its notes say how to install, that the build is unsigned, and how to verify a file. |
| **build-macos** | `macos-15`, the Node of `.node-version` | no secret, no variable, no environment; the automatic `GITHUB_TOKEN` with `contents: read` alone, handed to no step | `pnpm install --frozen-lockfile` (no cache: every package fetched afresh), the Rust of `rust-toolchain.toml` with the targets `aarch64-apple-darwin` and `x86_64-apple-darwin`, the version, then the build in three steps, as Ranch's: `pnpm tauri build --target universal-apple-darwin --no-bundle -- --locked`, which builds every binary of the crate for both architectures but merges only the main one; `lipo -create` of `comptoir-mcp`, the other `[[bin]]` that needs no feature, into `target/universal-apple-darwin/release`, where the bundler may look for it; then `pnpm tauri bundle --target universal-apple-darwin --features desktop --bundles app`. One universal application, minimum macOS 10.13, unsigned. A step checks that every binary of `Contents/MacOS`, the main one first among them, holds both `x86_64` and `arm64` (`lipo -verify_arch`, whatever the order `lipo -archs` prints them in), and prints the minimum system version. The application is packed with `/usr/bin/tar` (its links and modes kept, no extended attribute) as `Comptoir_<version>_universal.app.tar.gz`, its sha256 given as the job's output, and uploaded as the artifact `macos-unsigned`, kept 3 days. |
| **attach** | `ubuntu-24.04` | `contents: write`, and `id-token: write` with `attestations: write` for the attestation; no secret | checks that the artifact holds that file alone and that it is the very file the build packed (its sha256), then `scripts/attach-release.sh macos`: `SHA256SUMS-macos.txt` and `gh release upload --clobber`. Then a **build provenance attestation** of the packed application, the one file `SHA256SUMS-macos.txt` lists (`actions/attest-build-provenance`); the sums file itself is not attested. |
| **publish** | `ubuntu-24.04` | `contents: write` | makes the release public: a pre-release for `-rc.N`, the latest release otherwise. A release already public is left as it is. |

Each job waits for the one before it: nothing is built before the job `release` has checked the
tag, the commit and the secrets.

**Re-runs.** Re-running a job replaces what it had attached, public release or not, and the job
`release` updates its release rather than failing on it: keep the repository's *immutable releases*
setting off (Settings, General, Releases).

## Opening an unsigned build

Until CPT-18.6, the application is not signed with a Developer ID nor notarized: once downloaded,
macOS quarantines it and refuses to open it ("Apple could not verify that Comptoir.app is free of
malware"). For a build you trust, after moving it to Applications:

```sh
xattr -dr com.apple.quarantine /Applications/Comptoir.app
```

or System Settings, Privacy and Security, *Open Anyway*, right after the refused launch (on High
Sierra: right-click the application, *Open*).

## Verifying a download

The packed application has its line in `SHA256SUMS-macos.txt` and a build provenance attestation:

```sh
gh attestation verify Comptoir_0.1.0-rc.1_universal.app.tar.gz --repo Bramvanosta/Comptoir
```

(An example.) It checks the file's sha256 against an attestation GitHub keeps, signed for a run of
this repository's `release.yml`; `--signer-workflow Bramvanosta/Comptoir/.github/workflows/release.yml`
and `--source-ref refs/tags/<tag>` narrow it to that workflow and that tag.

## Secrets: the `release` environment

The signing secrets live in the **`release` environment**, never in the repository's secrets: only a
job that names the environment can read them, and only on a `v*` tag (its deployment rule, below).
Since CPT-18.5 only the job `release` names it, and it reads each secret as set or not
(`HAS_<NAME>: ${{ secrets.<NAME> != '' }}`), never its value. Each set is optional, and all or
nothing: a set with some of its secrets fails the job `release`, naming the missing ones.

| Set | Secrets | Without it |
|---|---|---|
| Apple | `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_TEAM_ID`, `APPLE_API_KEY`, `APPLE_API_ISSUER`, `APPLE_API_KEY_P8` | the application is not signed with a Developer ID nor notarized, and Gatekeeper refuses it once downloaded |

The Apple set is read by the signing job of CPT-18.6, which says how to make each secret; until then
a whole set is checked and not used, and the application stays unsigned. The updater set
(`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`) joins the check with CPT-18.7.
Each secret is set with `gh secret set <name> --env release --repo Bramvanosta/Comptoir`.

## GitHub settings, by hand

The workflow writes none of these. They are in place since 2026-12-03, as
[`tickets/18-desktop-shell-release/public-repository.md`](tickets/18-desktop-shell-release/public-repository.md)
records them, and are what the workflow relies on:

1. **The environment `release`**, its deployments limited to the tags `v*` and nothing else: a run
   from a branch, a pull request or any other tag cannot reach its secrets. No required reviewer:
   the job `release` would wait for one at every tag.
2. **The ruleset "Release"** on the tags `v*`: only the admin role creates, moves or deletes a
   version tag, which is what reaches the environment.
3. **The ruleset "Main"** on `main`: a pull request, merged by squash once `check`, `component` and
   `desktop` passed; no force push, no deletion. A tag must be a commit of `main` whose CI passed:
   this protection is what makes that mean something.
4. **Immutable releases** stays off: see *Re-runs* above.

## What the workflow trusts

- It runs on pushed `v*` tags only, never on a pull request, with read-only permissions by default;
  `contents: write` only on the jobs that call `gh` (`release`, `attach`, `publish`), which run no
  build tool; the job token only in the steps that call `gh`. Every action is pinned to the commit
  of an exact release, the tag written beside it (`# v7.0.1`), and listed in
  `scripts/fixtures/action-pins.mjs`; checkouts keep no credential; no `${{ }}` is expanded inside a
  script: values come through `env:`.
- **The build holds nothing worth stealing.** It runs the code of every dependency (pnpm's packages
  and their install scripts, cargo's build scripts and proc macros, the Tauri CLI), so it holds no
  secret, no variable and no environment, and no step is handed a token: the job's automatic
  `GITHUB_TOKEN` has `contents: read` alone, the read of a public repository. The jobs around it run this repository's
  scripts alone, on Node 24 that installs nothing: `scripts/set-version.mjs` and
  `scripts/release-preflight.mjs`, which import Node.js built-ins only, and the shell scripts
  `scripts/check-release-commit.sh` and `scripts/attach-release.sh`.
- **What the build packed is what gets attached.** The job `attach` checks that the artifact is the
  very file the build packed (its sha256, passed as a job output) before it attaches it. It trusts
  the build itself: a compromised dependency could still put its own code into the application.
  What holds: pnpm installs exactly `pnpm-lock.yaml`, each package checked against its integrity
  hash, from the registry and never from a cache another workflow wrote; cargo builds exactly
  `Cargo.lock` (`--locked`); Rust comes from the runner's `rustup` at `rust-toolchain.toml`'s
  version. What it does not cover: a package or crate whose published version is itself malicious,
  and the runner image.
- **Build provenance attestations.** The job `attach` attests the packed application, the file
  `SHA256SUMS-macos.txt` lists: a statement signed with Sigstore and kept by GitHub that this file
  (its sha256) came out of `release.yml` in this repository, at this tag and commit, in this run.
  The sums file itself is not attested: it serves to check a download with `shasum -a 256 -c`. The OIDC token that signs it is minted in
  `attach` alone, which runs no build tool.
- `scripts/release-workflow.test.mjs` reads the workflow as data and holds it to these rules, each
  with a mutation of the workflow it must catch, and runs the steps' scripts against stand-ins;
  `scripts/workflows.test.mjs` holds every workflow to the pins, the checkouts, the scripts without
  expressions, the permissions and the secrets. The scripts have their own tests against stand-ins
  (`set-version.test.mjs`, `check-release-commit.test.mjs`, `release-preflight.test.mjs`,
  `attach-release.test.mjs`). All are `node --test` suites, run by `pnpm check:release`, part of
  `pnpm check`: no test reaches GitHub.
- **Only a real run proves the whole chain**, first the tag of
  [`tickets/18-desktop-shell-release/evidence/18.5.md`](tickets/18-desktop-shell-release/evidence/18.5.md):
  the universal build on `macos-15` in its three steps, the merge of `comptoir-mcp` and whether
  the bundle holds it, `lipo` and `plutil` on the real bundle, `/usr/bin/tar`, the
  artifact upload and download between jobs, the environment's deployment rule, the answers of the
  GitHub API to the commit check, `gh release` on the real release, and the attestation (the OIDC
  token, Sigstore, `gh attestation verify` on a downloaded file).
