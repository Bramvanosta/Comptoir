# Settled choices

The state without the history, one line each. The history is in [`decisions.md`](decisions.md).

| Topic | Choice | Date |
|---|---|---|
| Method | Paddock's method, its feature workflow run by hand | 2026-11-30 |
| Name | Comptoir; bundle identifier `com.bramvanosta.comptoir` | 2026-12-02 |
| Logo | "Le ticket": a counter receipt, the total in raspberry, on the plum tile (`mockups/brand.html`, concept 4) | 2026-12-02 |
| Ticket prefix | `CPT` | 2026-11-30 |
| Autonomy | autonomous | 2026-11-30 |
| Scope | Margins first, other features later: the application is not built for margins only | 2026-11-30 |
| Language | Rust for the core, TypeScript strict for the interface | 2026-12-02 |
| Package manager | pnpm | 2026-11-30 |
| Interface library | React | 2026-11-30 |
| Unit tests | Vitest | 2026-11-30 |
| End-to-end tests | Playwright | 2026-11-30 |
| Format and lint | Biome (default of the engineering rules, lot 2 may change it) | 2026-11-30 |
| First usable version | Recipe sheets at full cost; the forecast after | 2026-11-30 |
| First forecast | Prepared outside the tool; no milestone carries a deadline | 2026-11-30 |
| Accounts | None: one venue; several stations share its data through a synchronisation server, each linked by a key made on a station already linked, the first by a command in the server's terminal | 2026-12-23 |
| Device | A macOS application, installed; a native mobile application later | 2026-12-02 |
| Supported Macs | Macs with Apple Silicon and an Intel Mac on macOS 10.13 High Sierra: one universal application, minimum macOS 10.13, one interface built for the WebKit of Safari 13.1; the assistant only where its client runs (macOS 13 or later) | 2026-12-02 |
| Labour in a recipe | Working time of the steps at the target hourly rate; the time is optional and the cost shows with or without labour | 2026-11-30 |
| Fixed charges in a recipe | Hourly cost of the workshop: fixed charges of the month over planned production hours | 2026-11-30 |
| Energy | Main appliances computed per step; the rest in the fixed charges | 2026-11-30 |
| Channels | A price and a margin per channel from the start, with the costs proper to the channel (packaging first) | 2026-11-30 |
| Invoice reading | In the milestone after the first; prices typed by hand first | 2026-11-30 |
| MCP connector | A local MCP server delivered with the application, reads and writes | 2026-12-02 |
| Out of scope | Till, accounting, ordering from the table, automatic price of made-to-order cakes, real-time stock, staff planning and payroll | 2026-11-30 |
| Hosting | The data lives on the station; the synchronisation server, optional, is deployed by whoever runs it, from a Docker image for Linux published on GitHub with each release, on a small VPS behind Caddy | 2026-12-23 |
| Processes | The Tauri application (Rust core, React interface) and its local MCP server; later the core in a server mode for the synchronisation | 2026-12-02 |
| Database | SQLite on the station | 2026-12-02 |
| Storage model | Tables plus a journal of changes | 2026-11-30 |
| Data access | sqlx, its migrations frozen once shipped | 2026-12-02 |
| Interface shape | React application built with Vite, calling the core through Tauri commands with generated types | 2026-12-02 |
| What the interface does | It shows what the core answers, computing and formatting nothing; a write sends what was typed, read by the core | 2026-12-02 |
| Interface target | The WebKit of Safari 13.1 (`safari >= 13.1` in the root `package.json`), checked mechanically | 2026-12-02 |
| Interface components | Native elements and components of `packages/ui`, the popups placed by `@floating-ui/dom` and the focus held by `focus-trap`; no Base UI | 2026-12-02 |
| Sign-in | None on the station; a station speaks to its synchronisation server with its own secret, kept in the Keychain and hashed on the server | 2026-12-23 |
| Connector sign-in | None for the local MCP server, started by the assistant's client on the station; OAuth 2.1 served by the synchronisation server for its remote endpoint, the access approved by a code of six digits made on a linked station; any assistant whose metadata document is served over HTTPS, no dynamic registration | 2026-12-23 |
| Assistant writes | Applied at once, journaled, undoable; deletions and bulk changes validated in the application | 2026-11-30 |
| Offline | Everything works offline; the technical sheet prints | 2026-12-02 |
| Repository layout | A pnpm workspace for the interface and its packages, a Cargo workspace for the core, as Ranch is laid out | 2026-12-02 |
| Styles | Plain CSS with design tokens | 2026-11-30 |
| Remote and CI | https://github.com/Bramvanosta/Comptoir, public; a change reaches `main` through a pull request merged by squash once CI passed; CI on every pull request and every push to `main`, on GitHub's hosted runners `ubuntu-24.04`, its jobs `check`, `component` and `desktop` required by the ruleset of `main`; the macOS builds and their signature on GitHub's macOS runners | 2026-12-03 |
| Licence | MIT, as Ranch | 2026-12-03 |
| Bounded contexts | Recipes, Purchasing, Profitability, plus Identity; Forecast later | 2026-11-30 |
| Preparation | A recipe like any other, sold or not, usable in another recipe | 2026-11-30 |
| Nesting | No depth limit, cycles refused | 2026-11-30 |
| Step | Text, working time, optional appliance with duration, resting time; every time optional | 2026-11-30 |
| Times of a recipe | Those of the reference batch, the one of its yield | 2026-11-30 |
| Losses | Real yield of the recipe, optional loss percentage per ingredient | 2026-11-30 |
| Purchase prices | Several offers per article, one preferred for the computation; every price dated and kept | 2026-11-30 |
| Rates | Target hourly rate and production hours per week typed for the venue, dated | 2026-11-30 |
| Channel costs | Packaging articles per recipe and channel, optional flat amount per piece on the channel | 2026-11-30 |
| VAT | Prices typed including tax, a rate per recipe and channel, margin excluding tax; a venue can be without VAT | 2026-11-30 |
| Words for the margin | "marge" in euros, "taux de marque" in percent of the price excluding tax | 2026-11-30 |
| Resold articles | In the model from the start: what is sold is a recipe or an article | 2026-11-30 |
| Units | Mass, volume, piece, with a conversion per ingredient | 2026-11-30 |
| Language of the code | English words in the code, French in the interface, both in the glossary | 2026-11-30 |
| Supplier report (M3) | Comparison of offers, evolution of prices, list per supplier | 2026-11-30 |
| Screens of the first usable version (M1 to M3) | Recipes, recipe page, articles and offers, suppliers and report, channels, venue settings (with the export and the import), Activity | 2026-12-02 |
| Navigation | Recipes, Purchasing, Profitability, Activity | 2026-11-30 |
| Home | List of recipes, what needs attention on top | 2026-11-30 |
| Recipe page | Two modes: technical sheet to read, editing with the cost beside | 2026-11-30 |
| Cost display | Always broken down, a switch for labour | 2026-11-30 |
| Channel display | Side by side on the recipe page, one at a time in lists | 2026-11-30 |
| Incomplete recipe | Cost shown, marked incomplete, with what is missing | 2026-11-30 |
| Recipe entry | A table typed at the keyboard, article search, creation on the spot | 2026-11-30 |
| Printing | Every PDF made in the core with Typst, printed on the printer chosen without the system's print sheet, or saved; a layout for paper, no costs | 2026-12-04, amended 2026-12-23 |
| Mockups | HTML in the repository, validated by Bram alone on a private page | 2026-11-30 |
| Theme | Light only | 2026-11-30 |
| Components | Our own package on accessible unstyled primitives | 2026-11-30 |
| Interface texts | French only, in a catalog of texts | 2026-11-30 |
| Assistant control | The Activity page: requests to validate, then the journal with undo | 2026-11-30 |
| Visual direction | J "Carte", plum palette: side navigation, recipe cards by category, bar with a tick at the target | 2026-11-30 |
| Proof of the computation | Readable reference cases computed by hand, plus property tests | 2026-11-30 |
| Adapter tests | Against a real SQLite, locally and in CI | 2026-12-02 |
| End-to-end journeys | Recipe and its cost, price change, assistant write and undo | 2026-12-02 |
| Screenshots | Evidence on every interface ticket; blocking comparison on components only | 2026-11-30 |
| Connector tests | A test MCP client; a real assistant at the milestone's acceptance | 2026-11-30 |
| CI gate | `pnpm check` and the journeys on every pull request and every push to `main`, required before a merge, no coverage threshold | 2026-12-03 |
| Security level | A desktop application: signed, notarized, signed updates, no port opened; the minimum of an exposed service for the synchronisation server | 2026-12-02 |
| Accessibility | Automatic check on every screen, blocking | 2026-11-30 |
| Example data | One fictional set shared by mockups, journeys and development | 2026-11-30 |
| Backups | Daily, encrypted to a public key whose private key is kept off the server, in the object storage of the VPS's provider in another region, thirty days, restore tried at every milestone; built with the synchronisation server (milestone S) | 2026-12-23 |
| Definition of done | Criteria, named tests seen failing, checks green, screenshots, glossary, docs | 2026-12-02 |
| Slices | The first usable version in three milestones, M1 to M3, each accepted by Bram, the connector growing with each. Steps and their times are typed and read from M1; labour and energy are computed from them in M2 | 2026-11-30 |
| After the first usable version | Forecast (M4), then invoice reading (M5) | 2026-11-30 |
| Mockups and tickets | The screens of a slice are mocked up and validated before its tickets are written | 2026-11-30 |
| Backup storage | Object storage at a hosting provider | 2026-11-30 |
| Default branch | `main`, created from the skeleton | 2026-11-30 |
| Account control | Change of password and removal of an assistant's access in M1 | 2026-11-30 |
| Authorisation screen | Mocked up with the screens of M1, a tenth screen | 2026-11-30 |
| Assistant in M3 | Reads the supplier report and the journal | 2026-11-30 |
| Navigation entries | An entry appears with its first screen | 2026-11-30 |
| Password recovery | By e-mail, sent through Resend | 2026-11-30 |
| Loss on an ingredient | The quantity typed goes into the recipe; the loss is added to find what is bought | 2026-11-30 |
| Reachability | The synchronisation server, over HTTPS; no tunnel or relay to a station | 2026-12-23 |
| Password rules | Twelve characters at least, not a most common password, the two entries alike; each shown under the field and green once met | 2026-11-30 |
| Journal before M3 | A read-only list of the journal from M1; undo and validations in M3 | 2026-11-30 |
| Unit that does not convert | Accepted; the cost is incomplete and names the missing conversion | 2026-11-30 |
| Creating a category | On the spot, from the choice of a recipe's category | 2026-11-30 |
| Correcting an entry | A price is corrected or removed; an offer, an article or a supplier is deleted when nothing uses it | 2026-11-30 |
| Recovery and assistants | A recovery by e-mail removes the assistants of the account; a change of password removes none | 2026-11-30 |
| After a recovery | The person is signed in directly | 2026-11-30 |
| Merging | By squash, by Claude, as soon as the checks are green | 2026-11-30 |
| Desktop framework | Tauri 2, on the model of Ranch | 2026-12-02 |
| Distribution | A DMG signed and notarized with Bram's Apple account, signed updates, a release workflow that builds without secrets and signs apart | 2026-12-02 |
| Backup | A manual export of the data, read back by an import | 2026-12-02 |
| Synchronisation | A server set in the application, the same core in a server mode, ordering the writes of the journal; the last write wins per field, a write that breaks a rule made to fit or refused and said, no lock; one version of the schema for all, a Mac's updater waiting for its server to run a release with a migration; a station that joins takes the server's data, a copy kept | 2026-12-23 |
| Identifiers | Made by the core (UUID v7), so two stations never make the same | 2026-12-02 |
