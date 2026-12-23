# 22 Synchronisation

A synchronisation server set in the application, the same core in a server mode, deployed by whoever runs it; linked stations share the venue's data, the last write wins per field; the server also serves a remote MCP endpoint for an assistant on the web such as ChatGPT ([`../../decisions.md`](../../decisions.md), "A desktop application", "The assistant from ChatGPT on the web", "The choices of the synchronisation (S)").

Milestone: S, synchronisation.

## Notes

The framing study of S was written on 2026-12-23 and merged in #240; its ten questions ([`questions-for-bram.md`](questions-for-bram.md)) were answered by Bram the same day, "Oui, tes recos", each by its recommendation ([`../../decisions.md`](../../decisions.md), "The choices of the synchronisation (S)"). The study itself, with the options of each hard part, is in the history of this file at #240.

The mockups were redrawn on those answers the same day in [`../../design/prune-a/build/screens-s.mjs`](../../design/prune-a/build/screens-s.mjs), 21 screens on the canvas page "En cours" (`in-progress.mjs`), each captured with `docs/design/prune-a/build/shot.mjs` into `assets/22.N/`: the eight the study kept, the stations named by a typed name ("Mac du comptoir", "Mac de l'atelier", examples) rather than "Autre poste 00b2"; `S-assistant-web` and its code redrawn as the accesses granted by OAuth; and eleven new ones (the first sending, a key for the next station, a side to update, a write not kept, a name made distinct and its merge, the undo of another station's write, the server's page of consent). Until Bram validates them, the screen tickets (CPT-22.13 to CPT-22.15, CPT-22.18, CPT-22.22, CPT-22.23) wait; the core and the server do not.

The tickets are written in full, one file each, on 2026-12-23. Their criteria use the example data of CPT-22.1: the set's station "Mac du comptoir", a second station "Mac de l'atelier", a server on a name RFC 2606 reserves, and the six cases of the fifth part of `reference-cases.md`. Every test runs two stations and a server on the loopback, never another network; what needs a real deployment or ChatGPT is a human test of the acceptance, or a live run where a ticket says so.

The protocol lives in a crate of its own, `comptoir-sync`, pure, which the phone of milestone Mobile will speak too; the server is a binary `comptoir-server` behind a feature `server` of the app crate, a fourth shell on the same operations.

The order inside the epic:

1. The example data and the reference cases of S: [CPT-22.1](22.1-the-example-data-of-s.md).
2. The core across stations: writes ordered, [CPT-22.2](22.2-writes-ordered-across-stations.md); a write of another station applied, [CPT-22.3](22.3-a-write-of-another-station-applied.md); the last write wins by field, [CPT-22.4](22.4-the-last-write-wins-by-field.md); what the rules refuse, [CPT-22.5](22.5-what-the-rules-refuse.md). This part can be accepted before any screen.
3. The server and the stations: the server mode, [CPT-22.6](22.6-the-server-mode.md); a station linked and removed, [CPT-22.7](22.7-a-station-linked-and-removed.md); the first exchange, [CPT-22.8](22.8-the-first-exchange.md); the exchange of a station, [CPT-22.9](22.9-the-exchange-of-a-station.md); the file of an invoice, [CPT-22.10](22.10-the-file-of-an-invoice-across-stations.md); erasing a person from the journal, [CPT-22.21](22.21-erasing-a-person-from-the-journal.md).
4. The deployment: the image and its page, [CPT-22.11](22.11-the-image-of-the-server-and-its-deployment.md); the backups, [CPT-22.12](22.12-the-backups-of-the-server.md).
5. The screens: Réglages, linking, [CPT-22.13](22.13-reglages-synchronisation-linking.md); the stations, [CPT-22.22](22.22-reglages-synchronisation-the-stations.md); the state in the sidebar, [CPT-22.14](22.14-the-state-of-the-synchronisation.md); Activité across stations, [CPT-22.15](22.15-activite-across-stations.md); a write not kept and a name made distinct, [CPT-22.23](22.23-activite-a-write-not-kept-and-a-name-made-distinct.md).
6. The assistant on the web: its sign-in, [CPT-22.17](22.17-the-sign-in-of-the-assistant-on-the-web.md); the remote endpoint, [CPT-22.16](22.16-the-remote-mcp-endpoint.md); its pane of Réglages, [CPT-22.18](22.18-reglages-the-assistant-on-the-web.md).
7. The security review: [CPT-22.19](22.19-the-security-review-of-the-server.md).
8. The journeys and the acceptance: [CPT-22.20](22.20-the-journeys-of-s.md).

The cut of the study was kept, with three changes: CPT-22.13 gave the pane of a linked station to CPT-22.22 and CPT-22.15 gave a write not kept and a name made distinct to CPT-22.23, so that each screen ticket keeps two or three screens; CPT-22.21 is new, since the erasure of an entry was decided after the study (choice 9). CPT-22.17 comes before CPT-22.16: the endpoint is never served without the check of its tokens. No ticket was canceled.

The parts of the study that were Claude's calls, written in the tickets, Bram can reverse each: a write is later by the time of its station bounded by the server's clock, two equal times ordered by the identifier of the write (CPT-22.2); a station sends after each write and every five minutes and asks at the same pace (CPT-22.9); an invoice before its recording, the readings by AI, the preferences of a station and `imported_station` stay on their station, the file of a recorded invoice travelling by its content (CPT-22.10); the remote endpoint serves the tools of `comptoir-mcp`, a write of the assistant on the web journaled under the server's station with the name its client declares (CPT-22.16); five attempts per address per fifteen minutes on every key and code (CPT-22.7, CPT-22.17).

The facts about ChatGPT, the MCP specification, rmcp and Caddy were read on 2026-12-23 on the official pages each ticket names. They change often: each ticket that builds on one reads its page again. Writing through a custom connector of ChatGPT needs Business or Enterprise; reading reaches other plans. Which plan the venue uses is open in [`../../questions.md`](../../questions.md); nothing in the design depends on it, only whether the writes are tried at the acceptance.

The points the decisions and the mockups leave open are asked of Bram in the second round of [`questions-for-bram.md`](questions-for-bram.md), each with Claude's recommendation, which the tickets follow until he answers.

What S does not deliver: the mobile application (milestone Mobile), accounts or roles per person (one venue, Q-103), a lock or a choice by hand between two versions of one field, a relay or a tunnel to a station (refused on 2026-12-02), MCP elicitation (choice 10).
