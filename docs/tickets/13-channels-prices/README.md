# 13 Channels and prices

Channels with their selling prices, their VAT rates, their packaging and their flat amount per piece; what is sold is a recipe or an article (Q-108, Q-310, Q-311, Q-313, Q-1004, Q-1005).

Milestone: M2, full cost and margins.

## Notes

The tickets are written in full, one file each. They were rewritten on 2026-12-04 for the Rust core and on the Prune A mockups ([`../../design/prune-a/build/screens-m2.mjs`](../../design/prune-a/build/screens-m2.mjs), and the screen `Canaux` of [`../../design/prune-a/build/screens.mjs`](../../design/prune-a/build/screens.mjs)), replacing those written on 2026-12-01 for the web against `mockups/m2.html`.

The order inside the epic: the domain and the use cases on in-memory adapters, CPT-13.1 (channels), CPT-13.2 (products and selling prices), CPT-13.3 (VAT rates), CPT-13.4 (packaging and the flat amount); then SQLite, CPT-13.7; the operations and their commands, CPT-13.8; the composition with Recipes and Purchasing, CPT-13.9; the duplication of a sold recipe, CPT-13.6 (Q-1107). Once the full cost on a channel and the margins are read from the core (CPT-14.6, CPT-14.2, CPT-14.12), the reads of the screen, CPT-13.11, then the screen Canaux, CPT-13.5, then selling on a channel from its page, CPT-13.10.

The rewrite split the tickets by layer, as the port of M1 was: the storage of CPT-13.1 to CPT-13.4 became CPT-13.7, their routes CPT-13.8, the refusals of Recipes and Purchasing composed on SQLite CPT-13.9, and what the screen needs of the core CPT-13.11. The screen was split too: CPT-13.5 keeps the settings, the new channel and the table, CPT-13.10 takes the changes of a product in the table, the sale of a recipe or a resold article from the row under it, and the undo banner. Deleting a channel is left out, as it waits for M3 (Q-1105). No ticket was canceled.
