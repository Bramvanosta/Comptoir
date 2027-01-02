# Milestones

The delivery targets, their order and the list of epics. The format of a ticket is in [`README.md`](README.md). Decided in framing lots 1 and 6 on 2026-11-30 (Q-101, Q-109, Q-601, Q-602). A milestone cuts across epics; each ticket names its milestone in its front matter.

| Milestone | Name | What is usable at the end | Tickets |
|---|---|---|---|
| M0 | Foundations | The workspace, the architecture check, CI, one Node server with PostgreSQL, an empty page with a first end-to-end journey, the design tokens, and a Docker image published on GitHub. Done; since 2026-12-02 its server and its image are the TypeScript foundations the port replaces | 8, done |
| D0 | Desktop foundations | The Tauri application on macOS holding the existing screens, the Rust workspace and its dependency rules, SQLite and its migrations, the kernel ported, CI for Rust, the release workflow up to a signed and notarized DMG with signed updates. Nothing new to use, but the application installs. The example data is loaded in M1, once the contexts it fills are ported | 15, written in full |
| M1 | Recipes and material cost | On the station, without signing in: articles, suppliers, offers and dated prices, recipes that nest, with their steps and times, their technical sheet and the material cost of each, the Activity page, the export and the import of the data. The assistant reads and writes the same through the local MCP server. The contexts are ported from TypeScript to Rust, the screens kept | 72 written for the Rust core on 2026-12-02 (the port of each context, the journeys on the core, the export and the import, the local MCP server, the tickets not merged rewritten, and the 18 of epic 23, the interface on the WebKit of Safari 13.1); 33 merged for the web, the specification of the port; 8 canceled, CPT-18.11 among them |
| M2 | Full cost and margins | Labour and energy computed from the steps, the power of the appliances, fixed charges and rates, channels with their prices, VAT and packaging: the full cost broken down and the margin per channel, with the labour switch. The drinks, recipes of one cup (decided on 2026-12-04) | 43, written in full for the Rust core and Prune A on 2026-12-04 |
| M3 | Suppliers and control of the assistant | The supplier report, the Activity page with undo and the requests to validate; the assistant reads the report and the journal. The first usable version is complete | 37, written in full for the Rust core and Prune A on 2026-12-07; mockups validated by Bram on 2026-12-04, those of the move, the merge and the deletion of a channel or an appliance on 2026-12-07 |
| S | Synchronisation | A synchronisation server set in the application, the same core in a server mode, deployed by whoever runs it; a second station shares the data. The last write wins. The server also serves a remote MCP endpoint, for an assistant on the web such as ChatGPT (docs/decisions.md, "The assistant from ChatGPT on the web") | framing study written on 2026-12-23 ([`22-synchronisation/README.md`](22-synchronisation/README.md)), its ten choices decided by Bram the same day; 21 mockups validated, 31 tickets written, the fifteen questions of a second round decided the same day |
| M4 | Forecast | The forecast of a venue over three years, built on the costs of M1 to M3: each sale the way it is sold, the calendar, the charges and staff, the investments and their financing, the result, the cash plan and the financing plan, scenarios, an Excel workbook and a PDF dossier for the bank. Mockups validated by Bram on 2026-12-04 (`docs/design/prune-a/build/screens-m4.mjs`) | 30, written in full for the Rust core and Prune A on 2026-12-21; CPT-27.18 titled for IA |
| M5 | Invoice reading | Supplier invoices read from a photo or a PDF, feeding the dated prices | 17, written in full for the Rust core and Prune A on 2026-12-18; mockups validated by Bram on 2026-12-04 |
| REVIEW | What Bram finds in use | Every remark Bram makes while using the application, whatever the screen, kept together. It never closes: a new series of remarks adds its epics here, each delivered as a stack | 32, written on 2027-01-02 from the remarks CPT-48 to CPT-57 of Retouche (epics 30 to 33), mockups validated by Bram the same day |
| Mobile | Mobile application | A native mobile application, offline, with the same core and the same synchronisation | to title |
| R1 | First signed release | The end of D0: a signed and notarized DMG from the new public repository, updating itself; the checks by hand of M1 (`m1-checks-by-hand.md`) | CPT-18.5 to CPT-18.8, done |
| IA1 | A recipe from a photo | A recipe read from a photo of its sheet into a draft the person checks before it is created; the first real test by the pastry chef | 9, written in full (epic 24, CPT-24.1 to CPT-24.9) |
| UI | Redesign on Prune A | The interface redesigned on Prune A: the Mac frame, its tokens, icons and components, every screen of M1 and IA1 on them, "Aller à…", the menus, the Réglages window, updates in the background and the dark appearance | 30, written in full (epic 25, CPT-25.1 to CPT-25.30), merged on 2026-12-05 |
| AL | Allergens, nutrition values and labels | An article's allergens and values per 100 g; a recipe's drawn from its ingredients, on its technical sheet, in a tab Étiquette and on the printed sheet; printed alone as a poster, window labels (8 to an A4 sheet) and the product label with ingredients, allergens and values (21 to a sheet). Mockups validated by Bram on 2026-12-04 (`docs/design/prune-a/build/screens-al.mjs`) | 24, written in full for the Rust core and Prune A on 2026-12-23; their questions answered by Bram on 2026-12-23 |
| IA | AI in the application | The other uses of the analysis of 2026-12-03: steps from a text, steps rewritten, a recipe reviewed, the palette that reads a sentence, a recipe from a text, the panel Demander, allergens proposed, a product's label read; and the AI in the forecast (CPT-27.18 until 2026-12-23) | 30, written in full on 2026-12-23 (epic 28), its questions answered by Bram on 2026-12-23 (`28-ai-in-the-application/questions-for-bram.md`); mockups validated by Bram on 2026-12-04 |

The tickets of M0, M1, M2, M3, M4, M5, IA1 and UI are written in full, but CPT-27.18, which goes with IA; the mockups of M1 were validated by Bram on 2026-11-30, those of IA1 on 2026-12-03, the Prune A reference as the mockup of UI on 2026-12-04, those of M2 on 2026-12-01, then redrawn on Prune A, on which the tickets of M2 were rewritten on 2026-12-04; the drinks (`Boissons`, `Boisson-tasse`) were validated on 2026-12-04. Those of AL were validated on 2026-12-04, the nutrition values joining the allergens ([`../decisions.md`](../decisions.md), "A recipe's allergens and nutrition values, in milestone AL"); its tickets were written in full on 2026-12-23. Those of M4 were redrawn from a forecast made in a spreadsheet and validated on 2026-12-04 ([`../decisions.md`](../decisions.md), "The forecast, redrawn from a spreadsheet"); its tickets were written in full on 2026-12-21. Those of M3 and IA were validated on 2026-12-04; the tickets of M3 were written in full on 2026-12-07, those of IA are titled in the notes of their epic's README and written in full when the milestone approaches (Q-603).

Where earlier documents say "M1" for the first usable version, it now means M1 to M3. The application became a desktop application on 2026-12-02 ([`../decisions.md`](../decisions.md), "A desktop application"): D0 comes before the rest of M1, and the tickets of M1 and M2 written for the web are rewritten for the port before they start, their acceptance criteria kept where the behaviour is the same.

The order after M1, decided by Bram on 2026-12-03 ([`../decisions.md`](../decisions.md), "The order of the milestones after M1"): R1, IA1, UI, M2, M3, M4, AL, IA, M5, S, Mobile. Since 2026-12-18 M5 comes right after M3 ([`../decisions.md`](../decisions.md), "Invoice reading before the forecast"): R1, IA1, UI, M2, M3, M5, M4, AL, IA, S, Mobile. Since 2026-12-23 AL, IA and S are prepared together once M4 is written, their tickets in full and their mockups validated, then built in a row after M4 ([`../decisions.md`](../decisions.md), "After M4, AL, IA and S prepared first, then built in a row").

## Epics

| Epic | Title | Milestone |
|---|---|---|
| [01](01-repository-toolchain-ci/README.md) | Repository, toolchain and CI | M0 |
| [02](02-server-database-deployment/README.md) | Server, database and deployment | M0; replaced by epics 18 and 19 on 2026-12-02, the deployment by the synchronisation |
| [03](03-web-foundations/README.md) | Web foundations | M0 |
| [04](04-identity-sign-in/README.md) | Identity and sign-in | M1; dropped on 2026-12-02 (no sign-in on the station): CPT-04.5 canceled, the merged code removed with the Node server (CPT-05.9) |
| [05](05-application-shell/README.md) | Application shell and example data | M1 |
| [06](06-purchasing/README.md) | Purchasing | M1 |
| [07](07-recipes/README.md) | Recipes | M1 |
| [08](08-material-cost/README.md) | Material cost | M1 |
| [09](09-change-journal/README.md) | Change journal | M1 |
| [10](10-mcp-connector/README.md) | MCP connector | M1; its OAuth and its endpoint dropped on 2026-12-02 (CPT-10.1, CPT-10.4 to CPT-10.6 canceled), its tools CPT-10.2 and CPT-10.3 rewritten for the local MCP server (epic 20) |
| [11](11-steps-labour-energy/README.md) | Labour and energy | M2 |
| [12](12-venue-settings/README.md) | Venue settings | M2 |
| [13](13-channels-prices/README.md) | Channels and prices | M2 |
| [14](14-full-cost-margins/README.md) | Full cost and margins | M2 |
| [15](15-supplier-report/README.md) | Supplier report | M3 |
| [16](16-activity/README.md) | Activity and control of the assistant | M3 |
| [17](17-account-assistants/README.md) | Account and connected assistants | M1; dropped on 2026-12-02: CPT-17.2 and CPT-17.3 canceled, CPT-17.1 removed with the Node server |
| [18](18-desktop-shell-release/README.md) | Desktop shell and release | D0 |
| [19](19-rust-core-sqlite/README.md) | Rust core and SQLite | D0; the port of each context in M1 is written in the epic of that context (05 to 09) |
| [20](20-local-mcp-server/README.md) | Local MCP server | M1 |
| [21](21-export-and-import/README.md) | Export and import | M1 |
| [22](22-synchronisation/README.md) | Synchronisation | S |
| [23](23-interface-on-safari-13-1/README.md) | The interface on the WebKit of Safari 13.1 | M1 |
| [24](24-recipe-from-a-photo/README.md) | A recipe from a photo | IA1 |
| [25](25-interface-on-prune-a/README.md) | The interface on Prune A | UI |
| [26](26-allergens-nutrition-labels/README.md) | Allergens, nutrition values and labels | AL |
| [27](27-forecast/README.md) | Forecast | M4 |
| [28](28-ai-in-the-application/README.md) | AI in the application | IA |
| [29](29-invoice-reading/README.md) | Invoice reading | M5 |
| [30](30-the-review-of-an-invoice/README.md) | The review of an invoice | REVIEW |
| [31](31-articles-and-their-variants/README.md) | Articles and their variants | REVIEW |
| [32](32-packaging-in-a-recipe/README.md) | Packaging in a recipe | REVIEW |
| [33](33-a-recipe-sold-by-the-part/README.md) | A recipe sold by the part | REVIEW |

Epic numbers are never reused. Epic 25 is written on its own branch (UI). Invoice reading got its epic, 29, on 2026-12-04.

## Order

D0 runs first, in this order: CPT-19.1 (the Cargo workspace, its dependency rules, Rust in `pnpm check`), CPT-19.2 (ratios and amounts), CPT-19.3 (quantities and unit prices), CPT-19.4 (days, durations, names and texts), CPT-19.5 (SQLite and its migrations), CPT-18.1 (the Tauri shell, which opens the database), CPT-19.6 (the change journal and the write unit), CPT-18.2 (the name, the icon and the identifier), CPT-18.3 (the commands and their generated bindings), CPT-18.4 (CI for the feature `desktop`), CPT-18.9 (no more Docker image), CPT-18.5 (the release workflow up to an unsigned build), CPT-18.6 (the signature, the notarization and the DMG), CPT-18.7 (the signed update archive and its feed) and CPT-18.8 (updates inside the application). The kernel (CPT-19.2 to CPT-19.4) and the database (CPT-19.5) depend only on CPT-19.1, and CPT-19.6 on CPT-19.1 and CPT-19.5. The example data planned for D0 moved to M1: loading it into SQLite needs Purchasing and Recipes ported, so CPT-05.2 is rewritten for the Rust core with them. M1 follows, written on 2026-12-02. A context is ported layer by layer, the TypeScript being its specification: its domain, its use cases on in-memory adapters, its SQLite adapters with their contract suites, its operations with their Tauri commands, its screens switched to the commands, then its TypeScript removed. The order:

1. What the screens and the journeys need first: CPT-05.6 (the stage answers the commands) and CPT-05.8 (the example data in Rust). They wait for nothing of M1 and can run beside the first ports, as the checks of Safari 13.1 and French as the core writes it do (CPT-23.1 to CPT-23.3, item 8).
2. Purchasing: CPT-06.9, CPT-06.10, CPT-06.11, CPT-06.12, CPT-06.13 (which brings the port of the station's time), then the journeys' shell CPT-05.7, which gives that port its day, and CPT-05.10 (the journeys run on it); CPT-06.14 (which begins every write unit with `BEGIN IMMEDIATE`), CPT-06.15, CPT-06.16, CPT-06.17, then its screens CPT-06.18 and CPT-06.19.
3. The journal's reading, after the port of the station's time: CPT-09.4, CPT-09.5, then CPT-09.6 once the Purchasing screen writes on the station, its actors said as Bram decided on 2026-12-03 ("Ce poste", [`../decisions.md`](../decisions.md), "The actors of the Activité page").
4. Recipes and the material cost: CPT-07.14, CPT-07.15, CPT-07.16, CPT-07.17, CPT-07.18 (steps), CPT-07.28 (categories), CPT-07.29 (duplication and deletion), CPT-07.19 (recipes and components on SQLite), CPT-07.30 (nesting and expanded reads), CPT-07.31 (Recipes and Purchasing composed), CPT-07.20, CPT-07.21, CPT-07.22; CPT-08.4 (its reference cases on the example data in Rust), CPT-08.5; then CPT-07.23 (the proposals), and the screens CPT-07.24, CPT-07.25, CPT-07.26.
5. The example data loaded (CPT-05.2), the features of M1 not merged for the web, rewritten for the desktop: CPT-07.9 (the steps on the recipe page), CPT-07.7 (the technical sheet and its print), CPT-07.12 (the menu and the undo); and the journeys of the cost, CPT-08.3.
6. The local MCP server: CPT-20.1, then its tools CPT-10.2 and CPT-10.3, then CPT-20.2 (the binary in the signed application and Claude Desktop), which needs the signed release of D0.
7. The export and the import: CPT-21.1, which needs only D0 and can be taken any time, then CPT-18.10 (the menu bar in French, decided by Bram on 2026-12-02); CPT-21.2 once the SQLite adapters and the reading of the costs and of the journal are done (CPT-06.15, CPT-07.20, CPT-08.5, CPT-09.5), since its fixture of M1's data is read back through their operations; then CPT-21.3, after CPT-20.1, whose server reads the imported data without stopping.
8. The interface on the WebKit of Safari 13.1, and the interface that only shows (epic 23, decided by Bram on 2026-12-02, [`../decisions.md`](../decisions.md), "The interface on the WebKit of Safari 13.1", "The interface only shows", "What replaces Base UI"). CPT-23.1, CPT-23.2 and CPT-23.3 come first, beside item 1, since every screen switched after their checks is held by them: their allowlist of the findings of the day only shrinks. Each screen then stops computing after the ticket that switches it to the commands: CPT-23.4, CPT-23.5 and CPT-23.6 after CPT-06.19, CPT-23.7 after CPT-07.24, CPT-23.8 after CPT-07.25, CPT-23.9 after CPT-07.26, CPT-23.10 after CPT-09.6. Base UI is replaced any time after CPT-23.2 (CPT-23.11, then CPT-23.12 and CPT-23.13, then CPT-23.14); CPT-23.15 takes the kernel and the last built-ins out once the screens are done; the stylesheets follow Base UI (CPT-23.16, CPT-23.17); CPT-23.18, the bundle checked and Bram's check on the Intel Mac, comes last, before the acceptance of M1. The tickets of M1 not merged that show something (CPT-06.19, CPT-07.7, CPT-07.9, CPT-07.12, CPT-07.24 to CPT-07.26, CPT-09.6) hold these rules and say so; the tickets of M2, rewritten for the port before M2 starts, are written under them.
9. The TypeScript removed, in the order the Node server composes the contexts: CPT-08.6 (the material cost, the proposals and the example data of TypeScript), CPT-07.27 (Recipes), CPT-06.20 (Purchasing), then CPT-05.9 (after CPT-23.15; the Node server, the kernel's TypeScript, identity, e-mail, the database tool, the journal's TypeScript, PostgreSQL, the HTTP client and the sign-in), and last CPT-05.11 (the docs rewritten for the Rust core).

The dropped tickets of epics 04, 10 and 17 are marked `status: canceled`. M2 is built on the Rust core: its tickets were rewritten for the port and on the Prune A mockups on 2026-12-04 (CPT-12.5 first; CPT-14.5 and CPT-14.11 for the local MCP server; CPT-14.8 on the station, without an account).

The history of the web milestones follows.

M0 runs in this order: CPT-01.1, CPT-01.2, CPT-01.3 (whose title check every later pull request passes), CPT-02.1, CPT-02.2, CPT-03.1, CPT-03.2, CPT-02.3. Nothing in it waits for a decision.

The application is not deployed anywhere yet: the deployment and the backups are titled in the notes of epic 02 and written once Bram decides where it runs.

M1 opens with CPT-04.6, CPT-04.1, CPT-04.2 and CPT-09.1: sign-in protects every route and the journal records every write before the first of either exists. Then the foundations of the screens, CPT-06.1, CPT-05.3 and CPT-05.4, with the sign-in screen; Purchasing (epic 06) and Recipes (epic 07) with the material cost (epic 08); the connector (epic 10), whose first real trial follows CPT-10.5, and the account (epic 17).

The tickets of M1 were read by an independent agent on 2026-11-30 and rewritten on its findings and on framing lot 8.

M2 runs in this order, rewritten on 2026-12-04 for the Rust core and on the Prune A mockups (the order of each epic is in its README):

1. The venue and its settings in the core: CPT-12.5 first, the venue's time zone replacing the day at the station behind the port of the station's time; then CPT-12.1, CPT-12.2, CPT-12.3 and their storage and commands, CPT-12.7 and CPT-12.8.
2. The appliances and the times: CPT-11.2, CPT-11.8, CPT-11.5, CPT-11.9, CPT-11.3, CPT-11.4.
3. The channels: CPT-13.1 to CPT-13.4, CPT-13.7, CPT-13.8, CPT-13.9, then CPT-13.6 (Q-1107).
4. The example data and the computation: CPT-14.9, then CPT-14.1, CPT-14.6, CPT-14.2 in `comptoir-profitability`, and CPT-14.12, which serves them by commands.
5. The screens, on Prune A: CPT-14.8 (the preferences of the station and the button "Main d'oeuvre", moved to Réglages in the acceptance of M2), CPT-12.6 (Rentabilité in the sidebar), CPT-12.4 and CPT-12.9 (Établissement), CPT-11.10 then CPT-11.6 (Appareils) then CPT-11.11 (the appliances in the reading of a photo), CPT-14.3 (the cost in the inspector), CPT-11.7 (the costs of the steps), CPT-13.11, CPT-13.5 and CPT-13.10 (Canaux), CPT-14.7 (the channel cards), CPT-14.4 (the list of recipes).
6. The drinks (decided on 2026-12-04): CPT-14.13 (a component on demand, out of the cost), CPT-14.14 (the drinks and the table of a category of cups).
7. The tools of the local MCP server, CPT-14.5 and CPT-14.11, and the journeys, CPT-14.10.
8. The guide of the connector (decided on 2026-12-07): CPT-14.15.

M3 runs in this order, written on 2026-12-07 for the Rust core and on the Prune A mockups (the order of each epic is in its README). It starts once the acceptance of M2 is merged, whose deletion written at once and undone from the journal epic 16 builds on:

1. The example data and the core of the supplier report: CPT-15.5, CPT-15.6, CPT-15.7, then the move of an offer and the merge of two articles, CPT-15.4 and CPT-15.16.
2. The journal by write and the undo in the core: CPT-16.6, CPT-16.16, CPT-16.19, then CPT-16.1, CPT-16.7, CPT-16.8, CPT-16.20; the requests in the core beside them, CPT-16.2 and CPT-16.10.
3. The reads and the writes on SQLite served by commands: CPT-15.8, CPT-15.9, CPT-15.10, CPT-15.11, then CPT-16.18, CPT-16.9, CPT-16.11 and CPT-16.17.
4. The tools of the local MCP server: CPT-16.3, CPT-16.12, CPT-16.15, CPT-15.14, CPT-16.5.
5. The screens: CPT-15.3, CPT-15.12, CPT-15.1, CPT-15.2, CPT-15.13, then CPT-16.4, CPT-16.21, CPT-16.13, CPT-16.22.
6. The journeys: CPT-15.15, CPT-16.14.
7. Added on 2026-12-18, from Bram's answer to the question of CPT-15.16: CPT-15.17, a merge refused when a quantity would not convert.

The tickets of M3 were read by an independent agent on 2026-12-07 and rewritten on its findings; the points that were a choice were decided by Bram the same day ([`../decisions.md`](../decisions.md), "The choices of the tickets of M3").

M5 runs in this order, written on 2026-12-18 for the Rust core and on the Prune A mockups of M5 (`docs/design/prune-a/build/screens-m5.mjs`), right after M3 ([`../decisions.md`](../decisions.md), "Invoice reading before the forecast"; the order inside the epic is in its README):

1. The example data and the reference cases of M5: CPT-29.11.
2. The core on in-memory adapters: CPT-29.1, CPT-29.2, CPT-29.3, CPT-29.4, CPT-29.5.
3. SQLite: CPT-29.12.
4. The operations and the commands: CPT-29.13, CPT-29.14, CPT-29.17, CPT-29.15.
5. The screens: CPT-29.6, CPT-29.7, CPT-29.8, CPT-29.9.
6. The tools of the local MCP server and the export of the data: CPT-29.10.
7. The journey: CPT-29.16.

The tickets of M5 were read by an independent agent on 2026-12-18 and rewritten on its findings; the points that were a choice were decided by Bram the same day ([`../decisions.md`](../decisions.md), "The choices of the tickets of M5").

REVIEW runs epic by epic, each one a stack merged together ([`../decisions.md`](../decisions.md), "The tickets of a review, in one milestone"): 30, then 31, then 32 and 33 in either order or side by side. Its place beside the other milestones is Bram's, series by series.

M4 runs in this order, written on 2026-12-21 for the Rust core and on the Prune A mockups of M4 (`docs/design/prune-a/build/screens-m4.mjs`), after M5 (the order inside the epic is in its README):

1. The example data and the reference cases of M4: CPT-27.19.
2. The core on in-memory adapters: CPT-27.1, CPT-27.2, CPT-27.3, CPT-27.4, CPT-27.5, CPT-27.6, CPT-27.7, CPT-27.8, CPT-27.9.
3. SQLite: CPT-27.20.
4. The operations and the commands: CPT-27.21, CPT-27.22, CPT-27.32, CPT-27.23, CPT-27.24.
5. Beside them, at any time: CPT-27.25 (the logo and the colour of the venue, once its row on Établissement is drawn and validated) and CPT-27.26 (the PDF engine).
6. The screens: CPT-27.10, CPT-27.11, CPT-27.27, CPT-27.12, CPT-27.28, CPT-27.13, CPT-27.29, CPT-27.14.
7. The exports: CPT-27.15, CPT-27.16, CPT-27.33, CPT-27.30.
8. The tools of the local MCP server and the export of the data: CPT-27.17, CPT-27.34, CPT-27.35.
9. The journeys: CPT-27.31.

Every criterion that reads the forecast's figures first makes the set's venue not subject to VAT. CPT-27.18, the AI in the forecast, goes with IA. The tickets of M4 were read by an independent agent on 2026-12-21 and rewritten on its findings; the points that were a choice were decided by Bram the same day ([`../decisions.md`](../decisions.md), "The choices of the tickets of M4").

AL runs in this order, written on 2026-12-23 for the Rust core and on the Prune A mockups of AL (`docs/design/prune-a/build/screens-al.mjs`) and the page "Impression" (`docs/design/prune-a/build/print.mjs`), after M4 (the order inside the epic is in its README):

1. The example data and the reference cases of AL: CPT-26.15.
2. The article in the core on in-memory adapters: CPT-26.1, CPT-26.2.
3. SQLite and the commands of the article: CPT-26.16, CPT-26.17.
4. The screens of the article: CPT-26.3, CPT-26.4.
5. The weight of a piece after baking: CPT-26.18, CPT-26.23.
6. The recipe in the core: CPT-26.5, CPT-26.6, CPT-26.8.
7. The recipe on the commands: CPT-26.19.
8. The screens of the recipe: CPT-26.7, CPT-26.9.
9. Printing: CPT-26.20, CPT-26.10, CPT-26.11, CPT-26.12, CPT-26.13, CPT-26.24, CPT-26.21.
10. The tools of the local MCP server and the export of the data: CPT-26.14.
11. The journeys: CPT-26.22.

The tickets are written on Bram's choices of 2026-12-23 (`decisions.md`, "The choices of the tickets of AL"); `26-allergens-nutrition-labels/questions-for-bram.md` lists the screens no mockup draws. Regulation (EU) 1169/2011 was read on 2026-12-23 and the tickets cite it; the Code de la consommation, R412-11 to R412-14, is read before CPT-26.10 to CPT-26.12 start (`questions.md`).

IA runs in this order, written on 2026-12-23 on the mockups of IA (`AI_SCREENS` of `docs/design/prune-a/build/screens.mjs`) and the AI screens of M4, after AL, whose allergens and values CPT-28.8 and CPT-28.9 fill (the order inside the epic is in its README). Its questions (`28-ai-in-the-application/questions-for-bram.md`) were answered by Bram on 2026-12-23, each on its recommendation.

1. The fixtures: CPT-28.11.
2. The foundations: CPT-28.12, CPT-28.10, CPT-28.13.
3. The uses on a recipe: CPT-28.1, CPT-28.2, CPT-28.3, CPT-28.4, then their screens, CPT-28.14, CPT-28.15, CPT-28.16.
4. The palette: CPT-28.5, CPT-28.6, CPT-28.17.
5. "Demander": CPT-28.7, CPT-28.18.
6. The articles, once CPT-26.1, CPT-26.2, CPT-26.16, CPT-26.17, CPT-26.3 and CPT-26.4 are merged: CPT-28.8, CPT-28.19, CPT-28.9, CPT-28.20.
7. The forecast: CPT-28.22, CPT-28.23, CPT-28.24, CPT-28.25, CPT-28.26, CPT-28.29, CPT-28.30, CPT-28.27, CPT-28.28.
8. The journeys: CPT-28.21.

The tickets of M2 were first written for the web on 2026-12-01, read by an independent agent and rewritten on its findings; the points that are a choice were framing lot 11, decided on 2026-12-01.

IA1 runs in this order, each ticket a branch stacked on the one before it, merged together on 2026-12-04 at Bram's word: CPT-24.1, CPT-24.2, CPT-24.3, CPT-24.4, CPT-24.5, CPT-24.6, CPT-24.7, CPT-24.8, CPT-24.9.

UI runs in this order, each ticket a branch stacked on the one before it, the first on `cpt-24.9`, then on `main` once IA1 was merged on 2026-12-04, merged when Bram says ([`../decisions.md`](../decisions.md), "IA1 merged"), which he did on 2026-12-05 ("The redesign merged, and its pre-release"): the foundations, CPT-25.1 (tokens, type and fonts), CPT-25.2 (the icon package), CPT-25.3 to CPT-25.5 (the components), CPT-25.6 (the frame and the Mac window); the core, CPT-25.7 to CPT-25.15 (icons, categories, counts, the typed day, the article with its offer, the export and the import from a page, the search); the screens, CPT-25.16 to CPT-25.23 (recipes, the recipe page, its adder, its sheet, articles, suppliers and Activité, the recipe from a photo); then CPT-25.24 (the icon chosen by hand), CPT-25.25 ("Aller à…"), CPT-25.26 (the dark appearance), CPT-25.27 (the menus), CPT-25.28 (Réglages), CPT-25.29 (updates in the background) and CPT-25.30 (the end).

## Human tests collected for the acceptance of a milestone

Autonomy is `autonomous`: Claude pushes a ticket to `main` once every local check passes, and the tests only a person can run are collected here, per milestone, for Bram to run at its acceptance.

D0:

- CPT-18.7: make the updater key pair, keep the private key, and put the public key in `tauri.conf.json` by a pull request merged to `main`.
- CPT-18.6: create the Apple certificate and API key and the secrets of the release; settle the identifier of the application; push the first tag, install the DMG and open it without a warning from Gatekeeper.
- CPT-18.8: once the update feed is reachable, push a second tag and install the update from the dialog of the application, its data intact.

M0:

- CPT-02.3: pull the published image, start it with the compose file on a machine of his own, and open the page.

M1 (those of CPT-04.4 and of epic 10 were dropped with the sign-in and the OAuth on 2026-12-02; the local MCP server has its own):

- CPT-08.1, then CPT-08.4 on the Rust core: read the file of reference cases of the material cost and redo one of them with a calculator.
- CPT-20.2: add Comptoir to Claude Desktop, ask the assistant for the cost of a recipe and what is missing, have it create a recipe and change a price, then find them in the application and on the Activité page under the assistant's name.
- CPT-21.2: export the station's data, import it into an empty station, and find everything as it was.
- CPT-23.18 (CPT-18.11 until it was canceled): on the Intel Mac on High Sierra with Safari 13.1.2, install the application, read the version of WebKit its webview reports, go through each screen of M1 and the export, and take the screenshots; again at each release that changes the interface.

M2:

- CPT-14.1: read the reference case of the tart and redo its full cost and its margin on one channel with a calculator.
- CPT-14.11: with Claude Desktop configured as CPT-20.2 says, ask the assistant for the margins of a recipe on every channel, have it change one selling price, then find the new margin on the recipe page and the entry on the Activité page, the assistant named as its actor.

IA1:

- CPT-24.1: paste his own key in the Réglages, see it accepted by its last four characters, and find it in Keychain Access.
- CPT-24.3: the live run of the reading on the fictional sheet of the repository, with his key.
- CPT-24.9: the pastry chef photographs a sheet of her own, sends it by AirDrop, drops it on "Nouvelle recette depuis une photo", corrects the draft and creates the recipe; then the recipe page and the Activité page.

UI:

- CPT-25.30: on the Intel Mac on High Sierra and on a recent Mac, the release candidate of UI on a temporary data folder: every screen of M1 and IA1, the menus, the right click, Réglages, and both appearances on the recent Mac, with their screenshots.
  What each ticket of epic 25 left to a person, in that order, on each Mac unless one is named (the evidence of each ticket says what its tests already hold):
  - CPT-23.18 again, for the redesign: on the Intel Mac on High Sierra with Safari 13.1.2, read the version of WebKit the webview reports, go through every screen of M1 and IA1 (Recettes and its categories, a recipe in editing and its technical sheet, Articles and an article's prices, Fournisseurs, Activité, a recipe from a photo, Réglages, the window of the notes of an update), and take their screenshots.
  - CPT-25.6: press on an empty part of the toolbar or on the top of the sidebar and drag, and the window follows; a press on a button or a field of the toolbar acts on it and does not move the window. Shrink the window to its least, 1180 by 720.
  - CPT-25.26: on High Sierra the window opens light and the pane Général of Réglages offers no Apparence; on the recent Mac, with Automatique the window follows the system as it switches, Clair and Sombre hold it whatever the system and are read back at the next start; every screen and Réglages seen in both appearances, with their screenshots.
  - CPT-25.27: the menus Comptoir, Fichier, Recette, Article, Édition, Présentation and Fenêtre beside `25-interface-on-prune-a/assets/25.27/mockup-menus-file-light-1280.png` and `mockup-menus-edit-light-1280.png`, each item greyed where its screen does not apply, each shortcut doing what its item does; the right click on a recipe card beside `mockup-recipes-list-right-click-light-1280.png`, each of its items run, and Couper, Copier, Coller in a field; About beside `mockup-about-light-1280.png`, with the version, the build and "© 2026 Bram van Osta".
  - CPT-25.19 and CPT-25.27: on the recent Mac, "Imprimer" in the toolbar of the technical sheet and Imprimer la fiche technique… ⌘P print the sheet once; on High Sierra, where the system does not print, neither shows.
  - CPT-25.28: ⌘, pressed twice opens one window Réglages and brings it to the front; "Réglages…" of "Aller à…" does the same. In Données, "Afficher dans le Finder" shows the folder of the data, "Exporter…" and "Importer…" open the panels and the confirmation the menu opens (CPT-25.14), over Réglages; in Assistant, "Copier" puts the entry of the local MCP server on the pasteboard, which pastes as JSON.
  - CPT-25.29: a real update between two signed versions, from the feed, as CPT-18.8: the download at start without a dialog and the card at the foot of the sidebar; "Nouveautés" opening one window of the notes, its close alone lit; the install when Comptoir quits, then Comptoir at its new version at the next start, no feed read again that day; "Redémarrer" installing and starting Comptoir again under its Dock tile; "Rechercher les mises à jour…" opening the window on the check; a failure said in the dialog of CPT-18.8; "Rechercher automatiquement" off, no check at the next start.
  - The gaps: every gap of `25-interface-on-prune-a/gaps.md` (G-25.19-1 to G-25.29-8) read on its page "Écarts de la refonte", the mockup beside what was built, each kept or reversed; a gap reversed goes into decisions.md with its date and becomes the work of a ticket.

M5:

- CPT-29.2: the live run of the reading on the PDF of EX-2041 of the example data, with his key.
- CPT-29.6: a photo of a paper invoice of his own sent by AirDrop and dropped on Factures with a PDF, both read; "Lire une facture…" opening the panel of the system at once.
- CPT-29.10: with Claude Desktop configured as CPT-20.2 says, the assistant asked what was spent at each supplier in the last month with invoices and what a recorded invoice held, the same figures found on Fournisseurs and on the invoice; the data exported, imported into an empty station, and an invoice and its file opened there.

M4:

- CPT-27.19: read the fourth part of the file of reference cases and redo with a calculator the turnover of the salon in the year, the first payment of the bank loan, and the cash at the end of March.
- CPT-27.15: export the workbook of the example data, its venue made not subject to VAT, open it in Excel and in Numbers, find each sheet readable as it opens and each total the same in both and on the screens, and change an input to see a total recalculated.
- CPT-27.33: export the dossier of the example data, open it in Aperçu, print it in black and white, find every page legible (a figure of trouble by its minus sign, the scenarios apart by their dashes, nothing cut or running past a page), and check one figure of the income statement with a calculator.
- CPT-27.17: with Claude Desktop configured as CPT-20.2 says, ask the assistant what is left each month in the base and in "Prudent", and find the same figures on Synthèse and Scénarios.
- CPT-27.34: have the assistant add a sale and undo it from Activité, ask it to delete a scenario and refuse the request, then have it write the dossier and open it from Téléchargements.
- CPT-27.35: export the data of a station with the forecast, import it into an empty station and find the forecast there, Synthèse giving the same figures.

AL:

- CPT-26.15: read the fifth part of the file of reference cases and redo with a calculator the energy of a tartelette and the order of its list of ingredients.
- CPT-26.20: on the Intel Mac on High Sierra and on a recent Mac, print the poster of the tartelette on his printer from the sheet "Imprimer", 2 copies, find that no system print sheet opens, and save it as a PDF.
- CPT-26.11: print a sheet of window labels on a sheet of 8 labels of 105 × 74 mm and find each label inside its cut.
- CPT-26.12: print a sheet of product labels on a sheet of 21 labels of 70 × 42,3 mm, find each inside its cut, and read the smallest text without a glass.
- CPT-26.13: on the Intel Mac on High Sierra, print the technical sheet of the tartelette and find its allergens in the narrow column.
- CPT-26.14: with Claude Desktop configured as CPT-20.2 says, ask the assistant which allergens the tartelette contains and what it misses, have it type the citron vert, and find the same on the tab Étiquette; export the data, import it into an empty station and find the label the same.

IA (each live run with his key, on the fixtures of the repository, never in CI):

- CPT-28.12, CPT-28.1 to CPT-28.9, CPT-28.22, CPT-28.23, CPT-28.25 and CPT-28.30: the live run of each use with his key, its answer and its cost noted in the ticket's evidence.
- CPT-28.21: every use of IA once on a copy of the example data, each proposal read before it is kept, what he would not keep and the spending of the month after the run noted in the evidence.
