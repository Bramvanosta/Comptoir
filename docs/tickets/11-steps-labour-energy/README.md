# 11 Labour and energy

Labour and energy computed from the times of the steps, for the reference batch (Q-105, Q-107, Q-305): the appliances of the venue with their power and utilisation, the dated price of the kWh, the appliance of a step, and their screens, Appareils and the steps of the recipe page. The steps themselves are typed and read from M1 (CPT-07.18 to CPT-07.22, CPT-07.9).

Milestone: M2, full cost and margins.

## Notes

The tickets are written in full, one file each. The number CPT-11.1 was the steps of a recipe, moved to M1 as CPT-07.8; it is not reused.

The tickets were rewritten on 2026-12-04 for the Rust core and on the Prune A mockups (`docs/design/prune-a/build/screens-m2.mjs` and the screens `Appareils` and `Recette-edition` of `screens.mjs`), their captures taken with `docs/design/prune-a/build/shot.mjs`. As in M1, a context is built layer by layer, and what the screens show is computed and worded by the core. Two tickets were split and one added, none canceled:

- CPT-11.2 keeps the domain and the use cases of the appliances and of the price of the kWh; their SQLite adapters, operations and commands are CPT-11.8.
- CPT-11.5 keeps the appliance of a step in Recipes; its composition with Profitability, the operations, the commands and the tools are CPT-11.9.
- CPT-11.10 is new: the reads the two screens show, the costs of the steps on the page of a recipe and the screen Appareils, so that CPT-11.6 and CPT-11.7 only show.

An appliance is not deleted in M2 (Q-1105): the screen Appareils has no "Supprimer", and the refusal of the deletion of an appliance in use left the tickets.

The order inside the epic: CPT-11.2, CPT-11.8 (after the venue and its dated settings, CPT-12.5 and CPT-12.2); CPT-11.5, CPT-11.9; CPT-11.3, CPT-11.4; CPT-11.10 (after the example data of M2, CPT-14.9, and the labour switch, CPT-14.8); then the screens CPT-11.6 (after the entry Rentabilité, CPT-12.6) and CPT-11.7 (after the cost panel, CPT-14.3); CPT-11.11, the appliances of the venue in the reading of a photo, added on 2026-12-06 after its mockup was validated, after CPT-11.6.
