# 26 Allergens, nutrition values and labels

An article's allergens, its traces and its nutrition values per 100 g; a recipe's drawn from its components and its bases, on its technical sheet, in a tab "Étiquette" and on paper; printed alone as a poster, as window labels and as the product label ([`../../decisions.md`](../../decisions.md), "The technical sheet on paper, and the allergens", "A recipe's allergens and nutrition values, in milestone AL", "One product label").

Milestone: AL, allergens, nutrition values and labels.

## Notes

The mockups were validated by Bram on 2026-12-04: the page "Jalons suivants" of the Prune A canvas, milestone AL, built from [`../../design/prune-a/build/screens-al.mjs`](../../design/prune-a/build/screens-al.mjs). The printed poster, labels, sheet and dossier are those of the page "Impression" ([`../../design/prune-a/build/print.mjs`](../../design/prune-a/build/print.mjs), its PDFs in [`../../design/prune-a/print/`](../../design/prune-a/print/)), validated on 2026-12-03 ("The technical sheet on paper, and the allergens"). The screens are those of Prune A.

The tickets are written in full, one file each, on 2026-12-23 for the Rust core, and rewritten the same day on the findings of an independent read, and the Prune A mockups, once Bram decided that AL, IA and S are prepared before AL starts ([`../../decisions.md`](../../decisions.md), "After M4, AL, IA and S prepared first, then built in a row"). Each mockup is a capture of the reference taken with `docs/design/prune-a/build/shot.mjs` into the folder assets/26.N, and each printed page the first page of its PDF. Their criteria use the figures of the core's example data, whose articles gain their allergens, their traces, their values and their names on the label, and whose recipes gain the weight of a piece after baking, every figure redone by hand in the fifth part of `reference-cases.md` ([CPT-26.15](26.15-example-data-and-reference-cases-of-al.md)). Where a mockup draws other figures, or something no mockup draws is built, the gap is in [`gaps.md`](gaps.md).

What the decisions and the mockups left open was asked in [`questions-for-bram.md`](questions-for-bram.md), with the screens and states no mockup draws; Bram took every recommendation on 2026-12-23 ([`../../decisions.md`](../../decisions.md), "The choices of the tickets of AL"), and the tickets name the choice each leans on. Two points stay open in [`../../questions.md`](../../questions.md): the reference of Bram's sheets of labels, before CPT-26.11, and the reading of R412-11 to R412-14 and Annex V point 19, before CPT-26.10 to CPT-26.12.

The allergens, the traces, the values and the name on the label of an article are held by Purchasing, beside the article, journaled as any change of it. A recipe's are computed by a bounded context of its own, `comptoir-labelling` ("Étiquetage"), pure, which reads the composition of a recipe at any depth and the facts of its articles through ports the app crate fulfils from Recipes and Purchasing, as Forecast reads Profitability (CPT-27.20); it computes and writes every figure, sentence and list the screens and the papers show, and stores nothing. The weight of a piece after baking is a field of the recipe, held by Recipes. The poster and the labels are PDFs written by the Typst engine of the core (`comptoir-typeset`, CPT-27.26), placed to the tenth of a millimetre, printed by the application on the printer chosen or saved.

The order inside the epic:

1. The example data and the reference cases of AL: [CPT-26.15](26.15-example-data-and-reference-cases-of-al.md).
2. The article in the core on in-memory adapters: its allergens and traces, [CPT-26.1](26.1-an-articles-allergens-and-traces.md); its values and its name on the label, [CPT-26.2](26.2-an-articles-nutrition-values-per-100-g.md).
3. SQLite and the commands of the article: [CPT-26.16](26.16-the-allergens-and-values-of-an-article-on-sqlite.md), [CPT-26.17](26.17-the-allergens-and-values-of-an-article-on-the-commands.md).
4. The screens of the article: the table and the inspector, [CPT-26.3](26.3-the-articles-with-their-allergens-and-values.md); the sheet "Modifier", [CPT-26.4](26.4-typing-an-articles-allergens-and-values.md).
5. The weight of a piece after baking and the mark without nutrition values, in Recipes, on SQLite and on the commands, [CPT-26.18](26.18-the-weight-of-a-piece-after-baking.md); in the yield's form, [CPT-26.23](26.23-the-weight-after-baking-in-the-yields-form.md).
6. The recipe in the core: its allergens, [CPT-26.5](26.5-a-recipes-allergens-drawn-from-its-components.md); its values, [CPT-26.6](26.6-a-recipes-nutrition-values-drawn-from-its-components.md); its list of ingredients, [CPT-26.8](26.8-the-list-of-ingredients-of-a-recipe.md).
7. The recipe on the commands: [CPT-26.19](26.19-a-recipes-allergens-values-and-list-on-the-commands.md).
8. The screens of the recipe: the technical sheet and its two details, [CPT-26.7](26.7-the-allergens-and-the-values-on-the-technical-sheet.md); the tab Étiquette, [CPT-26.9](26.9-the-tab-etiquette.md).
9. Printing: a PDF of the core printed or saved, [CPT-26.20](26.20-printing-a-pdf-of-the-core.md); the poster, [CPT-26.10](26.10-printing-the-poster-of-the-allergens.md); the window labels, [CPT-26.11](26.11-printing-the-window-labels.md); the product labels, [CPT-26.12](26.12-printing-the-product-labels.md); the printed sheet, [CPT-26.13](26.13-the-allergens-on-the-printed-sheet.md); the webview's print removed, [CPT-26.24](26.24-removing-the-webview-print.md); the printed dossier, [CPT-26.21](26.21-the-printed-dossier-of-a-recipe.md).
10. The assistant and the export of the data: [CPT-26.14](26.14-the-allergens-and-the-values-for-the-assistant-and-in-the-export.md).
11. The journeys: [CPT-26.22](26.22-journeys-of-the-allergens-and-the-labels.md).

The titled list of 2026-12-04 was split by layer, as M2 to M5 were: CPT-26.1 and CPT-26.2 keep the article in the core on in-memory adapters, and give SQLite to CPT-26.16 and the commands to CPT-26.17; CPT-26.5, CPT-26.6 and CPT-26.8 keep the recipe in the core and give the commands to CPT-26.19; CPT-26.10 keeps the poster and gives the printing of a PDF, which every format uses, to CPT-26.20; CPT-26.13 keeps the printed sheet, now a PDF of the core as decided on 2026-12-04, and gives the removal of the webview's print to CPT-26.24, and gives the printed dossier, which "The technical sheet on paper, and the allergens" draws and no ticket held, to CPT-26.21. CPT-26.15 is new for the example data, as CPT-27.19 was in M4, CPT-26.18 for the weight after baking the values need, with its field in CPT-26.23, and CPT-26.22 for the journeys. No ticket was canceled.

Settled on 2026-12-04 ([`../../decisions.md`](../../decisions.md), "The exports of M4, every PDF made in the core, the labels of AL and the invoices of M5"):

- **The name on a label.** An optional name for the label on the article, a variant of its name, its name by default.
- **The weight after baking.** The weight of one baked piece, or of the whole cake, typed on the recipe after weighing it once; until then the values per 100 g are incomplete.
- **The rules.** The frame is in the decision: the name and the allergens shown on or next to each product sold, the poster as the notice of the tea room, the nutrition values voluntary for a craftsman selling his own products, the product label for direct sale, text at least 1,2 mm high. Regulation (EU) 1169/2011 and the guidance of the Commission on the tolerances (December 2012) were read on 2026-12-23 from the Publications Office of the EU; the tickets follow them and cite the article: the allergen words emphasised in the list and a compound ingredient followed by its own (article 21(1), Annex VII part E), the energy by the factors of Annex XIV in kJ and kcal (articles 31(1), 32(1)), the words of Annex XV, the rounding of table 4, half up, the x-height of article 13(2). The Code de la consommation, R412-11 to R412-14, and Annex V point 19 are still to read before CPT-26.10 to CPT-26.12 start (choice 26).
- **The printing.** The poster and the labels are PDFs made by the Typst engine of the core, placed to the tenth of a millimetre.

Left out of AL:

- Allergens or values proposed from a product's label by AI (milestone IA, mockup `IA-etiquette`).
- The product label completed with a name of sale, a net weight, how to store it, the lot and the use-by date, and printed on a label printer: an idea of the laboratory, which completes this label and draws no other.
