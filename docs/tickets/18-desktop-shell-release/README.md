# 18 Desktop shell and release

The Tauri application on macOS around the existing React screens, the commands the interface calls with their generated types, the CI of the core and of the macOS build, the release up to a signed and notarized DMG, and the signed updates, on the model of Ranch ([`../../decisions.md`](../../decisions.md), "A desktop application"; Ranch's `docs/releasing.md`, `.github/workflows/ci.yml` and `.github/workflows/release.yml`).

Milestone: D0, desktop foundations.

## Notes

The tickets of D0 in this epic, in order: CPT-18.1 (the shell), CPT-18.2 (the name, the icon and the identifier from one place), CPT-18.3 (the commands and the generated bindings), CPT-18.4 (CI for the feature `desktop`), CPT-18.9 (no more Docker image), CPT-18.5 (the release workflow up to an unsigned build), CPT-18.6 (the signature, the notarization and the DMG), CPT-18.7 (the signed update archive and its feed), CPT-18.8 (updates inside the application). The list given when D0 was planned had five tickets. The identity of the application (CPT-18.2) is its own ticket and comes before the release, since the signing scripts, the update archive and the folder of the data are named after it. The release is three tickets, each within the size guide: the workflow and its unsigned build, then the Apple signature, then the update archive with the public key it is checked against, which must be in the configuration before an application that updates itself is built. The updater inside the application (CPT-18.8) comes after its feed. CPT-18.9 takes the Docker image of the Node server out of CI and the engineering rules out of the threat model of an exposed service. In M1, CPT-18.10 (the menu bar in French) follows CPT-21.1, whose Fichier menu it keeps. CPT-18.11 (the interface on the WebKit of High Sierra) was canceled on 2026-12-02 for epic 23, which does that work.

The macOS application is built universal (`universal-apple-darwin`), its minimum system version 10.13: the station includes Macs with Apple Silicon and an Intel Mac on macOS 10.13 High Sierra ([`../../decisions.md`](../../decisions.md), "The supported Macs", which replaced Apple Silicon only on 2026-12-02). One interface serves both, built for the WebKit of Safari 13.1 (epic 23). CI tests the feature `desktop` on Linux, as Ranch does, and only the release builds on macOS, for both architectures.

Ranch is the reference, at https://github.com/Bramvanosta/Ranch: each ticket names the files it follows. What Comptoir does not take from Ranch: the Linux bundles, the server image of Ranch server, the Homebrew tap, the deep links, the native tabs and the tray.

Two things wait for Bram, and the tickets say where:

- The name, the logo and the identifier were chosen on 2026-12-02 (`../../decisions.md`, "Name and logo"): Comptoir, the logo "Le ticket" of `mockups/brand.html`, `com.bramvanosta.comptoir`. The identifier names the folder of the data on the station: it is final from CPT-18.2.
- The repository: decided on 2026-12-03, the release runs in the new public repository https://github.com/Bramvanosta/Comptoir, started from one fresh commit; `Bram-van-Osta/Comptoir` is archived by Bram later ([`../../decisions.md`](../../decisions.md), "The public repository"). Its settings, its rulesets, its environment `release` and the secrets Bram gives it are in [`public-repository.md`](public-repository.md). The feed is reachable once the repository is public (CPT-18.7, CPT-18.8).

The human tests of this epic are Bram's: the updater key pair (CPT-18.7), the Apple certificate and key with the secrets of the release, then the first tag and the DMG installed (CPT-18.6), a real update between two signed versions (CPT-18.8), and each screen of M1 on the Intel Mac on High Sierra moved to CPT-23.18.
