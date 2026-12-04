# 12 Venue settings

The venue as an object, its fixed charges, its target hourly rate and its production hours, dated, and the hourly cost of the workshop they give (Q-106, Q-309, Q-1002, Q-1007, Q-1010).

Milestone: M2, full cost and margins.

## Notes

The tickets are written in full, one file each. CPT-12.5 comes first: the name and the time zone of the venue, configuration values in M1, become an object that the other settings belong to. CPT-12.6 opens the entry Rentabilité of the navigation and the frame of its three tabs; CPT-12.4 is the tab Établissement.

### The Prune A mockups

The tickets were written on 2026-12-01 against the mockups of `mockups/m2.html` and their assets. The screens of M2 were redrawn since on Prune A (the canvas, page "Jalons suivants", milestone M2, built from [`../../design/prune-a/build/screens-m2.mjs`](../../design/prune-a/build/screens-m2.mjs), and the screens `Canaux`, `Etablissement`, `Appareils`, `Recettes` and `Recette-edition` of [`../../design/prune-a/build/screens.mjs`](../../design/prune-a/build/screens.mjs)). M2 comes after milestone UI, and its tickets are rewritten for the Rust core before it starts: that rewrite cites these mockups instead of the assets, and takes what they change, checked on 2026-12-04:

- CPT-12.6 and CPT-12.4 cite `Etablissement`. Canaux, Établissement and Appareils are entries of the sidebar under Rentabilité, not three tabs, and the phone bar at 760 px goes (the phone is the native application of milestone Mobile).
- CPT-12.4 also cites `Rentabilite-charge-nouvelle` and `Rentabilite-taux-date`. The form of a new charge has no note (Nom, Montant, par mois or par an, À partir du): either CPT-12.1 drops the optional note, or the mockup gains it.
