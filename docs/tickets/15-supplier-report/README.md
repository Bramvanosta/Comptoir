# 15 Supplier report

The comparison of offers for one article, the evolution of a supplier's prices and the list of what is bought from each supplier (Q-316). Real spending comes with invoice reading.

Milestone: M3, suppliers and control of the assistant.

## Notes

The screens are mocked up on the Prune A canvas, page "Jalons suivants", milestone M3, built from [`../../design/prune-a/build/screens-m3.mjs`](../../design/prune-a/build/screens-m3.mjs); Bram validated them on 2026-12-04; the tickets are written in full when M3 approaches (Q-603). The screens are those of Prune A, so the epic comes after milestone UI.

The tickets, only titled until M3 approaches:

- **CPT-15.1 Comparison of offers for one article.** The offers of an article side by side, at their price per unit, and what retaining another would change: the recipes that get cheaper or dearer, and whether one falls below its target. "Retenir cette offre" from there. Mockup `Article-comparer-offres`.
- **CPT-15.2 Evolution of prices.** The price of an article's retained offer since a date, as a chart, and what its last change did: each recipe's cost before and after, and the margins that fall below their target (M2). Mockup `Article-hausse`.
- **CPT-15.3 Supplier report screen.** Under Achats: each supplier with its articles, its retained offers and the date of its last price; one supplier opened shows what is bought there and the evolution of its prices, or says none has changed. Mockups `Rapport-fournisseur`, `Rapport-un-fournisseur`, `Rapport-prix-inchanges`.
- **CPT-15.4 An offer moved to another article, two articles merged.** An offer and its prices attached to another article whose unit takes its pack, refused otherwise; two articles merged into one, the components of every recipe pointed at the one kept, its preferred offer chosen, a recipe holding both said; each journaled so that Activité tells it. Added by Bram on 2026-12-05 from the trial of the assistant (docs/decisions.md, "The trial of the assistant on real recipes"); its mockup comes with M3.
