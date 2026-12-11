# 15 Supplier report

The comparison of offers for one article, the evolution of a supplier's prices and the list of what is bought from each supplier (Q-316), and an offer moved to another article or two articles merged. Real spending comes with invoice reading.

Milestone: M3, suppliers and control of the assistant.

## Notes

The tickets are written in full, one file each, for the Rust core and on the Prune A mockups of M3 (`Rapport-fournisseur`, `Rapport-un-fournisseur`, `Rapport-prix-inchanges`, `Article-comparer-offres` and `Article-hausse` of [`../../design/prune-a/build/screens-m3.mjs`](../../design/prune-a/build/screens-m3.mjs)), which Bram validated on 2026-12-04, each mockup a capture of the reference taken with `docs/design/prune-a/build/shot.mjs`. Their criteria use the figures of the core's example data; where a mockup draws others, the ticket says so and its evidence compares what both show.

The order inside the epic:

1. The example data and the reference cases of M3, CPT-15.5: three earlier prices, so that the report has prices that changed, and the cases of a price that changes.
2. The core on in-memory adapters: the report in `comptoir-purchasing`, CPT-15.6; the full costs and the margins with some offers at another price in `comptoir-profitability`, CPT-15.7; the move of an offer, CPT-15.4, then the merge of two articles and its preview, CPT-15.16, in `comptoir-purchasing`.
3. The reads composed on SQLite and served by commands: the report and one supplier, CPT-15.8 (`read_supplier_report`, `read_purchases_of_supplier`); the comparison of offers and a price's last change, CPT-15.9 (`compare_offers_of_article`, `read_last_price_change_of_article`). The reading tools of the assistant (CPT-16.5) call these four operations, and what a request would change (CPT-16.17) calls CPT-15.7.
4. The move and the merge on SQLite, composed with Recipes and Profitability, CPT-15.10; their operations and commands (`move_offer`, `preview_article_merge`, `merge_articles`) and what Activité says, CPT-15.11. A merge asked by the assistant is a request to validate, which `accept_request` runs and `read_request` shows (CPT-16.11, CPT-16.17); CPT-16.8 undoes a move and a merge.
5. The screens: the report under Achats, CPT-15.3; one supplier, CPT-15.12; the comparison of offers, CPT-15.1; what a price's last change did, in the inspector of an article, CPT-15.2.
6. The tools of the assistant to move an offer and merge two articles, CPT-15.14, once the requests to validate exist (CPT-16.2, CPT-16.10, CPT-16.11, CPT-16.17).
7. The journeys, CPT-15.15.

The screens of the move and the merge have no validated mockup yet, so their ticket stays titled, written once Bram validates its mockup (Q-603):

- **CPT-15.13 Moving an offer and merging two articles: the screens.** From Articles, a person moves an offer to another article and merges two articles, on `move_offer`, `preview_article_merge` and `merge_articles` (CPT-15.11): where each starts, how the other article and the preferred offer are chosen, the preview of what a merge changes shown before anything is written, a refusal said with the core's sentence, and the article merged leaving the list behind its banner ("Every deletion behind its banner"). Depends on CPT-15.11 and CPT-25.20; its mockup is to be drawn in `screens-m3.mjs`, with the button "Comparer les offres" in the inspector of an article that has two offers or more, which CPT-15.1 then gains (decided by Bram on 2026-12-07, [`../../decisions.md`](../../decisions.md), "The choices of the tickets of M3").

The titled tickets were split by layer, as M2 was: CPT-15.1 and CPT-15.2 kept their screens, their computation going to CPT-15.7 and CPT-15.9; CPT-15.3 kept the screen of the report, its reads going to CPT-15.6 and CPT-15.8, and one supplier to CPT-15.12; CPT-15.4 kept the move of an offer, the merge going to CPT-15.16, their storage, commands, screens and tools to CPT-15.10, CPT-15.11, CPT-15.13 and CPT-15.14. The curve of the price of an article's preferred offer, which CPT-15.2 was to bring, was built at the acceptance of 0.1.0-rc.5 ([`../../decisions.md`](../../decisions.md), "The price history in the inspector of an article"); CPT-15.2 brings what the last change did. No ticket was canceled.
