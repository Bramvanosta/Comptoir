<p align="center">
  <img src=".github/assets/icon.png" alt="" width="96">
</p>

<h1 align="center">Comptoir</h1>

<p align="center">
  A management tool for a small tea room and pâtisserie, on the Mac:<br>
  recipe sheets, the full cost of each recipe and the margin on each sales channel.
</p>

<p align="center">
  <a href="#installation"><b>Download</b></a> |
  <a href="#features"><b>Features</b></a> |
  <a href="#roadmap"><b>Roadmap</b></a> |
  <a href="#development"><b>Development</b></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/macOS-10.13%2B%20universal-17181c?logo=apple&amp;logoColor=white" alt="macOS 10.13 and later, universal">
  <img src="https://img.shields.io/badge/Tauri-v2-17181c?logo=tauri&amp;logoColor=white" alt="Tauri v2">
  <img src="https://img.shields.io/badge/core-Rust-17181c?logo=rust&amp;logoColor=white" alt="Rust core">
  <img src="https://img.shields.io/badge/MCP-server%20included-17181c" alt="MCP server included">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-6b2d5c" alt="MIT license"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/screenshot-dark.png">
    <img src=".github/assets/screenshot-light.png" alt="A recipe's page in the redesign: its components, its full cost per piece broken down, and its price on each sales channel" width="900">
  </picture>
</p>

<p align="center"><sub>The redesign planned for the milestone UI, on fictional data ("Pâtisserie exemple"). The interface in French.</sub></p>

## Contents

- [Why Comptoir](#why-comptoir)
- [Installation](#installation)
- [Features](#features)
- [Roadmap](#roadmap)
- [Development](#development)
- [Tech stack](#tech-stack)
- [License](#license)

## Why Comptoir

- **The real cost of what you sell.** A recipe nests other recipes and articles bought from suppliers, at their dated prices; Comptoir gives the material cost of each per piece and per batch, then, from milestone M2, labour, energy and the share of the premises.
- **A margin per channel** (milestone M2). The same tartelette sells in the tea room, on order and at the market: each channel has its price, its VAT, its packaging and its target.
- **On the station, offline.** One Mac in the kitchen holds the data in a local SQLite database, with no account and no server. The export writes everything to one file.
- **Every change in a journal.** The Activité page shows who changed what and when, a person or the assistant.
- **An assistant, under your control.** A local MCP server gives an AI assistant the same articles and recipes; what it writes is journaled like any change.
- **From High Sierra to Apple Silicon.** One universal application, from macOS 10.13 to today's Macs.

## Installation

Download the latest build from the [Releases](../../releases/latest) page: open the `.dmg` (one signed and notarized universal application) and drag Comptoir into Applications. It checks for updates at start and installs them when you ask.

The first signed release is the milestone R1, in progress.

## Features

What the application does today (milestone M1):

- **Articles and suppliers**: what is bought, from whom, in which packaging, with dated prices and the offer retained.
- **Recipes**: components (articles or other recipes) with their quantities, steps with their times, the technical sheet to print, the material cost per piece and per batch.
- **Activité**: the journal of every change, with its author.
- **Export and import** of all the data in one file.
- **The local MCP server**: an assistant reads and writes the same through the core ([`docs/mcp-tools.md`](docs/mcp-tools.md)). Claude for Mac installs it from Réglages, Assistant, "Installer dans Claude"; Claude Code from the plugin of this repository, `/plugin install comptoir --marketplace Bramvanosta/Comptoir` ([`plugin/README.md`](plugin/README.md)).

## Roadmap

The milestones after M1, in order: R1 (the first signed release), IA1 (a recipe read from a photo of its sheet), UI (the redesign above), M2 (the full cost and the margins per channel), M3 (the supplier report and the control of the assistant), M4 (the forecast), AL (allergens and the printed dossier), IA (AI in the application), M5 (supplier invoices read from a photo or a PDF), S (synchronisation between stations) and Mobile. What each holds is in [`docs/tickets/milestones.md`](docs/tickets/milestones.md).

## Development

You need Node and pnpm at the versions of [`.node-version`](.node-version) and `packageManager`, the Rust of [`rust-toolchain.toml`](rust-toolchain.toml) ([mise](https://mise.jdx.dev) installs both from [`mise.toml`](mise.toml)), and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for macOS.

```bash
pnpm install
pnpm check
```

Run the application on a data folder of its own, loaded with the example data:

```bash
export COMPTOIR_DATA_FOLDER="$(mktemp -d)"
pnpm example-data "$COMPTOIR_DATA_FOLDER"
pnpm tauri dev
```

A development build never opens the application's own data folder. Every check, the journeys, the component tests, the desktop build and CI are described in [`docs/development.md`](docs/development.md); the vision in [`docs/vision.md`](docs/vision.md), the product in [`docs/product/`](docs/product/README.md), the way of working in [`docs/engineering.md`](docs/engineering.md) and the decisions in [`docs/decisions.md`](docs/decisions.md).

A change reaches `main` through a pull request, merged by squash once CI passes.

## Tech stack

- **Core**: Rust, SQLite with sqlx and its migrations, one crate per context (purchasing, recipes, profitability, journal).
- **Desktop**: Tauri 2, a universal macOS application.
- **Interface**: React and TypeScript built with Vite for the WebKit of Safari 13.1; it only shows what the core answers.
- **Checks**: Biome, Vitest, Playwright with axe, cargo clippy and tests, and checks of their own for the design tokens, the stylesheets, the scripts and the built bundle against the target.

## License

MIT, see [`LICENSE`](LICENSE).
