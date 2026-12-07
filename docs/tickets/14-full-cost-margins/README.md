# 14 Full cost and margins

The full cost broken down, the margin and the margin rate per channel, the target and the minimum price, with the labour switch (Q-105, Q-312, Q-403, Q-405, Q-406, Q-1006, Q-1008, Q-1009).

Milestone: M2, full cost and margins.

## Notes

The tickets are written in full, one file each. They were rewritten on 2026-12-04 for the Rust core and on the Prune A mockups (`docs/design/prune-a/build/screens-m2.mjs`, and the screens `Recettes`, `Recette-edition` and `Etablissement` of `screens.mjs`), each mockup a capture of the reference taken with `docs/design/prune-a/build/shot.mjs`. Their criteria use the figures of the core's example data; where a mockup draws others, the ticket says so and its evidence compares what both show.

The order inside the epic: the example data and the reference cases of M2 (CPT-14.9) come before the computation they prove, built in `comptoir-profitability` on in-memory adapters (CPT-14.1, CPT-14.6, CPT-14.2); CPT-14.12 composes it on SQLite and serves it by commands, the figures written by the core. The screens follow: the preferences of the station and the button "Main d'oeuvre" (CPT-14.8), the cost in the inspector (CPT-14.3), the channel cards (CPT-14.7), the list of recipes (CPT-14.4). The tools of the local MCP server (CPT-14.5 for reading, CPT-14.11 for writing) and the journeys (CPT-14.10) close the milestone.

CPT-14.12 was split from CPT-14.1 in the rewrite, so that the domain and the use cases stay apart from the composition and the commands, as CPT-08.4 and CPT-08.5 are. CPT-14.5 lost its authorisation page, which went with the accounts, and CPT-14.8 keeps its preferences on the station instead of an account.

The drinks joined M2 on 2026-12-04 ([`../../decisions.md`](../../decisions.md), "The drinks in milestone M2"): CPT-14.13 brings the component on demand, out of the cost, and CPT-14.14 the drinks of the example data and the table of a category of cups, after the list of recipes (CPT-14.4) and the channel cards (CPT-14.7).

The guide of the connector joined M2 on 2026-12-07 ([`../../decisions.md`](../../decisions.md), "The guide of the connector in milestone M2"): CPT-14.15, a reading tool of the local MCP server that says how its tools work together, after CPT-14.11.
