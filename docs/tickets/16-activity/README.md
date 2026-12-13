# 16 Activity and control of the assistant

The Activity page gains what M1 left out: the requests of the assistant to validate on top, and the undo of a journaled write (Q-209, Q-416). Its read-only list exists since M1 (CPT-09.3). The connector gains every deletion and removal, as requests, a recipe and the prices of a supplier in one call, and reads the journal and the supplier report (Q-704).

Milestone: M3, suppliers and control of the assistant.

## Notes

The screens are mocked up on the Prune A canvas, page "Jalons suivants", milestone M3, built from [`../../design/prune-a/build/screens-m3.mjs`](../../design/prune-a/build/screens-m3.mjs); Bram validated them on 2026-12-04. The screens are those of Prune A, so the epic comes after milestone UI.

The tickets are written in full, one file each, written on 2026-12-07 for the Rust core and the Prune A mockups, each mockup a capture of the reference taken with `docs/design/prune-a/build/shot.mjs`. Their criteria use the figures of the core's example data; where a mockup draws others, the ticket says so and its evidence compares what both show.

They build on the acceptance of M2, "a deletion is written at once and undone from the journal" ([`../../decisions.md`](../../decisions.md), "A deletion written at once, undone from the journal"): the undo of a deletion, read from the journal and journaled as a restore, exists before the epic, and each ticket says what it reuses of it.

Settled by Bram on 2026-12-04: a single price change asked by the assistant is applied at once, as Q-209 says, and sits in the journal; the requests keep the deletion, the 6 prices of a supplier and the recipe written in one call (`Activite-demandes`).

The order inside the epic:

1. The journal: CPT-16.6 (each entry keeps its write and the write it undoes), CPT-16.16 (the journal read by write, one line per write), CPT-16.19 (the journal searched).
2. The undo in the core: CPT-16.1 (the rule of a later write, and Purchasing), CPT-16.7 (Recipes), CPT-16.8 (Profitability), CPT-16.18 (a write across contexts, the move of an offer and the merge of two articles after CPT-15.11), then CPT-16.9 (the operations and the commands, after CPT-15.7 and CPT-15.9). CPT-16.20 (deleting a channel or an appliance, Q-1105) follows CPT-16.8.
3. The requests in the core: CPT-16.2 (the domain and the use cases, a new crate `comptoir-requests`, after CPT-16.6), CPT-16.10 (SQLite), CPT-16.11 (the operations and the commands, after CPT-16.16, CPT-24.6 and CPT-15.11), CPT-16.17 (what a request would change, after CPT-15.7). CPT-16.2 and CPT-16.10 can run beside item 2.
4. The tools of the local MCP server: CPT-16.3 (the deletions and removals, as requests, after CPT-16.20), CPT-16.12 (a recipe and the prices of a supplier in one call), CPT-16.15 (the other operations the window has and the connector lacks), CPT-16.5 (the journal, the requests and the supplier report, after CPT-15.8 and CPT-15.9).
5. The screen: CPT-16.4 (the requests on Activité and its toolbar), CPT-16.21 (the inspector of a request), CPT-16.13 (the undo), CPT-16.22 (deleting a channel or an appliance from its menu, after CPT-16.20).
6. The journeys of the assistant, Q-503 among them: CPT-16.14.

The titled list of 2026-12-04 was split by layer, as M2 was: CPT-16.1 keeps the undo, its rule and Purchasing, and gave Recipes, Profitability, the writes across contexts and the commands to CPT-16.7, CPT-16.8, CPT-16.18 and CPT-16.9, the journal's part to CPT-16.6, CPT-16.16 and CPT-16.19; CPT-16.2 keeps the requests in the core and gave SQLite, the commands and their reads to CPT-16.10, CPT-16.11 and CPT-16.17; CPT-16.3 keeps the deletion tools and gave the bulk tools to CPT-16.12; CPT-16.4 keeps the requests on the screen and gave their inspector to CPT-16.21, the undo to CPT-16.13 and the journey of Q-503 to CPT-16.14. CPT-16.15 is new, for "Every operation", CPT-16.20 for Q-1105, and CPT-16.22 for its screens, written once Bram validated their mockups on 2026-12-07. No ticket was canceled.

Decided by Bram on 2026-12-07 ([`../../decisions.md`](../../decisions.md), "The choices of the tickets of M3"): an actor counts its writes (CPT-16.16) and the segmented control "Qui" shows no count (CPT-16.4); the request of a merge takes the inspector of the request of a deletion with the preview of the merge (CPT-16.21); a channel and an appliance are deleted from their "…" menu, as a supplier is. The last two were drawn in `screens-m3.mjs` (`Activite-demande-fusion`, `Canal-menu-supprimer`, `Canal-supprime`, `Canal-suppression-refusee`, `Appareil-menu-supprimer`) and validated by Bram on 2026-12-07 ([`../../decisions.md`](../../decisions.md), "The screens of M3 drawn for its tickets"): CPT-16.21 draws on the first, CPT-16.22 on the others, CPT-16.20 bringing the core.

Left out: deleting a category, which no screen offers and the core does only as the undo of its creation (CPT-16.7), as it removes a channel or an appliance until CPT-16.20 (CPT-16.8); the MCP prompt of a guided import ("What the assistant's connector adds"); a time after which a write no longer undoes and a time after which a request expires, neither being drawn: a write undoes until a later write changed one of its objects, and a request waits until a person decides; reopening a request whose accepted write was undone, which stays accepted.
