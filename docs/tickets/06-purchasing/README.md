# 06 Purchasing

Articles, suppliers, offers and dated purchase prices: what the material cost is computed from (Q-307, Q-308, Q-313, Q-314).

Milestone: M1, recipes and material cost.

## Notes

The tickets are written in full, one file each.

The port to the Rust core, written on 2026-12-02 ([`../../decisions.md`](../../decisions.md), "A desktop application"): the merged tickets CPT-06.1 to CPT-06.8 are its specification, their tests kept case for case. In order: the domain (CPT-06.9 articles, suppliers and packs; CPT-06.10 offers, prices and the unit price), the use cases (CPT-06.11 articles and suppliers; CPT-06.12 offers; CPT-06.13 prices, unit prices and today at the station), SQLite (CPT-06.14 articles and suppliers, with the write unit begun with `BEGIN IMMEDIATE`; CPT-06.15 offers and prices), the operations and commands (CPT-06.16 articles and suppliers, with the refusals and their data; CPT-06.17 offers, prices and unit prices), the screens (CPT-06.18 the Purchasing screen; CPT-06.19 the page of an article), then the TypeScript removed (CPT-06.20), after that of Recipes and of the material cost, which the Node server composes with Purchasing.

Until the venue becomes an object (CPT-12.5, M2), today at the venue is the day at the station, in the system's time zone (CPT-06.13).
