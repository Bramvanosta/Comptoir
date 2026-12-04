# 12 Venue settings

The venue as an object, with its name, its time zone and its VAT, whose time zone tells today at the venue; its fixed charges, its target hourly rate and its production hours, dated; the hourly cost of the workshop they give; and the entry Établissement of the area Rentabilité where they are typed (Q-106, Q-309, Q-1002, Q-1007, Q-1010).

Milestone: M2, full cost and margins.

## Notes

The tickets were written in full on 2026-12-01, then rewritten on 2026-12-04 for the Rust core and on the Prune A mockups (`Etablissement` of [`../../design/prune-a/build/screens.mjs`](../../design/prune-a/build/screens.mjs), `Rentabilite-charge-nouvelle` and `Rentabilite-taux-date` of [`../../design/prune-a/build/screens-m2.mjs`](../../design/prune-a/build/screens-m2.mjs)), their captures replacing those of `mockups/m2.html`. Each is built layer by layer in `comptoir-profitability`, `comptoir-sqlite` and the app crate, as the contexts of M1 were.

The order: CPT-12.5 first, the venue and its time zone replacing the day at the station behind the port of the station's time; then CPT-12.1 (the fixed charges), CPT-12.2 (the rate and the production hours), CPT-12.3 (the hourly cost of the workshop), CPT-12.7 (their SQLite adapters), CPT-12.8 (the operations and commands); the screens, once the example data of M2 is loaded (CPT-14.9): CPT-12.6 (Rentabilité in the sidebar and the venue's name), CPT-12.4 (Établissement, the venue and the work), CPT-12.9 (its inspector, the workshop and the fixed charges).

What the rewrite changed: the venue is made by the core at the opening of a database that has none, with the system's time zone and without a name, since the station has no configuration; Rentabilité is an area of the sidebar with the entries Canaux, Établissement and Appareils, not three tabs, and the layout of a narrow window is gone (P-12); a fixed charge has no note; a charge that stops gets an amount of zero from its day. CPT-12.7 and CPT-12.8 were split from CPT-12.1 to CPT-12.3 and CPT-12.5, which held their adapters and their routes, and CPT-12.9 from CPT-12.4, to keep each ticket to the size guide. None is canceled.
