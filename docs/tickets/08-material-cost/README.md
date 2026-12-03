# 08 Material cost

The first part of the full cost, in the Profitability context: the cost of the components of a recipe at the latest price of their preferred offers, proven by reference cases Bram can check by hand (Q-501, Q-407).

Milestone: M1, recipes and material cost.

## Notes

The tickets are written in full, one file each.

The port to the Rust core, written on 2026-12-02 ([`../../decisions.md`](../../decisions.md), "A desktop application"): CPT-08.4 (the computation and its reference cases, read from the example data in Rust, CPT-05.8), CPT-08.5 (the use cases, their composition from Recipes and Purchasing, and the commands), then CPT-08.6 (the TypeScript removed, the first of the three contexts, taking the proposals of a component and the example data of TypeScript with it). CPT-08.3, the journeys of the cost, is rewritten to run on the Rust core (CPT-05.7) on the example data loaded by CPT-05.2.
