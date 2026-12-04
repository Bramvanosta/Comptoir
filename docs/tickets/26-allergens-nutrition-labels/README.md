# 26 Allergens, nutrition values and labels

An article's allergens, its traces and its nutrition values per 100 g; a recipe's drawn from its components and its bases, on its technical sheet, in a tab "Étiquette" and on paper; printed alone as a poster, as window labels and as the product label ([`../../decisions.md`](../../decisions.md), "The technical sheet on paper, and the allergens", "A recipe's allergens and nutrition values, in milestone AL", "One product label").

Milestone: AL, allergens, nutrition values and labels.

## Notes

The mockups were validated by Bram on 2026-12-04: the page "Jalons suivants" of the Prune A canvas, milestone AL, built from [`../../design/prune-a/build/screens-al.mjs`](../../design/prune-a/build/screens-al.mjs). The printed poster and labels are those of the page "Impression" ([`../../design/prune-a/build/print.mjs`](../../design/prune-a/build/print.mjs)). The screens are those of Prune A, so the epic comes after milestone UI.

The tickets are only titled until AL approaches (Q-603). Then they are written in full, one file each:

- **CPT-26.1 An article's allergens and traces.** The fourteen allergens of the regulation, and the traces, held by Purchasing, stored and read through the commands. An article with no allergens typed is not the same as an article with none.
- **CPT-26.2 An article's nutrition values per 100 g.** Energy, fat and saturates, carbohydrates and sugars, protein, salt, held by Purchasing beside the allergens. An article with no values typed is to complete.
- **CPT-26.3 The articles with their allergens and values.** The table of the articles gains the allergens and the energy per 100 g. The inspector shows both, and where they come from. Mockup `AL-article`.
- **CPT-26.4 Typing an article's allergens and values.** The sheet "Modifier…": the fourteen allergens and the traces, and the values per 100 g. Mockup `AL-article-modifier`.
- **CPT-26.5 A recipe's allergens, drawn from its components.** Computed by the core through the bases, at any depth. Each allergen gives the component that brings it. A component with no allergens typed leaves the recipe incomplete, and says so.
- **CPT-26.6 A recipe's nutrition values, drawn from its components.** Per 100 g of what comes out of the oven and per piece, from the weight of the yield. Each component gives its share of a batch. A component with no values typed counts as zero and is named.
- **CPT-26.7 The allergens and the values on the technical sheet.** They sit in the narrow column, under "À peser", and each has its "Détail…" sheet. Mockups `AL-fiche`, `AL-detail-allergenes`, `AL-detail-valeurs`.
- **CPT-26.8 The list of ingredients of a recipe.** It is built by the core, by weight decreasing, a base given with its own ingredients in brackets and the allergens in bold.
- **CPT-26.9 The tab Étiquette.** The third tab of a recipe:
  - in the content, the allergens with what brings each, and the values for 100 g and for a piece;
  - in the inspector, the product label as it prints, what is incomplete, and what the recipe does not contain.

  Mockup `AL-etiquette`.
- **CPT-26.10 Printing the poster of the allergens.** "Imprimer…" from the tab, format "Affiche", one recipe per A4 page, in colour or in black and white. Mockup `AL-imprimer-affiche`.
- **CPT-26.11 Printing the window labels.** 8 to an A4 sheet. The tab's recipe comes first, then other recipes are added, each with its number of labels; the preview fills as they are chosen. Mockup `AL-imprimer-vitrine`.
- **CPT-26.12 Printing the product labels.** 21 to an A4 sheet, recipes grouped the same way, with the date made. What a recipe misses is said before printing. Mockup `AL-imprimer-produit`.
- **CPT-26.13 The allergens in the printed dossier and on the printed sheet.** What CPT-07.7 prints gains the allergens, as the page "Impression" draws them.
- **CPT-26.14 The allergens and the values for the assistant and in the export.** The tools of the local MCP server read an article's and a recipe's allergens and values, and write an article's. The export and the import carry them.

The order: the article first (CPT-26.1 to CPT-26.4), then the recipe in the core (CPT-26.5, CPT-26.6, CPT-26.8), its screens (CPT-26.7, CPT-26.9), the printing (CPT-26.10 to CPT-26.13), and the assistant and the export last (CPT-26.14).

To settle before the tickets are written:

- **The name of an article on a label.** The list of ingredients needs a name such as "farine de blé" where the article is "Farine T55". It could be a field of the article, or its name by default.
- **The weight after baking.** The values per 100 g need it. It could be the weight of the yield (12 pieces of 100 g), or a loss typed on the recipe.
- **What the regulation asks of a label.** The legal mentions for prepacked and non-prepacked food, checked against the official texts before CPT-26.8 and CPT-26.12 are written.

Left out of AL:

- Allergens or values proposed from a product's label by AI (milestone IA, mockup `IA-etiquette`).
- The product label completed with a name of sale, a net weight, how to store it, the lot and the use-by date, and printed on a label printer: an idea of the laboratory, which completes this label and draws no other.
