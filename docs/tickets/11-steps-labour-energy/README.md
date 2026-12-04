# 11 Labour and energy

Labour and energy computed from the times of the steps, for the reference batch (Q-105, Q-107, Q-305). The steps themselves are typed and read from M1 (CPT-07.8, CPT-07.9).

Milestone: M2, full cost and margins.

## Notes

The tickets are written in full, one file each. The number CPT-11.1 was the steps of a recipe, moved to M1 as CPT-07.8; it is not reused.

The appliances belong to the venue: CPT-11.2 follows CPT-12.5, and the labour cost (CPT-11.3) uses the target hourly rate of CPT-12.2. A step written in M1 names its appliance freely; CPT-11.5 links those names to the appliances of the venue.

### The Prune A mockups

The tickets were written on 2026-12-01 against the mockups of `mockups/m2.html` and their assets. The screens of M2 were redrawn since on Prune A (the canvas, page "Jalons suivants", milestone M2, built from [`../../design/prune-a/build/screens-m2.mjs`](../../design/prune-a/build/screens-m2.mjs), and the screens `Canaux`, `Etablissement`, `Appareils`, `Recettes` and `Recette-edition` of [`../../design/prune-a/build/screens.mjs`](../../design/prune-a/build/screens.mjs)). M2 comes after milestone UI, and its tickets are rewritten for the Rust core before it starts: that rewrite cites these mockups instead of the assets, and takes what they change, checked on 2026-12-04:

- CPT-11.6 cites `Appareils` and `Rentabilite-appareil-relier`. A row is changed through its "…" menu, and the toolbar has "Nouvel appareil" beside the row to add, where the ticket changes values in place.
- CPT-11.7 cites `Recette-edition`, `Recette-etape-appareil`, `Recette-etape-inconnu` and `Recette-etape-creer-appareil`. The chooser searches with "Chercher ou créer un appareil" and shows each appliance's utilisation. An appliance created from a step asks for its utilisation as well as its power, with a live line of the step's energy.
