# Releasing

Comptoir is released from a version tag by `.github/workflows/release.yml`, after Ranch's release
workflow and its `docs/releasing.md`. The workflow builds one universal macOS application without
any secret, signs it on a fresh runner that runs no code of a dependency, and attaches it to the
tag's GitHub release as `Comptoir_<version>_universal.dmg`. Since CPT-18.6 the application is
signed with Bram's Developer ID and notarized, and so is the DMG, when the `release` environment
holds the Apple set; without it the application is signed ad hoc and the DMG unsigned. Since
CPT-18.7 the release also ships `Comptoir.app.tar.gz`, the archive Tauri's updater installs, signed
with Bram's updater key, and publishes it to the feed the application reads
([Updates](#updates)), when the environment holds the updater set. CI is described in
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

The build runs the code of every dependency, so it holds nothing; the job that holds the signing
keys runs on a fresh runner, installs nothing and runs this repository's scripts and the system's
tools only; the jobs that hold the token run no build tool
([What the workflow trusts](#what-the-workflow-trusts)).

| Job | Runner | Holds | Does |
|---|---|---|---|
| **release** | `ubuntu-24.04`, Node 24 | the `release` environment, whose secrets it sees only as set or not; `contents: write`, `actions: read` | the version from the tag (`scripts/set-version.mjs`); the commit on `main` with a green CI on `main` (`scripts/check-release-commit.sh`); what the environment holds, each set of secrets all or nothing (`scripts/release-preflight.mjs`: a partial set fails here, naming what is missing, before anything is built; an absent set is a warning that says what ships without it); the release created as a **draft**, a pre-release for `-rc.N`, or updated by a re-run. Its notes say how to install the DMG, whether the application is signed and notarized (and how to open it when it is not), and how to verify a file. It gives `signed=true` or `false` (the Apple set) and `updates=on` or `off` (the updater set) to the jobs after it. |
| **build-macos** | `macos-15`, the Node of `.node-version` | no secret, no variable, no environment; the automatic `GITHUB_TOKEN` with `contents: read` alone, handed to no step | `pnpm install --frozen-lockfile` (no cache: every package fetched afresh), the Rust of `rust-toolchain.toml` with the targets `aarch64-apple-darwin` and `x86_64-apple-darwin`, the version, then the build in three steps, as Ranch's: `pnpm tauri build --target universal-apple-darwin --no-bundle -- --locked`, which builds every binary of the crate for both architectures but merges only the main one; `lipo -create` of `comptoir-mcp`, the other `[[bin]]` that needs no feature, into `target/universal-apple-darwin/release`, where the bundler may look for it; then `pnpm tauri bundle --target universal-apple-darwin --features desktop --bundles app`. One universal application, minimum macOS 10.13, unsigned. A step checks that every binary of `Contents/MacOS`, the main one first among them, holds both `x86_64` and `arm64` (`lipo -verify_arch`, whatever the order `lipo -archs` prints them in), and prints the minimum system version. Another checks with `dyld_info -arch x86_64 -fixups` that no binary binds `SecTrustEvaluateWithError`, which macOS 10.13 lacks, at load, only lazily ([In the application](#in-the-application), "High Sierra"). The application is packed with `/usr/bin/tar` (its links and modes kept, no extended attribute) as `Comptoir_<version>_universal.app.tar.gz`, its sha256 given as the job's output, and uploaded as the artifact `macos-unsigned`, kept 3 days. |
| **sign-macos** | a fresh `macos-15`, Node 24 | the `release` environment: the Apple set and the updater set, each secret's value only in the steps that use it (`APPLE_SIGNING_IDENTITY` in two: the import checks it, the signing uses it); `contents: read` | installs nothing: checkout, Node, the artifact, then `bash scripts/ci-keychain.sh`, `node scripts/sign-macos.mjs`, `node scripts/minisign.mjs` and the system's tools (`security`, `/usr/bin/openssl`, `codesign`, `xcrun`, `hdiutil`, `spctl`, `ditto`, `xattr`, `/usr/bin/tar`, `shasum`). Checks that the artifact holds the packed application alone and that it is the very file the build packed (its sha256) before it unpacks it and before any key is on the runner. With the Apple set: the certificate into a temporary keychain, its key non-extractable (`scripts/ci-keychain.sh`), the App Store Connect key into a `0600` file; then `scripts/sign-macos.mjs --release`: `codesign` inside out (`comptoir-mcp` when the bundle holds it, then the application; the Developer ID, the hardened runtime, a secure timestamp, no entitlements), the application notarized as a `ditto` zip with the App Store Connect key and stapled, the DMG made by `hdiutil` (HFS+, the application and a link to Applications), signed, notarized and stapled; then `codesign --verify --deep --strict`, Gatekeeper (`spctl`: accepted, `source=Notarized Developer ID`) for the application and the DMG, both tickets, and `APPLE_TEAM_ID` on every signature. Without the Apple set: the application signed ad hoc and an unsigned DMG, said in a warning. With the updater set, `sign-macos.mjs --updater-archive` makes `Comptoir.app.tar.gz` from the application as it ships (stapled, in a signed release) with `/usr/bin/tar` (one `Comptoir.app` at its root, its links kept, no extended attribute, no AppleDouble file), and the step *Sign the update archive* writes the updater key to a `0600` file for one command, `scripts/minisign.mjs sign`, which refuses a key other than the `pubkey` of `tauri.conf.json` or a wrong password before it writes `Comptoir.app.tar.gz.sig`, and verifies its own signature; the file is removed when the step ends, also on a failure. The files (the DMG, and the archive with its `.sig` when the updates are on) and their `SHA256SUMS-macos.txt` are uploaded as the artifact `macos-signed`, kept 3 days, the sha256 of the sums file as the job's output. The keychain and every key file are removed in a last step that always runs. |
| **attach** | `ubuntu-24.04`, Node 24 | `contents: write`, and `id-token: write` with `attestations: write` for the attestation; no secret | checks that the sums file is the one the signing job made (its sha256), that the artifact holds exactly the files of the run (the DMG, and the archive with its `.sig` when the updates are on) and the sums, that the sums list exactly those files, and each file against them; then `scripts/attach-release.sh macos`: `SHA256SUMS-macos.txt` and `gh release upload --clobber`, except an update the feed already serves (*Re-runs*, below). Then a **build provenance attestation** of every file `SHA256SUMS-macos.txt` lists (`actions/attest-build-provenance`); the sums file itself is not attested. |
| **publish** | `ubuntu-24.04`, Node 24 | `contents: write` | makes the release public: a pre-release for `-rc.N`, the latest release otherwise. A release already public is left as it is. Then, with the updater set, downloads `Comptoir.app.tar.gz.sig` from the release and publishes the update with `scripts/publish-update.mjs` ([Updates](#updates)). |

Each job waits for the one before it: nothing is built before the job `release` has checked the
tag, the commit and the secrets.

**Re-runs.** Re-running a job replaces what it had attached, public release or not, and the job
`release` updates its release rather than failing on it: keep the repository's *immutable releases*
setting off (Settings, General, Releases). Except the update the feed already serves: once
`publish` has written `platform-darwin-*.json` on a release, installed copies are told to download
its `Comptoir.app.tar.gz` and check it against that signature, so `attach-release.sh` keeps the
published archive and `.sig` (downloaded, checked against the application's public key with
`minisign.mjs verify`, listed in the sums, not uploaded again) and replaces the rest.

## Opening an ad hoc build

A release made without the Apple set ships an application signed ad hoc, not with a Developer ID
nor notarized, in an unsigned DMG: once downloaded, macOS quarantines it and refuses to open it
("Apple could not verify that Comptoir.app is free of malware"). For a build you trust, after
moving it to Applications:

```sh
xattr -dr com.apple.quarantine /Applications/Comptoir.app
```

or System Settings, Privacy and Security, *Open Anyway*, right after the refused launch (on High
Sierra: right-click the application, *Open*).

## Verifying a download

The DMG, and the update archive with its `.sig`, have their lines in `SHA256SUMS-macos.txt` and a
build provenance attestation each:

```sh
gh attestation verify Comptoir_0.1.0-rc.1_universal.dmg --repo Bramvanosta/Comptoir
```

(An example.) It checks the file's sha256 against an attestation GitHub keeps, signed for a run of
this repository's `release.yml`; `--signer-workflow Bramvanosta/Comptoir/.github/workflows/release.yml`
and `--source-ref refs/tags/<tag>` narrow it to that workflow and that tag. A signed release is also
checked by macOS itself: `spctl -a -vv /Applications/Comptoir.app` says `accepted` and
`source=Notarized Developer ID`, and `codesign -dvv` names the team.

## Secrets: the `release` environment

The signing secrets live in the **`release` environment**, never in the repository's secrets: only a
job that names the environment can read them, and only on a `v*` tag (its deployment rule, below).
Two jobs name it: `release`, which reads each secret as set or not
(`HAS_<NAME>: ${{ secrets.<NAME> != '' }}`), never its value, and `sign-macos`, which reads each
value only in the steps that use it. Each set is optional, and all or nothing: a set with some of its
secrets fails the job `release`, naming the missing ones.

| Set | Secrets | Without it |
|---|---|---|
| Apple | `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_TEAM_ID`, `APPLE_API_KEY`, `APPLE_API_ISSUER`, `APPLE_API_KEY_P8` | the application is signed ad hoc and the DMG unsigned, said in a warning: Gatekeeper refuses it once downloaded ([Opening an ad hoc build](#opening-an-ad-hoc-build)) |
| Updater | `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | no update archive is made or signed and no update is published, said in a warning: installed copies stay on their version |

Each secret is set with `gh secret set <name> --env release --repo Bramvanosta/Comptoir`,
which reads the value on its standard input, never from its command line.

### The Apple set: how to make it

It needs a paid Apple Developer account (a free one cannot notarize), and the account holder's
role for the certificate.

1. developer.apple.com, Certificates, Identifiers and Profiles, Certificates: a **Developer ID
   Application** certificate (not *Apple Development*, not *Developer ID Installer*), from a
   certificate signing request made in Keychain Access. Install it, then export it from Keychain
   Access **with its private key**, and with Apple's Developer ID intermediate certificate
   (*Developer ID Certification Authority*) in the keychain, as a `.p12` with a password.
2. App Store Connect, Users and Access, Integrations, **App Store Connect API**: a *Team key* with
   the *Developer* role. Download its `AuthKey_<key id>.p8` (it can be downloaded once only) and
   note its key id and the issuer id shown above the keys.
3. The secrets of the `release` environment, each with `gh secret set <name> --env release --repo
   Bramvanosta/Comptoir` (examples of the shapes, not values):
   - `APPLE_CERTIFICATE`: the `.p12` in base64, `base64 -i certificate.p12 | gh secret set APPLE_CERTIFICATE --env release --repo Bramvanosta/Comptoir`;
   - `APPLE_CERTIFICATE_PASSWORD`: the `.p12`'s password;
   - `APPLE_SIGNING_IDENTITY`: the certificate's name as `security find-identity -v -p codesigning`
     prints it, `Developer ID Application: <name> (<team id>)`;
   - `APPLE_TEAM_ID`: the ten characters of the team id;
   - `APPLE_API_KEY`: the key id; `APPLE_API_ISSUER`: the issuer id;
   - `APPLE_API_KEY_P8`: the content of the `.p8`, `gh secret set APPLE_API_KEY_P8 --env release --repo Bramvanosta/Comptoir < AuthKey_<key id>.p8`.
     A key pasted from elsewhere, a password manager for one, is accepted in these forms too:
     surrounded by quotes or spaces, with literal `\n` (or `\r\n`) for its newlines, with CRLF,
     on one line with its BEGIN and END lines run into the body, or the base64 body alone without
     them. `scripts/apple-api-key.mjs` writes it back as a PKCS#8 PEM, its body wrapped at 64
     columns, and stops the job before any notarization unless it reads as an EC P-256 key; its one
     line says what is wrong and never any part of the value.
4. Delete the `.p12` and the `.p8` from the disk once the secrets are set (the certificate stays in
   the login keychain; a lost key is revoked and a new one made). Then tag: `sign-macos` signs,
   notarizes and staples; each notarization adds a few minutes.

In the signing job, the certificate goes into a temporary keychain (`scripts/ci-keychain.sh`): the
private key is imported **non-extractable** (`-x`: nothing can export it), usable without a
prompt by `codesign` and Apple-signed tools (its partition list `apple-tool:`, `apple:`,
`codesign:`, and `/usr/bin/codesign` trusted on import), every password reaches `security` on its standard input rather than
its command line, the keychain's own password is random, and the keychain is deleted and the
search list put back in a final step that always runs. The `.p8` is a `0600` file in a `0700`
folder under `$RUNNER_TEMP`, removed with it, written by `scripts/apple-api-key.mjs` from the
environment of the step "Signing material" alone, never from a command line. Notarization uses the App Store Connect key, whose
`.p8` goes to `notarytool` as a file: an Apple ID and its app-specific password, which would go on
its command line, are not used.

The application is signed for macOS 10.13 as for the latest: the hardened runtime and the secure
timestamp are ignored by the systems before them, and the DMG is HFS+, which High Sierra mounts.

### The updater set: the key pair

Bram made the pair on 2026-12-03 with `pnpm tauri signer generate`, its key id `5CC110C78059111E`.
The public key is `plugins.updater.pubkey` in `src-tauri/tauri.conf.json`, compiled into every
build: an installed application trusts only the key it was built with. The private key and its
password are the two secrets of the environment `release` and are kept in Bram's password
manager: **lose them and installed copies can never be updated again**. A new pair means a new
`pubkey` merged to `main` and every installed copy reinstalled by hand from a DMG.

```sh
gh secret set TAURI_SIGNING_PRIVATE_KEY --env release --repo Bramvanosta/Comptoir < <private key file>
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD --env release --repo Bramvanosta/Comptoir
```

The signing job writes the key to a `0600` file in its signing folder for the one command that
signs, and removes it when that step ends; its password reaches `minisign.mjs` in its environment,
never on a command line. `minisign.mjs` checks the key against the `pubkey` of `tauri.conf.json`
(a wrong password gives another key) and verifies the signature it made before it writes the
`.sig`. The tests use a throwaway pair of their own (`scripts/fixtures/minisign/`).

## Updates

The application updates itself from GitHub releases, after Ranch's (its `docs/releasing.md`,
"Auto-updates"); what the application does is [In the application](#in-the-application). GitHub's
`releases/latest/download/...` skips pre-releases and the application has a pre-release channel,
so the feeds live on one fixed release, **`update-feed`**, whose assets are replaced at every
publication:

```
releases/download/<tag>/Comptoir.app.tar.gz (+ .sig)   the universal archive, for both Mac architectures
releases/download/<tag>/platform-darwin-aarch64.json  { signature, url }
releases/download/<tag>/platform-darwin-x86_64.json   { signature, url }
releases/download/update-feed/latest.json             the newest release (stable tags)
releases/download/update-feed/rc.json                 the newest tag, pre-release or not
```

(all under `https://github.com/Bramvanosta/Comptoir/`). `update-feed` is a pre-release, so it is
never shown as the latest release; the first publication creates it. A feed is Tauri's static JSON:
`version`, `notes` (`Comptoir <version>`), `pub_date` and, under `platforms`, the keys
`darwin-aarch64` and `darwin-x86_64`, the ones the updater looks up on an Apple Silicon and on an
Intel Mac, both pointing at the one universal archive.

- **Two channels.** `tauri.conf.json` ships the endpoint `.../update-feed/latest.json`;
  `scripts/set-version.mjs` switches a pre-release build to `.../update-feed/rc.json`, and stops
  when that endpoint is not there once. So a pre-release is offered the next pre-release and the
  release, and a release is never offered a pre-release. The whole path can be rehearsed with two
  pre-release tags.
- **Who publishes.** The job `publish`, once the release is public:
  `scripts/publish-update.mjs <tag> --platforms darwin-aarch64,darwin-x86_64 --artifact ... --signature ...`
  writes `platform-<key>.json` on the tag's release (pointing at the archive `attach` uploaded),
  then **rebuilds** the feed from the platform files of the tag and writes it to `rc.json`, and to
  `latest.json` for a release. A channel is never moved back to an older version, so a re-run of
  an old tag leaves the channels alone; an asset is replaced through a temporary name, so a feed is
  never missing while it is rewritten. Without the updater set the job `release` says so and the
  step does not run.
- **Trust.** The archive's signature is verified by the updater against the public key compiled
  into the application, so whoever controls the downloads can withhold an update, never forge one.
- **Public downloads only.** An installed application downloads without credentials: the feed
  works because the repository is public (`publish-update.mjs` itself goes through the API).
- Replaying a publication by hand (an example; the release must be public):
  `GITHUB_TOKEN=$(gh auth token) GITHUB_REPOSITORY=Bramvanosta/Comptoir node scripts/publish-update.mjs v0.1.0-rc.1 --platforms darwin-aarch64,darwin-x86_64 --artifact Comptoir.app.tar.gz --signature Comptoir.app.tar.gz.sig`.

### In the application

Since CPT-18.8 (`src-tauri/src/updates/`, Tauri's updater plugin behind a port of the core), in
the background since CPT-25.29:

- **When.** At start, once the window is open, at most once a day by the clock of the station, and
  only while "Rechercher automatiquement" is on in the pane Mises à jour of Réglages (kept in
  `automatic-update-check` in the folder of the data). The last check that ended, its time and the
  newest version it knew of, is kept in `last-update-check` in the folder of the data: a start the
  same day after the update was installed reads no feed. A feed out of reach is asked again at the
  next start. "Rechercher maintenant" in the pane and "Rechercher les mises à jour…" in the menu of
  the application read it whatever the day and the setting. A development build never reads it.
- **What is offered.** The feed's version when it is newer than the application's, compared as
  semantic versions (`0.1.0-rc.2` after `0.1.0-rc.1`, `0.1.0` after both). It is downloaded at
  once, without a dialog, its signature verified, then a card at the foot of the sidebar says
  "Comptoir 0.1.0 est prêt" (an example), "Il s'installe quand tu quittes Comptoir.", with
  "Redémarrer" and "Nouveautés", which opens the window of its notes: the notes of the feed, one
  news a line, "Plus tard" and "Installer et redémarrer".
- **When it is installed.** When the application quits, or at once on "Redémarrer" or "Installer
  et redémarrer", which start it again.
- **The install.** Refused before any download when the application runs from its disk image or
  from the read-only copy macOS makes of an application opened where it was downloaded (App
  Translocation): "Pour être mis à jour, Comptoir doit être dans le dossier Applications." Then the
  archive is downloaded, its signature verified against the `pubkey` of the build, and the
  application replaced where it is; a failure says "La mise à jour n'a pas pu être installée." with
  its reason, and the details go to the standard error. Once installed, the application quits and
  a detached shell opens the same bundle once the old process is gone, so it comes back under its
  Dock tile, at the new version, on the same data.
- **High Sierra.** The updater's client trusts the roots of Mozilla's list built into the
  application (`webpki-root-certs`), not the verifier of the system, which needs macOS 10.14. A new
  root a download needs reaches the stations with the next release that updates that crate. The
  verifier stays linked, its call bound lazily; the job `build-macos` fails a bundle that would bind
  it at load, which would stop the application from starting on High Sierra.
- **Limits.** The read of the feed times out after 30 seconds, the download after 10 minutes, and
  no progress is shown while it downloads, in the background. The notes the feed carries are
  `Comptoir <version>` (`scripts/publish-update.mjs`) until a release writes them in French.
- **The human test.** A real update between two signed versions, on Apple Silicon and on the Intel
  Mac on High Sierra:
  [`tickets/18-desktop-shell-release/evidence/18.8.md`](tickets/18-desktop-shell-release/evidence/18.8.md).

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
  scripts alone, on Node 24 that installs nothing: `scripts/set-version.mjs`,
  `scripts/release-preflight.mjs`, `scripts/apple-api-key.mjs`, `scripts/sign-macos.mjs`, `scripts/minisign.mjs` and
  `scripts/publish-update.mjs`, which import Node.js built-ins only, and the shell scripts `scripts/check-release-commit.sh`, `scripts/ci-keychain.sh` and
  `scripts/attach-release.sh`.
- **The signing keys never share a runner with code from a dependency.** On a hosted runner every
  step of a job runs as the same user, and a process one step leaves behind lives until the job
  ends: it could read the other processes' environments, the files written for signing, and use an
  unlocked keychain. So the job `sign-macos` runs on a fresh runner, installs nothing and runs
  only this repository's signing scripts and the system's tools; nothing of the application it was
  handed ever runs. The updater key is held there too, by the one step that signs the update archive. Each secret's value is bound only in the steps that use it (`APPLE_SIGNING_IDENTITY` in two), the job token in
  none of its steps, and the keychain and the key files are removed in a last step that always
  runs, also after a failure or a cancellation.
- **What the build packed is what gets signed, and what was signed is what gets attached.** The
  job `sign-macos` checks that the artifact is the very file the build packed (its sha256, passed as
  a job output) before it unpacks it and before any key is on the runner; the job `attach` checks
  the signing job's sums file against the sha256 it gave, and each file against the sums, before it
  attaches them. It trusts the build itself:
  a compromised dependency could still put its own code into the application, which would then be
  signed and notarized.
  What holds: pnpm installs exactly `pnpm-lock.yaml`, each package checked against its integrity
  hash, from the registry and never from a cache another workflow wrote; cargo builds exactly
  `Cargo.lock` (`--locked`); Rust comes from the runner's `rustup` at `rust-toolchain.toml`'s
  version. What it does not cover: a package or crate whose published version is itself malicious,
  and the runner image.
- **Build provenance attestations.** The job `attach` attests the files `SHA256SUMS-macos.txt`
  lists, the DMG and, when the updates are on, the update archive and its `.sig`: a statement signed with Sigstore and kept by GitHub that this file
  (its sha256) came out of `release.yml` in this repository, at this tag and commit, in this run.
  The sums file itself is not attested: it serves to check a download with `shasum -a 256 -c`. The OIDC token that signs it is minted in
  `attach` alone, which runs no build tool and holds no signing key.
- `scripts/release-workflow.test.mjs` reads the workflow as data and holds it to these rules, each
  with a mutation of the workflow it must catch, and runs the steps' scripts against stand-ins;
  `scripts/workflows.test.mjs` holds every workflow to the pins, the checkouts, the scripts without
  expressions, the permissions and the secrets. The scripts have their own tests against stand-ins
  (`set-version.test.mjs`, `check-release-commit.test.mjs`, `release-preflight.test.mjs`,
  `ci-keychain.test.mjs`, `sign-macos.test.mjs`, `minisign.test.mjs`, `attach-release.test.mjs`,
  `publish-update.test.mjs`). All are `node --test`
  suites, run by `pnpm check:release`, part of `pnpm check`: no test reaches GitHub, a keychain or
  Apple.
- **Only a real run proves the whole chain**, first the tag of
  [`tickets/18-desktop-shell-release/evidence/18.5.md`](tickets/18-desktop-shell-release/evidence/18.5.md):
  the universal build on `macos-15` in its three steps, the merge of `comptoir-mcp` and whether
  the bundle holds it, `lipo` and `plutil` on the real bundle, `/usr/bin/tar`, the
  artifact upload and download between jobs, the environment's deployment rule, the answers of the
  GitHub API to the commit check, `gh release` on the real release, and the attestation (the OIDC
  token, Sigstore, `gh attestation verify` on a downloaded file); then the first tag with the Apple
  set, of [`tickets/18-desktop-shell-release/evidence/18.6.md`](tickets/18-desktop-shell-release/evidence/18.6.md):
  the import of the real `.p12` and `set-key-partition-list`, `codesign` with the real identity
  and the timestamp server, the notarization (the API key, Apple's answer, the stapling), `hdiutil`
  on a real runner, Gatekeeper's verdict on the real application and DMG, and the DMG opened on a
  Mac on a recent macOS and on the Intel Mac on High Sierra; then the first tag with the updater
  set, of [`tickets/18-desktop-shell-release/evidence/18.7.md`](tickets/18-desktop-shell-release/evidence/18.7.md):
  the archive made by `/usr/bin/tar` from the stapled application, signed with Bram's key and
  verified against the `pubkey` of the build, the release `update-feed` created and its `rc.json`
  readable without credentials; then a real update between two signed versions, of
  [`tickets/18-desktop-shell-release/evidence/18.8.md`](tickets/18-desktop-shell-release/evidence/18.8.md).
