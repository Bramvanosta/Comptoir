# 22 Synchronisation

A synchronisation server set in the application, the same core in a server mode, deployed by whoever runs it; a second station shares the data, the last write wins; the server also serves a remote MCP endpoint for an assistant on the web such as ChatGPT ([`../../decisions.md`](../../decisions.md), "A desktop application", "The assistant from ChatGPT on the web").

Milestone: S, synchronisation.

## Notes

This README is the framing study of S, written on 2026-12-23. The choices it raises were asked of Bram in [`questions-for-bram.md`](questions-for-bram.md) and decided the same day, each by its recommendation ([`../../decisions.md`](../../decisions.md), "The choices of the synchronisation (S)"). Now that he has answered, his answers go to `decisions.md` with their date, the screens listed under "The screens to draw" are drawn and validated, and only then are the tickets below written in full, one file each (Q-603). Until then the tickets are titled only, at the end of this file.

The facts about ChatGPT, the MCP specification and rmcp were read on 2026-12-23 on the official pages named where they are used. They change often: each ticket that builds on one reads its page again.

## What S must deliver

From the decisions already taken, nothing more:

1. **A server mode of the core.** The same Rust core, run on a machine reachable over HTTPS, holding the data of the venue in its own SQLite. The application is distributed without running a service: the server is deployed by whoever runs it, Bram for his venue (decisions.md, "A desktop application"; options.md, "Hosting", "Processes").
2. **A second station sharing the data.** Two Macs (later a phone, milestone Mobile) work offline as today and exchange their writes through the server when they reach it. No lock: the last write wins.
3. **Authentication between a station and its server, and only there** (options.md, "Sign-in"). The station still has no account and no sign-in.
4. **A remote MCP endpoint on the server**, for an assistant that reaches only remote servers over HTTPS, ChatGPT on the web first. It serves the same tools as the local `comptoir-mcp` (CPT-10.2, CPT-10.3 and every tool added since), with its own sign-in, its actor and its security review written in this epic ("The assistant from ChatGPT on the web"). MCP elicitation was put off until this endpoint exists ("What the assistant's connector adds").
5. **The minimum of an exposed service** for the server, the only part reachable from the network: authentication, limited attempts, HTTPS, security headers, sessions that expire, the dependency audit (Q-507 as changed on 2026-12-02; engineering.md, "Proportion").
6. **Its backups**, since the server is the first deployment of Comptoir with real data (Q-510, Q-605; questions.md, "Where does the synchronisation server run").

What S does not deliver: the mobile application (milestone Mobile), accounts or roles per person (one venue, Q-103), a lock or a merge by hand of two versions of one field, a relay or a tunnel to a station (refused on 2026-12-02).

## What the core already gives

The decisions of D0 were taken so that a later synchronisation is possible. What exists in the code on `main` at 6b077718:

- **Identifiers made by the core.** Every object has a UUID v7 made by the app crate's generator (`Uuid::now_v7`), written in lower case with hyphens and checked by its shape in every table. Two stations never make the same identifier, so an object created on one is never confused with one created on another.
- **A station identifier.** The table `station` (migration 0002) holds one UUID v7 made at the first opening and kept; every entry of the journal names it. An import into an empty station adopts the file's identifier; an import onto a station with data keeps its own (CPT-21.2, CPT-21.3).
- **The change journal, append-only.** Every write of an object a person edits goes with its entries in one unit (`change_entry`, migration 0001): an entry holds its identifier (a UUID), its actor, its station, its time (RFC 3339 with nine digits, UTC, the station's clock), the kind and the identifier of the object, the action (`created`, `changed`, `deleted`), and the fields changed with their JSON values before and after. Triggers refuse an update, a deletion, an emptying and a replacement of an entry. Since CPT-16.6 each entry names its write (`write_id`) and the write an undo undoes (`undoes_write_id`), so a write is a group of entries that travels as one. The entries of another station already sit beside this station's after an import ("A station named by the day of its import", table `imported_station`).
- **The values to rebuild a row.** A creation journals every field it gives with its value, a deletion every field with its value before: the undo of a deletion writes every row back under its identifier from the journal alone, through the rules of its context (CPT-16.1, CPT-16.7, CPT-16.8, CPT-16.18). Applying the entries of another station is the mirror of that work: the values after, where the undo writes the values before.
- **The rules of each context in the core.** Names taken, places, a preferred offer, cycles of nesting, what holds an object: each refusal is a typed outcome of a use case, and an undo is refused by the same rules (`name_taken`, `place_taken`, `gone`, `changed_since`). The requests to validate are checked by running their operation in a unit that keeps nothing (`ask_request`, `whether_it_undoes`).
- **Ports and adapters.** The app crate composes the contexts; an operation is an `*_inner` function called by three shells today (the Tauri commands, the local MCP server, the journeys' shell, which already serves the commands over HTTP with axum 0.8). A server mode is a fourth shell on the same operations. `pnpm check:rust` builds the workspace without the feature `desktop`, on Linux in CI: the core already builds without Tauri and WebKit.
- **The screens read again on another writer.** The application polls `PRAGMA data_version` every second and sends `comptoir:data-changed` to its windows ("The screens follow what the assistant writes"): writes applied from the server are shown without new work in the screens.
- **The export and the import.** A whole database as one SQLite file (`VACUUM INTO`, a table `export` with its format, its version and its station), checked, then copied into the live database in one unit without stopping the MCP server; a copy of the station kept before an import replaces its data.
- **A secret in the Keychain.** The key of the AI is kept in the macOS Keychain through `security-framework` (IA1, CPT-24.1).

What the core does not give, which S has to build:

- **A total order across stations.** `recording_number` is the order of recording in one database; it is not comparable between two. The requests use it (`asked_after`, the last entry when a request was checked), and so do the cursor of a page of Activité and the netting of an undo. Entries received from another station take the next local numbers, which is the order they were recorded here, not the order they were written.
- **Time across stations.** `happened_at` is the clock of the station that wrote. Two Macs a few seconds apart order two writes wrongly; one with a wrong date orders them very wrongly.
- **Data outside the journal.** An invoice before its recording, its readings and its file (a BLOB of up to 30 MB in `invoice_file`), the readings by AI (`ai_reading`, a cost per station), the stations of `imported_station`, and the station's preferences kept outside the database (`assistant-names.json`, the appearance, the update settings). A synchronisation built on the journal does not carry them by itself.
- **Singletons per database.** One venue and one forecast per station, each made by the system at its first opening: two stations that each started alone hold two venues.
- **An authorization server.** OAuth for the connector and the account were dropped on 2026-12-02 (CPT-10.1, CPT-10.4 to CPT-10.6, CPT-17.2, CPT-17.3 canceled; their code removed with the Node server).
- **A Linux artefact.** Nothing is deployed since CPT-18.9 ("No more Docker image").

## The hard parts, their options and a recommendation

Each part gives two or three options and the one Claude recommends. The parts that are Bram's choice are numbered in [`questions-for-bram.md`](questions-for-bram.md); the others are Claude's calls Bram can reverse, written in the tickets.

### 1. What travels: the journal or the state

- **A. The writes of the journal (recommended).** A station sends its writes (the entries of one `write_id`, whole) that the server has not seen; the server applies each through the rules of the core, keeps it with a sequence number of its own, and a station asks for the writes after the last number it holds and applies them the same way. The journal is already complete, ordered within a write and append-only; the entries of other stations already live beside a station's own; the undo already rebuilds rows from entries. One log, the same on every station, also tells Activité who did what where.
- **B. The rows that changed.** Each table gains a version (a time and a station) per row or per field, and a station sends the rows changed since its last exchange; the journal travels beside them as data. Simpler to apply, but every table changes by a migration, the values exist twice, and the rules of the core are bypassed: a row arrives, not a use case's outcome.
- **C. The whole database.** The last station to send its file wins, as an import does. Simple and already built, but a station offline loses everything it wrote as soon as the other sends: not "the last write", the last file.

The first exchange (part 5) uses the export of C; every exchange after it, A.

### 2. Who orders the writes

- **A. The server, with the core's rules (recommended).** The server is the same core: it receives a write, checks it against its own state with the rules of its contexts, applies it or refuses it, and gives it the next number. Every station applies the writes in the server's order, so every station ends in the same state. A refused write is sent back to its station, which undoes it locally (`undo_write`) and says so (part 4).
- **B. Each station alone.** Stations exchange writes through the server as a mailbox and each applies them by itself. No central check, but two stations can reach two different states when a rule refuses a write on one and not on the other; nothing brings them back.

### 3. "The last write wins", at which grain and by which time

The grain (question 1):

- **A. The field (recommended).** Two stations that change two fields of one recipe both keep their change; when they change the same field, the later wins. The journal already holds one value per field, a quantity with its unit or a ratio as one value, so coupled values never split.
- **B. The object.** The later write of an object takes every field it wrote and the object as that station saw it: a change of the name on one Mac and of the yield on the other leaves only one.
- **C. The write.** The later write wins whole, even over fields it did not change: the coarsest, the most surprising.

The time that says which write is later (Claude's call):

- **A. The time of the write, bounded by the server (recommended).** The time the station's clock gave (`happened_at`), as the person lived it and as the proposals of S already draw it ("Écrit hors ligne, reçu à 11:41"); a time ahead of the server's clock at reception is brought back to it, so a Mac with a wrong date cannot win for ever; two equal times are ordered by the identifier of the write.
- **B. The order of reception at the server.** No clock involved, but a change written offline yesterday and sent today wins over one written an hour ago.
- **C. A hybrid logical clock.** Exact causality whatever the clocks, at the cost of a new column in every entry and a clock the person never sees; more than two Macs on the system time need.

### 4. What the rules refuse: conflicts that a field cannot settle

The last write wins for one value. Some writes made apart break a rule once they meet. The kinds the core knows:

- **A name taken.** Two stations create "Beurre doux" offline, or rename two articles to one name: the unique folded name refuses the second (`name_taken`).
- **A place taken.** One price per offer per day, one preferred offer per variant, a channel that sells a product once.
- **An order.** The steps of a recipe, the categories, the channels, the lists of the forecast: two moves made apart.
- **Gone.** A recipe deleted on one Mac while a component is added to it on the other; an article deleted while an offer is added.
- **A cycle.** Recipe A put into B on one Mac, B into A on the other.
- **A request decided twice.** Accepted on one Mac, refused on the other (`no_longer_waiting` holds on the server already).

What happens to the write that arrives second (question 2):

- **A. Applied when it can be made to fit, otherwise refused and said (recommended).** A name taken is applied with the name made distinct ("Beurre doux (2)", an example), and the person can merge the two articles with the merge of M3; an order takes the later move; a change of an object deleted since is dropped, the deletion winning, and the person can undo the deletion from Activité, which brings the object back; a place taken or a cycle refuses the write, which its station undoes, and Activité says what was not kept and why, in the core's words.
- **B. Every such write refused and said.** The simplest rule and the most honest, but two articles created offline on two Macs make one of them disappear from the station that made it until the person types it again.
- **C. A conflict to settle by hand.** Both versions kept and a sheet asks the person which one stays. That is a lock in disguise, which the decision of 2026-12-02 refused ("No lock for now").

### 5. The identity of a station, and the first exchange

How a station is linked (question 3):

- **A. A key made on a linked station (recommended).** The server, at its first start, prints a link key once, for the first station; a station already linked makes a key for the next one in Réglages, valid ten minutes and once, shown as text and as a QR code (the phone of Mobile scans it, as its proposal draws). The server exchanges a key for the station's own secret, which the station keeps in the Keychain and the server keeps hashed; each station is removed alone ("Retirer…").
- **B. A key made on the server.** Each new station needs a command run on the server (`comptoir-server add-station`). Fine for Bram, unusable for whoever runs the server without a shell.
- **C. A password of the server.** One password shared by every station: nothing to remove one station, and a password to keep.

The first exchange (question 4):

- **A. The first station fills the server; a station that joins takes its data (recommended, as the proposal `S-rejoindre` draws it).** An empty server receives the export of the first station, its journal included. A station that joins receives the export of the server and replaces its own data by it, as an import does today, a copy of the station kept before, after a confirmation that counts what it replaces. The venue and the forecast of the server are the ones that stay.
- **B. A merge of the two sets.** The articles, suppliers and recipes of a station that joins are added to the server's, names compared. Nothing lost, but two "Beurre doux" from two pasts, two venues and two forecasts to reconcile at once: the worst conflicts of part 4 in one go.
- **C. Only an empty station joins.** The person exports first, empties, then joins. Safe and simple, but the copy is the person's job, and data typed on the second Mac before is lost unless imported.

A station is named (Claude's call): its name is typed when it is linked, the name of the Mac given by default ("Mac de l'atelier", an example), and Activité says it in place of "Import du 20 déc." for a station the server brought. "Ce poste" stays this one.

### 6. Offline

Nothing changes for the person: every screen works offline as today. A station keeps the number of the last write of the server it holds and the last of its own the server took; what is after is waiting. It sends after each write and every few minutes, and asks the server at the same pace (Claude's call: polling at first; a stream of events can come later without changing the protocol). The foot of the sidebar says the state (synchronised, offline with what waits, server unreachable), as the proposals `S-hors-ligne` and `S-injoignable` draw it.

### 7. The undo across stations

- **A. An undo is a write like any other (recommended).** It travels with its `undoes_write_id`, and the server checks it with the rules of the undo: a later change of the same objects, from any station, refuses it (`changed_since`), which the station undoes and says. A Mac can undo a write of another Mac, since the journal holds it.
- **B. A station undoes only its own writes.** Simpler to explain, but the Activité page of one station then shows writes of the other it can read and not undo, and the assistant on the web writes on the server, so nothing could undo its writes from a Mac.

### 8. The requests to validate

A request asked by an assistant on a station, or by the assistant on the web through the server, is a write: every station sees it under "À valider", any person decides it, and the server decides it once (`no_longer_waiting`). Its check reads `asked_after`, a local `recording_number`: it becomes the identifier of the last entry, or the server's sequence number, so that a request checked on one station is checked again the same way on another (Claude's call, in the first core ticket).

### 9. What lives outside the journal

Claude's calls, Bram can reverse each:

- **An invoice before its recording** stays on the station where it was dropped; its recording travels as a write, as today. **Its file** travels beside the writes by its content (a SHA-256 the recording names), sent once, asked only when a station opens it, so a 30 MB PDF never slows the exchange of a price.
- **The readings by AI** are a cost of the key of each Mac and stay on their station.
- **The preferences of a station** (appearance, names given to assistants, updates, the server's address) stay on their station, outside the database, as "No setting is kept in the database" holds.
- **`imported_station`** stays per station.

### 10. The versions of the schema between stations

The application updates itself in the background, one Mac before the other, and the server is updated by hand (question 5):

- **A. One version of the schema for all (recommended).** Each exchange says the newest migration of each side. The server refuses the writes of a station whose schema differs from its own and says which side to update; the station keeps working offline and keeps its writes until both match. The server is updated first: its release comes with each release of the application that adds a migration, and the application says "Le serveur doit être mis à jour" when it is older.
- **B. Writes from a newer schema kept unapplied.** An older station keeps the writes it cannot read in its journal and applies them once updated. No waiting, but every migration then needs a way to read the writes of the next, which the frozen migrations do not foresee.

### 11. The example data

The example data stays one fictional set (options.md, "Example data"). S adds (Claude's call): a second station of that venue, a server in a temporary folder started by the tests, and the reference cases of part 4 written as journeys on two stations (a price changed on both Macs, an article created on both, a recipe deleted on one while changed on the other, a request decided on both). Every address of a test or a fixture is on a reserved name (`.test` or `.example`, RFC 2606); the screens may keep "sync.exemple.fr" as their marked example.

### 12. Security: transport, stations, secrets

- **Transport.** HTTPS only, TLS from rustls as the application already uses; the server refuses plain HTTP except on the loopback for the tests.
- **A station.** Its secret, 32 random bytes, sent as a bearer token; kept in the macOS Keychain on the station, as a SHA-256 hash on the server, never in a log. Each request names its station; a removed station is refused at once. The link key of part 5 is single use, ten minutes, and limited in attempts.
- **Limited attempts and headers.** A limit per address on every endpoint that takes a key or a code; the headers of an exposed service; nothing served but the protocol, the MCP endpoint and the pages of its sign-in.
- **The data on the server is in clear.** The server applies the rules of the core and serves the assistant on the web, so it reads the data: an encryption end to end would forbid both. The disk of the server and its backups are the protection (part 13).
- **Secrets of the server.** The link key printed once, the hashes of the station secrets and of the tokens of the assistant in its database, the key of the backups in its environment, never in the repository.
- **Personal data.** The server is "the first deployment with real people's data" that the open question of questions.md on erasing an entry of the journal blocks: it is asked again (question 9).

### 13. Where the server runs, who deploys it, its backups

Where (question 6):

- **A. A small VPS of Bram's, in a container, behind Caddy (recommended).** A Docker image of the server for Linux (amd64 and arm64) published on GitHub with each release, and a compose file with Caddy, which gets and renews the certificate by itself. Bram asked for "une image docker en sortie sur github" on 2026-11-30, before the desktop turn; CPT-18.9 removed that image because nothing was deployed any more, which S changes.
- **B. A platform that runs containers (Fly.io, Railway, Render).** Less to maintain, an account and a bill at a provider, a volume to keep the SQLite on.
- **C. A Mac at the venue.** Free, but not reachable from ChatGPT without a tunnel, which was refused on 2026-12-02.

Who deploys: whoever runs it; a page of the docs says how, for Bram first.

Backups (question 7):

- **A. Daily, encrypted, off the server, thirty days (recommended, Q-510 and Q-605 as decided).** A copy by `VACUUM INTO` each day, encrypted, sent to an object storage at a provider, kept thirty days; a restore command, and its trial at the acceptance of S and of each milestone after.
- **B. A copy on the server's own disk, kept thirty days.** No provider, but a lost server loses its copies; the stations still hold the whole data.
- **C. The stations alone.** Every linked station holds the whole data and its export: the server can be rebuilt from one. Nothing to build, but a station offline for a week rebuilds a server a week late.

### 14. The remote MCP endpoint and its sign-in for ChatGPT

What OpenAI's pages say, read on 2026-12-23: ChatGPT connects to remote MCP servers over SSE or streaming HTTP, with OAuth, without authentication, or both by tool ([Developer mode](https://developers.openai.com/api/docs/guides/developer-mode)); its OAuth follows the MCP specification, authorization code with PKCE `S256`, client registration by Client ID Metadata Documents preferred and dynamic registration still supported, the `resource` sent and expected as the token's audience, and no grant between machines ([Authentication](https://developers.openai.com/apps-sdk/build/auth)); write tools ask the person's confirmation unless marked `readOnlyHint`. The help page names Business and Enterprise or Edu for custom connections, with deep research limited to reading ([Connectors in ChatGPT](https://help.openai.com/en/articles/12584461)); other pages say Plus and Pro reach them in developer mode, read only. Which plan the venue uses decides whether ChatGPT can write (question 8). The MCP specification of 2025-11-25 makes authorization optional, and for a server that has it requires the metadata of a protected resource (RFC 9728), PKCE, the audience checked and no token passed through ([Authorization](https://modelcontextprotocol.io/specification/2025-11-25/basic/authorization)). rmcp, which the local server uses (3.11.0 pinned, 3.17.0 the latest on docs.rs), has a server transport over streaming HTTP behind the feature `transport-streamable-http-server`; its feature `auth` brings an OAuth client, not an authorization server.

The endpoint (Claude's calls): streaming HTTP at `/mcp` of the server, the tools of `comptoir-mcp` served by the same operations, a write of the assistant on the web journaled under the server's station with the name its client declares ("ChatGPT", an example) and Q-209 kept: deletions and bulk writes become requests every station sees under "À valider". Its tools that only read are marked `readOnlyHint`.

Its sign-in (question 8):

- **A. A small OAuth 2.1 authorization server in the Comptoir server, approved by a code from a station (recommended).** The metadata of RFC 9728 and RFC 8414, Client ID Metadata Documents and dynamic registration, authorization code with PKCE `S256`, the `iss` of RFC 9207, short access tokens and rotated refresh tokens, opaque and kept hashed, bound to `/mcp` as their audience. The page of consent, on the server in French, asks for a code made in Réglages on a linked station (six digits, ten minutes, once): no password exists anywhere, and each access granted is listed in Réglages and revoked there.
- **B. An identity provider beside the server** (Keycloak, Authelia, a hosted one). Standard and reviewed, but a second service to deploy, update and back up for one person's assistant.
- **C. No authentication, behind a secret address.** ChatGPT accepts it, but whoever reads the address reads and writes the venue's data, a token in a URL is what the specification forbids, and nothing revokes one assistant. Refused.

The proposal `S-assistant-web` draws keys to paste (`cpt_exemple_…`): ChatGPT takes no such key, so the pane lists the accesses granted by OAuth instead, and its "Créer une clé…" becomes the code of the consent.

Elicitation (question 10): whether ChatGPT supports it is not said by the pages read; the recommendation is to leave it out of S and check it when the endpoint is built.

## Risks

- **The rules of the core under writes made apart.** Every use case was written for one database where a refusal happens before the write. Applying a write after the fact needs, for each kind of the journal, a rule that fits it or refuses it whole; some thirty kinds exist today. The cost of S lies there, in the core, not in the server.
- **The local order used as a global one.** `recording_number` orders Activité, the requests and the netting of undos. Each use must be read again once entries arrive out of order; a test on two stations for each.
- **Clocks.** A Mac with a wrong date decides "the last write" unless the server bounds it (part 3).
- **The plan of ChatGPT.** If the venue's plan gives custom connectors in read only, the assistant on the web reads and does not write; the remote endpoint is worth less than planned.
- **The specifications move.** The MCP authorization changed in 2025 (dynamic registration to Client ID Metadata Documents) and OpenAI's pages disagree on the plans: each ticket reads them again.
- **An exposed service run by one person.** Updates of the image, the certificate, the disk, the backups: the docs and the restore trial are part of the deliverable, not an extra.
- **Personal data on a server.** The suppliers' names and notes reach a machine on the internet with a journal that refuses erasure (question 9).
- **The size of the epic.** Twenty tickets, the biggest after M4; the core part comes first and can be accepted before any screen.
- **Mobile.** The protocol is the one the phone will use: it lives in the core, in a crate of its own, never in the desktop shell.

## Proposed tickets

In order, titled only. Written in full once Bram has answered and the screens are validated.

1. **CPT-22.1 The example data of S.** A second station of the fictional venue, a server in a temporary folder, the reference cases of the conflicts of part 4, the reserved names of the addresses.
2. **CPT-22.2 Writes ordered across stations.** The crate `comptoir-sync` (pure): a write as it travels, the server's sequence, the time bounded at reception; `asked_after` and the cursors no longer read a local `recording_number`.
3. **CPT-22.3 A write of another station applied.** Each context applies the entries of a write through its own rules, the mirror of its undo, in one unit; the entries recorded with their station, their actor and their write; contract tests in memory and on SQLite.
4. **CPT-22.4 The last write wins, by field.** Two changes of one field ordered by their time, the earlier kept in the journal and not applied; a test on two stations for each kind.
5. **CPT-22.5 What the rules refuse.** A name made distinct, an order, a change of something deleted, a place taken, a cycle, a request decided twice: fitted or refused, said by the core.
6. **CPT-22.6 The server mode.** A binary `comptoir-server` behind a feature `server`, its SQLite, its endpoints to send and receive writes, the check of the schema on each side.
7. **CPT-22.7 A station linked and removed.** The link key printed at the first start, the key made on a linked station, the station's secret in the Keychain and hashed on the server, the removal, the limited attempts.
8. **CPT-22.8 The first exchange.** An empty server filled by a station's export, a station that joins replaced by the server's, the copy kept, the counts of the confirmation.
9. **CPT-22.9 The exchange of a station.** Sending after each write and every few minutes, asking for what is new, what waits offline, a refused write undone and kept to say.
10. **CPT-22.10 The file of an invoice across stations.** Sent once by its content, asked when it is opened.
11. **CPT-22.11 The image of the server and its deployment.** The Docker image for Linux amd64 and arm64 on GitHub with each release, the compose file with Caddy, the page of the docs that deploys it.
12. **CPT-22.12 The backups of the server.** Daily, encrypted, to object storage, thirty days, the restore command and its trial.
13. **CPT-22.13 Réglages, Synchronisation.** The station alone, linking it, linked with its stations, a key for the next station, removing a station, unlinking. Mockups `S-reglages-seul`, `S-relier`, `S-rejoindre`, `S-reglages-relie`, `S-delier` and the new ones.
14. **CPT-22.14 The state of the synchronisation.** The foot of the sidebar and its popovers: synchronised, offline with what waits, the server unreachable, a server to update. Mockups `S-hors-ligne`, `S-injoignable`.
15. **CPT-22.15 Activité across stations.** Each station by its name, a change written over, a write not kept and why, an undo of another station's write. Mockup `S-activite-ecrase` and the new ones.
16. **CPT-22.16 The remote MCP endpoint.** Streaming HTTP on the server, the tools of the local server, the actor of the assistant on the web, the requests to validate.
17. **CPT-22.17 The sign-in of the assistant on the web.** The OAuth 2.1 authorization server of the Comptoir server, its metadata, its registration, the page of consent and the code from a station, the tokens and their revocation.
18. **CPT-22.18 Réglages, Assistant on the web.** The address to give ChatGPT, the code of the consent, the accesses granted and their revocation. Mockup `S-assistant-web`, redrawn.
19. **CPT-22.19 The security review of the server.** The threat model of an exposed service written, the headers, the limits, the dependency audit of the server's image, what the logs never hold.
20. **CPT-22.20 The journeys of S.** Two stations and a server: a write that reaches the other, offline and back, a conflict of each kind, a station that joins; the human tests of the acceptance (two Macs on a real server, ChatGPT on the web reading and writing).

## The screens to draw

Ten proposals of S were drawn with the redesign on 2026-12-03, not validated: `docs/design/prune-a/build/screens-s.mjs`, page "Jalons suivants" of the Prune A canvas, milestone S. They are the starting point; once Bram has answered, they are redrawn where his answers change them and the missing ones added, then validated before the tickets are written.

Kept as drawn, unless an answer changes them:

- `S-reglages-seul`, `S-relier`: Réglages, tab Synchronisation, the station alone, then its address and its key typed.
- `S-rejoindre`: the confirmation that replaces the data of a station that joins (question 4).
- `S-reglages-relie`, `S-delier`: linked, the stations listed, unlinking.
- `S-hors-ligne`, `S-injoignable`: the foot of the sidebar opened, what waits.
- `S-activite-ecrase`: a change written over by another station, its inspector (question 1 decides whether it is by field).

To redraw:

- `S-assistant-web`, `S-assistant-web-cle`: the keys become the accesses granted by OAuth, with the code of the consent (question 8).
- The stations named by their name rather than "Autre poste 00b2" (part 5).

To draw:

- **A key for the next station**: Réglages on a linked station, the key as text and as a QR code, its ten minutes (question 3).
- **The first station fills the server**: the progress and the end of the first sending.
- **A write not kept**: its line in Activité and its inspector, in the core's words (question 2); and an article made distinct ("Beurre doux (2)") with the way to merge it.
- **The server or the application to update**: the foot of the sidebar and Réglages when the schemas differ (question 5).
- **The page of consent on the server**: a web page in French, served by the server, that asks for the code of a station (question 8).
- **Undoing a write of another station** from Activité, if its sheet says more than today's.
