# 14 Full cost and margins

The full cost broken down, the margin and the margin rate per channel, the target and the minimum price, with the labour switch (Q-105, Q-312, Q-403, Q-405, Q-406, Q-1006, Q-1008, Q-1009).

Milestone: M2, full cost and margins.

## Notes

The tickets are written in full, one file each. The example data and the reference cases of M2 (CPT-14.9) come before the computation they prove (CPT-14.1, CPT-14.6, CPT-14.2). The tools of the connector (CPT-14.5 for reading, CPT-14.11 for writing) and the journeys (CPT-14.10) close the milestone.

### The Prune A mockups

The tickets were written on 2026-12-01 against the mockups of `mockups/m2.html` and their assets. The screens of M2 were redrawn since on Prune A (the canvas, page "Jalons suivants", milestone M2, built from [`../../design/prune-a/build/screens-m2.mjs`](../../design/prune-a/build/screens-m2.mjs), and the screens `Canaux`, `Etablissement`, `Appareils`, `Recettes` and `Recette-edition` of [`../../design/prune-a/build/screens.mjs`](../../design/prune-a/build/screens.mjs)). M2 comes after milestone UI, and its tickets are rewritten for the Rust core before it starts: that rewrite cites these mockups instead of the assets, and takes what they change, checked on 2026-12-04:

- CPT-14.3 cites `Recette-edition`, `Recette-sans-main-oeuvre`, `Recette-reglage-manquant` and `Recette-etape-inconnu`. The cost sits in the inspector. The causes of an incomplete cost are in its callout, each with its button ("Donner un prix", "Relier", "Le saisir"), not in a notice on top of the page. The inspector's section "Les temps" gains a criterion. The example of AC3 and of CPT-14.9 (the gelatine without a price, "au moins 38,49 €") and that of the mockup (the raspberry purée, "Au moins 21,40 €") are made one.
- CPT-14.4 cites `Recettes`, `Recettes-marge-marche` and `Recettes-sans-canal`. The channel is chosen with the pop-up "Marge sur", not a chip; "À regarder" is an entry of the sidebar; the tile shows no price including VAT. A list with no channel says so and offers "Créer un canal", each tile "Sur aucun canal".
- CPT-14.7 cites `Recette-edition`, `Recette-donner-un-prix` and `Recette-reglage-manquant`. The cards sit in the content, the cost panel being in the inspector. A price is given in a sheet, "Vendre sur …", with the price including VAT, the VAT rate, the packaging, the quantity per piece and the margin as it is typed. A card of an incomplete cost says "au moins" for the cost and "au plus" for the margin and its rate.
- CPT-14.8 cites `Recettes-marge-marche` and `Recette-sans-main-oeuvre`. The switch is one toggle button "Main d'oeuvre" in the toolbar of the recipes and of a recipe; the segmented control stays on Canaux.
- CPT-14.10 cites `Recette-edition`, `Etablissement` and `Rentabilite-taux-date`. CPT-14.5 has no Prune A screen to cite.
