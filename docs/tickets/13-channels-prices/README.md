# 13 Channels and prices

Channels with their selling prices, their VAT rates, their packaging and their flat amount per piece; what is sold is a recipe or an article (Q-108, Q-310, Q-311, Q-313, Q-1004, Q-1005).

Milestone: M2, full cost and margins.

## Notes

The tickets are written in full, one file each. The screen of the channels (CPT-13.5) shows margins, so it follows CPT-14.2. A duplicated recipe takes the prices, the rates of its own and the packaging of the original (Q-1107): CPT-13.6 extends the duplication of CPT-07.10 once they exist.

### The Prune A mockups

The tickets were written on 2026-12-01 against the mockups of `mockups/m2.html` and their assets. The screens of M2 were redrawn since on Prune A (the canvas, page "Jalons suivants", milestone M2, built from [`../../design/prune-a/build/screens-m2.mjs`](../../design/prune-a/build/screens-m2.mjs), and the screens `Canaux`, `Etablissement`, `Appareils`, `Recettes` and `Recette-edition` of [`../../design/prune-a/build/screens.mjs`](../../design/prune-a/build/screens.mjs)). M2 comes after milestone UI, and its tickets are rewritten for the Rust core before it starts: that rewrite cites these mockups instead of the assets, and takes what they change, checked on 2026-12-04:

- CPT-13.5 cites `Canaux`, `Rentabilite-canal-nouveau`, `Rentabilite-canal-vide`, `Rentabilite-canal-article` and `Rentabilite-canaux-sans-tva`. The channels are a segmented control of their names, without counts, where the ticket has chips with the number of products. It gains criteria for an article resold as it is, and for a venue without VAT, which has no "TVA par défaut" and says "Prix" for "Prix TTC".
- CPT-13.6 cites `Recette-copie-vendue`, the copy of a sold recipe with its channel cards, now in its out of scope only.
