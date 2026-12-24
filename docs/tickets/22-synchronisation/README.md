# 22 Synchronisation

A synchronisation server set in the application, the same core in a server mode, deployed by whoever runs it; linked stations share the venue's data, the last write wins per field; the server also serves a remote MCP endpoint for an assistant on the web such as ChatGPT ([`../../decisions.md`](../../decisions.md), "A desktop application", "The assistant from ChatGPT on the web", "The choices of the synchronisation (S)").

Milestone: S, synchronisation.

## Notes

The framing study of S was written on 2026-12-23 and merged in #240; its ten questions ([`questions-for-bram.md`](questions-for-bram.md)) were answered by Bram the same day, "Oui, tes recos", each by its recommendation ([`../../decisions.md`](../../decisions.md), "The choices of the synchronisation (S)"). The study itself, with the options of each hard part, is in the history of this file at #240.

The mockups were redrawn on those answers the same day in [`../../design/prune-a/build/screens-s.mjs`](../../design/prune-a/build/screens-s.mjs), 21 screens, first on the canvas page "En cours" and in the reference of milestone S since Bram validated them, each captured with `docs/design/prune-a/build/shot.mjs` into `assets/22.N/`: the eight the study kept, the stations named by a typed name ("Mac du comptoir", "Mac de l'atelier", examples) rather than "Autre poste 00b2"; `S-assistant-web` and its code redrawn as the accesses granted by OAuth; and eleven new ones (the first sending, a key for the next station, a side to update, a write not kept, a name made distinct and its merge, the undo of another station's write, the server's page of consent). Bram validated them on 2026-12-23; they moved from "En cours" to the reference of milestone S (`SCREENS_S`). The page of consent shows, since the review, the host the browser goes back to; `S-reglages-relie` has no switch "Synchroniser automatiquement" and `S-assistant-web` a line of text instead of the switch "Écritures à valider", on his answers to questions 13 and 7.

The tickets are written in full, one file each, on 2026-12-23, then rewritten the same day on the findings of an independent review. Their criteria use the example data of CPT-22.1: the set's station "Mac du comptoir", a second station "Mac de l'atelier", a server on a name RFC 2606 reserves, and the ten cases of the fifth part of `reference-cases.md`. Every test runs two stations and a server on the loopback, never another network; what needs a real deployment or ChatGPT is a human test of the acceptance, or a live run where a ticket says so.

The protocol lives in a crate of its own, `comptoir-sync`, pure, which the phone of milestone Mobile will speak too; the server is a binary `comptoir-server` behind a feature `server` of the app crate, a fourth shell on the same operations.

What the review changed in the design, written into the tickets:

- **The writes a station holds unsent** are a queue: to apply the server's writes, a station sets them aside without journaling it, applies the server's in their sequence, then plays its own again; a write the server did not keep is dropped with those that depend on it, never undone by a journaled write that would travel (CPT-22.28). A decision on a request is final once the server takes it (question 11).
- **The journal's triggers stay**: the server's sequence, the corrected time and the outcome of each write live in two tables beside it, `write_sequence` and `write_outcome`, and an entry older than CPT-16.6 takes its write's identifier from its first entry (CPT-22.24).
- **The undo and the check of a request read what was written over**, and an undo or an acceptance that a later change makes stale is not kept (CPT-22.4, CPT-22.29).
- **A station that joins keeps or makes its own identifier**, never the file's, and the server makes its own for the writes of the assistant on the web; the first filling is filtered, atomic, and refuses a second station meanwhile (CPT-22.8).
- **Behind Caddy** the server listens in plain HTTP to the proxy's network only (`--behind-proxy`), reads the client's address from the proxy alone, and the limits count an IPv6 address by its /64 (CPT-22.6, CPT-22.7).
- **Sending is idempotent**, and a server restored from a backup takes a new epoch, so the stations send again what the copy lacks (CPT-22.2, CPT-22.9, CPT-22.12).
- **The clock of a station is measured and corrected** at each exchange, ahead or behind (question 10, CPT-22.2).
- **The OAuth server** fetches a client's metadata document with the protections the MCP specification asks (HTTPS, no private address, no redirect, limits), matches redirect URIs exactly, binds its codes and tokens to their client, and its page of consent shows the host it sends back to (CPT-22.17, CPT-22.30).

The order inside the epic:

1. The example data and the reference cases of S: [CPT-22.1](22.1-the-example-data-of-s.md).
2. The protocol and the journal's order: [CPT-22.2](22.2-the-protocol-of-the-synchronisation.md); [CPT-22.24](22.24-the-journal-ordered-across-stations.md).
3. Each context applies a write of another station: Purchasing, [CPT-22.3](22.3-purchasing-applies-a-write-of-another-station.md); Recipes, [CPT-22.25](22.25-recipes-applies-a-write-of-another-station.md); Profitability, [CPT-22.26](22.26-profitability-applies-a-write-of-another-station.md); the forecast and the requests, [CPT-22.27](22.27-the-forecast-and-the-requests-apply-a-write-of-another-station.md).
4. The writes a station holds unsent: [CPT-22.28](22.28-the-writes-a-station-holds-unsent.md).
5. What the server decides: the last write wins by field, [CPT-22.4](22.4-the-last-write-wins-by-field.md); a name made distinct and an order, [CPT-22.5](22.5-a-name-made-distinct-and-an-order.md); writes not kept, [CPT-22.29](22.29-writes-not-kept.md). Parts 1 to 5 can be accepted before any screen.
6. The server and the stations: the server mode, [CPT-22.6](22.6-the-server-mode.md); a station linked and removed, [CPT-22.7](22.7-a-station-linked-and-removed.md); the first exchange, [CPT-22.8](22.8-the-first-exchange.md); the exchange of a station, [CPT-22.9](22.9-the-exchange-of-a-station.md); the file of an invoice, [CPT-22.10](22.10-the-file-of-an-invoice-across-stations.md); erasing a person from the journal, [CPT-22.21](22.21-erasing-a-person-from-the-journal.md).
7. The deployment: the image and its page, [CPT-22.11](22.11-the-image-of-the-server-and-its-deployment.md); the backups, [CPT-22.12](22.12-the-backups-of-the-server.md).
8. The screens: Réglages, linking, with the fixture of two stations and a server, [CPT-22.13](22.13-reglages-synchronisation-linking.md); the stations, [CPT-22.22](22.22-reglages-synchronisation-the-stations.md); the state in the sidebar, [CPT-22.14](22.14-the-state-of-the-synchronisation.md); Activité across stations, [CPT-22.15](22.15-activite-across-stations.md); a write not kept and a name made distinct, [CPT-22.23](22.23-activite-a-write-not-kept-and-a-name-made-distinct.md).
9. The assistant on the web: its authorization server, [CPT-22.17](22.17-the-authorization-server-of-the-assistant-on-the-web.md); the page of consent, [CPT-22.30](22.30-the-page-of-consent-and-the-code-of-a-station.md); the accesses, [CPT-22.31](22.31-the-accesses-of-the-assistant-on-the-web.md); the remote endpoint, [CPT-22.16](22.16-the-remote-mcp-endpoint.md); its pane of Réglages, [CPT-22.18](22.18-reglages-the-assistant-on-the-web.md).
10. The security review: [CPT-22.19](22.19-the-security-review-of-the-server.md).
11. The journeys and the acceptance: [CPT-22.20](22.20-the-journeys-of-s.md).

The cut of the study changed so that each ticket keeps one context or two or three screens: CPT-22.2 kept the protocol and gave the journal's order to CPT-22.24; CPT-22.3 kept Purchasing and gave Recipes, Profitability, the forecast with the requests, and the root with the unsent writes to CPT-22.25 to CPT-22.28; CPT-22.5 kept the names and the orders and gave the writes not kept to CPT-22.29; CPT-22.13 gave the pane of a linked station to CPT-22.22 and CPT-22.15 a write not kept and a name made distinct to CPT-22.23; CPT-22.17 kept the authorization server and gave the page of consent to CPT-22.30 and the accesses to CPT-22.31; CPT-22.21 is new, since the erasure was decided after the study (choice 9). The fixture of two stations and a server is built by CPT-22.13, the first ticket of a screen, and CPT-22.20 keeps the journeys. CPT-22.17 comes before CPT-22.16: the endpoint is never served without the check of its tokens. No ticket was canceled.

Two screens are not drawn yet, so their tickets stay titled until they are drawn and validated (Q-603):

- **The entry that erases a supplier.** "Effacer à sa demande" in the menu of a supplier on Fournisseurs, with an alert of the form of a deletion, on CPT-22.21.
- **The preview of an invoice whose file is on its way.** The sentence of the preview while a station fetches the file of a recorded invoice, on CPT-22.10.

The parts of the study that were Claude's calls, written in the tickets, Bram can reverse each: a station sends after each write and every five minutes and asks at the same pace (CPT-22.9); an invoice before its recording, the readings by AI, the preferences of a station and `imported_station` stay on their station, the file of a recorded invoice travelling by its content (CPT-22.8, CPT-22.10); the remote endpoint serves the tools of `comptoir-mcp`, a write of the assistant on the web journaled under the server's station with the name its access registered (CPT-22.16); five attempts per address per fifteen minutes on every key and code, a key or code voided after ten (CPT-22.7, CPT-22.30).

The facts about ChatGPT, the MCP specification, rmcp, Caddy and GitHub were read on 2026-12-23 on the official pages each ticket names. They change often: each ticket that builds on one reads its page again. OpenAI's help names Business and Enterprise/Edu for custom connectors on the web, writes included; the venue has no plan of ChatGPT, so the assistant on the web is tried at the acceptance with Claude on the web, whose custom connectors are on every plan ([`../../decisions.md`](../../decisions.md), "The plan of ChatGPT").

The points the decisions and the mockups leave open were asked of Bram in the second round of [`questions-for-bram.md`](questions-for-bram.md), fifteen questions; he took every recommendation on 2026-12-23 ([`../../decisions.md`](../../decisions.md), "The second round of the synchronisation (S)"), three of them amending choices 3, 5 and 8.

What S does not deliver: the mobile application (milestone Mobile), accounts or roles per person (one venue, Q-103), a lock or a choice by hand between two versions of one field, a relay or a tunnel to a station (refused on 2026-12-02), MCP elicitation (choice 10).
