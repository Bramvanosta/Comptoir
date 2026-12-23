# Questions for Bram on the tickets of AL

What the decisions and the mockups of AL leave open, found while writing the tickets of epic 26 on 2026-12-23. Each question has two or three options, Claude's recommendation first, and the tickets it changes. The tickets are written on the recommendations; an answer that differs rewrites the tickets it names before they start. Once answered, the choices go to [`../../decisions.md`](../../decisions.md) as "The choices of the tickets of AL", and this file is removed.

## The article

1. **The values of an article dosed in millilitres** (the milk). The sheet "Modifier" says "Valeurs pour 100 g".
   - A. Per 100 g for every article; a quantity in millilitres or in pieces is weighed with the conversions its cost already uses (the weight of a litre or of a piece), as the total weight of the ingredients does (decisions.md, 2026-12-10); a line without a conversion counts for nothing and is named. **Recommended**: one rule, already known.
   - B. Per 100 ml for an article dosed in a volume, a millilitre counted as a gram.
   - C. A density typed on the article.
   CPT-26.2, CPT-26.6.

2. **Which articles hold allergens and values.**
   - A. Ingredients and products resold as they are; a packaging holds none and is never "à compléter". **Recommended**.
   - B. Every article.
   CPT-26.1, CPT-26.2, CPT-26.3.

3. **An article typed "aucun" and an article not typed.** The decision says they differ; the sheet "Modifier" draws chips only.
   - A. An article becomes typed at its first "Enregistrer": with no chip on, it contains none. The seven values are typed together or not at all, a partial set refused naming the first value missing; "0" is a value. **Recommended**.
   - B. A checkbox "Aucun allergène" beside the chips, and each value typed on its own.
   CPT-26.1, CPT-26.2, CPT-26.4.

4. **Where the name on the label is typed** (settled on 2026-12-04, not drawn).
   - A. A field "Nom sur l'étiquette" at the top of the sheet "Modifier", its placeholder the article's name. **Recommended**: it is typed with what the label prints.
   - B. Beside the article's name, in its header.
   CPT-26.2, CPT-26.4. Mockup missing (M2 below).

5. **"D'après" in the inspector** ("Étiquette du fournisseur, Chocolatier exemple, sac de 5 kg, 2 déc. 2026"): nothing in the sheet "Modifier" types it.
   - A. A source chosen in "Modifier" (Étiquette du fournisseur, Fiche technique du fournisseur, Table de référence, Estimé), the day of the last change kept by the core, and for the first two the supplier and the pack of the preferred offer that day. **Recommended**.
   - B. The day of the last change alone.
   - C. No "D'après".
   CPT-26.2, CPT-26.3, CPT-26.4. Mockup missing (M2).

6. **The table of the articles.** Today it shows "Offre préférée" and "Prix"; the mockup draws "Allergènes" and "Pour 100 g" in their place.
   - A. The table keeps its columns and gains "Allergènes" and "Pour 100 g" after them. **Recommended**: nothing is lost.
   - B. A choice in the toolbar, "Prix" or "Allergènes", switching the two last columns.
   - C. Replaced, as drawn.
   CPT-26.3. Mockup missing (M11).

7. **"à compléter" in the toolbar of Articles.**
   - A. Counts the articles whose allergens or values are not typed, beside what it counts today, and the inspector says which. **Recommended**.
   - B. Unchanged; the column "Pas saisis" alone says it.
   CPT-26.3.

## The recipe

8. **A component on demand** (the milk offered with a tea, out of the cost).
   - A. Its allergens count, said "sur demande" in what brings each; its values count in nothing, as its cost counts in nothing; it is left out of the list of ingredients. **Recommended**: a customer may be served it.
   - B. Counted in both, and in the list.
   - C. Counted in nothing.
   CPT-26.5, CPT-26.6, CPT-26.8.

9. **The traces of a recipe.** An article has its traces ("peut contenir"); no mockup shows a recipe's.
   - A. Drawn from its components, less what it contains, written "Peut contenir : fruits à coque" on the tab, in the detail, on the poster and on both labels. **Recommended**.
   - B. On the screens only, never printed.
   - C. On the article only.
   CPT-26.5, CPT-26.7, CPT-26.9 to CPT-26.12. Mockup missing (M4).

10. **"Ne contient pas" while a component is not typed.** The mockups draw "Ne contient pas, 10" beside "Citron vert, allergènes pas saisis".
    - A. On the screens, said with "sous réserve de Citron vert"; on paper, left out until the recipe is complete. **Recommended**: paper must not claim what is not known.
    - B. As drawn, everywhere.
    - C. Hidden everywhere until complete.
    CPT-26.5, CPT-26.7, CPT-26.9, CPT-26.10, CPT-26.13.

11. **Printing a recipe that is incomplete.** The mockup of the product labels says what misses and prints.
    - A. Printing stays possible, the sheet says what misses before, each paper carrying only what is known (question 10). **Recommended**: as drawn.
    - B. Refused until the recipe is complete.
    CPT-26.10 to CPT-26.12.

12. **Where the weight of a piece after baking is typed** (settled on 2026-12-04, not drawn).
    - A. In the yield's form of Édition, "Poids d'une pièce après cuisson" under the number of pieces, and from the line "Poids après cuisson à saisir" of the tab's "Incomplet". **Recommended**.
    - B. On the tab Étiquette only.
    CPT-26.18, CPT-26.9. Mockup missing (M1).

13. **The values per piece before the weight after baking is typed.**
    - A. Per piece shown, a batch divided by its pieces; per 100 g said missing. **Recommended**: per piece needs no weight.
    - B. Both missing.
    CPT-26.6, CPT-26.7, CPT-26.9.

14. **A recipe whose yield is a weight** (a base, 1,5 kg) **and a drink**.
    - A. Every recipe has the tab Étiquette; a yield in weight gives per 100 g of its yield and no piece; a drink is a recipe in pieces like any. **Recommended**.
    - B. Only recipes in pieces have the tab.
    CPT-26.6, CPT-26.9. Mockup missing (M9).

15. **The rounding of the values.**
    - A. The rounding of the guidance of the Commission everywhere, screens and paper: energy to the unit; fat, carbohydrate, sugars and protein to the gram from 10 g and to 0,1 g under, "< 0,5 g" under 0,5 g; saturates the same, "< 0,1 g" under 0,1 g; salt to 0,1 g from 1 g, to 0,01 g under, "< 0,01 g" under 0,0125 g. **Recommended**: one figure everywhere, the one the label must print.
    - B. That rounding on paper, one decimal on the screens.
    CPT-26.6 and every ticket that shows a value.

16. **The energy in kilojoules.** The mockups write kcal only; a nutrition declaration gives kJ and kcal.
    - A. The product label prints "2 089 kJ / 499 kcal", the kilojoules computed by the core from the kilocalories (× 4,184); the screens keep kcal alone. **Recommended**, once the regulation is read (question 29).
    - B. The article gains its kilojoules, typed.
    - C. Kcal only, as drawn.
    CPT-26.6, CPT-26.12.

17. **"dont saturées" on the tab.** The detail draws seven rows, the tab six (no saturates).
    - A. Seven rows on the tab too. **Recommended**: the label prints the saturates.
    - B. As drawn.
    CPT-26.9.

18. **The date "à jour du"** (detail of the allergens, poster).
    - A. The latest day among the recipe's changes of its components and the changes of the allergens of the articles it reaches. **Recommended**.
    - B. The day it is read.
    CPT-26.5, CPT-26.7, CPT-26.10.

19. **"Saisir" on a component not typed.**
    - A. Opens that article's sheet "Modifier" over the recipe, which reads again once it is saved; for a base, opens the base on its tab Étiquette. **Recommended**.
    - B. Opens the article on Articles.
    CPT-26.7, CPT-26.9.

20. **The example data and "Fruits à coque".** The mockups' pâte sucrée holds almond; the set's does not.
    - A. The set keeps its recipes: the tartelette has three allergens, gluten, eggs and milk; the cookie, whose chocolate may contain nuts, shows the traces. Logged as gap G-26.15-1. **Recommended**: every cost case of M1 to M5 holds.
    - B. Almond added to the pâte sucrée, every cost case recomputed.
    CPT-26.15.

## The list of ingredients

21. **What is in bold.** The mockup bolds "amande" in "poudre d'amande".
    - A. The whole name of an ingredient that brings an allergen ("**poudre d'amande**", "**chocolat noir 64 %**"). **Recommended**: the core knows no word inside a name.
    - B. The person marks the word in the name on the label ("poudre d'*amande*").
    - C. The core bolds the words of a lexicon of the fourteen.
    CPT-26.8, CPT-26.9, CPT-26.12.

22. **The case of the names.** The mockup writes them all in lower case ("crème citron (sucre, …").
    - A. Each name with its first letter lowered, unless its second letter is a capital too (an acronym). **Recommended**.
    - B. As typed.
    - C. A recipe gains a name on the label too.
    CPT-26.8.

23. **A base inside a base** (the crème pâtissière in the crème citron).
    - A. Brackets inside brackets: "crème citron (jus de citron, beurre, sucre, crème pâtissière vanille (oeufs, sucre, farine de blé), oeufs)". **Recommended**, once the regulation is read.
    - B. Its ingredients merged into the base that holds it.
    CPT-26.8.

## The papers

24. **The window label.** `AL-imprimer-vitrine` draws labels of 105 × 74 mm with the name and the allergens as icons only; the page "Impression" draws 99,1 × 67,7 mm with each allergen by icon and name and the lines "Fait le" and "À consommer avant le".
    - A. 105 × 74 mm, eight to an A4 sheet without margin; the name, then each allergen by its icon and its name, and the traces; no date lines. **Recommended**: an allergen must be named, not only drawn.
    - B. As `AL-imprimer-vitrine`, icons only.
    - C. As the page "Impression".
    CPT-26.11. Mockup missing (M7).

25. **The foot of the product label.** The mockup prints "Pâtisserie exemple. À consommer dans les 2 jours."; a shelf life is left out of AL.
    - A. The venue's name and "Fait le 30 nov. 2026", the day of the field "Fait le". **Recommended**.
    - B. As drawn, a shelf life typed on the recipe.
    CPT-26.12.

26. **A product label that does not fit 70 × 42 mm at 1,2 mm.**
    - A. Said before printing ("ne tient pas sur une étiquette de 70 × 42 mm"), that recipe left out of the sheet. **Recommended**: the type never shrinks.
    - B. Continued on the next label.
    CPT-26.12. Mockup missing (M8).

27. **More labels than a sheet, and a sheet already started.**
    - A. More labels give more sheets, "34 sur 42, 2 feuilles", the preview showing the first; printing always starts at the first label. **Recommended** for AL.
    - B. Also "Commencer à l'étiquette n", to finish a sheet already started.
    CPT-26.11, CPT-26.12. Mockup missing (M8).

28. **"Ajouter une recette…" on a sheet of labels.**
    - A. A popover searching every recipe of the station, as the adder of components searches, a recipe already on the sheet left out. **Recommended**.
    - B. Only the recipes sold on a channel.
    CPT-26.11, CPT-26.12. Mockup missing (M6).

29. **The articles of the regulation, to read before CPT-26.8 and CPT-26.12.** The decision asks they be checked on EUR-Lex and Légifrance before these tickets are written; from this station on 2026-12-23 EUR-Lex answered empty and Légifrance refused the reading, so nothing was checked and no rule here is taken from memory as checked.
    - A. Read by Bram, or by a session that reaches the two sites, before CPT-26.8 starts: Regulation (EU) 1169/2011, articles 9, 13, 18, 21, 30 to 36, 44 and annexes II, IV, V, VII, XIV, XV, and the Code de la consommation, R412-11 to R412-14; what differs from these tickets rewrites them. **Recommended**.
    - B. The tickets built on the frame of 2026-12-04 as written.
    CPT-26.8, CPT-26.12, and questions 15, 16, 23.

30. **The poster.**
    - A. The tab's recipe alone, one page, as drawn. **Recommended**.
    - B. Several recipes added as on the labels, one page each.
    - C. Also one table of every recipe, as the notice of the tea room.
    CPT-26.10.

31. **Printing from the sheet.** The mockups choose the printer and the copies in Comptoir's own sheet; the decision says "through the system's print sheet or saved".
    - A. As drawn: "Imprimer" prints the PDF on the printer chosen with its copies, without the system's sheet; "Enregistrer en PDF" saves it. **Recommended**: works on High Sierra too.
    - B. "Imprimer" opens the system's print sheet on the PDF; the fields "Imprimante" and "Copies" leave.
    CPT-26.20, CPT-26.10 to CPT-26.12.

32. **The printed sheet.**
    - A. CPT-26.13 moves the printed technical sheet to a PDF of the core, as decided on 2026-12-04, its allergens in the narrow column as the page "Impression" draws them, and "Imprimer" then shows on High Sierra too. **Recommended**.
    - B. The webview's print kept, the allergens added to it.
    CPT-26.13.

33. **The printed dossier** (a cover, then a page per group, decided on 2026-12-03, in AL).
    - A. Built in AL, CPT-26.21, without "Matériel", which no recipe holds. **Recommended**.
    - B. Built in AL with "Matériel", the recipe gaining its tools (a field and a mockup to draw).
    - C. Left for later.
    CPT-26.21.

## Missing mockups

Screens and states no mockup draws, with the ticket that needs each. Recommended: M1, M2 and M7 drawn and validated before their tickets start, as the logo's row was in M4; the others built as their neighbours and logged in [`gaps.md`](gaps.md).

- **M1.** The field of the weight of a piece after baking in the yield's form, and the narrow column and the tab before it is typed (CPT-26.18, CPT-26.7, CPT-26.9; question 12).
- **M2.** "Nom sur l'étiquette" and the source of "D'après" in the sheet "Modifier" (CPT-26.4; questions 4, 5).
- **M3.** The inspector of an article not typed, and of an article typed "aucun" (CPT-26.3).
- **M4.** A recipe's traces on the screens and on paper (CPT-26.7, CPT-26.9 to CPT-26.12; question 9).
- **M5.** The narrow column of the technical sheet for a recipe incomplete, and for one with no allergen (CPT-26.7).
- **M6.** "Ajouter une recette…" on a sheet of labels (CPT-26.11, CPT-26.12; question 28).
- **M7.** The window label and the product label at their size, as pages of the page "Impression", which draws neither at the size of the mockups of AL (CPT-26.11, CPT-26.12; question 24).
- **M8.** A sheet of labels beyond one page, and a recipe whose product label does not fit (CPT-26.11, CPT-26.12; questions 26, 27).
- **M9.** The tab Étiquette of a recipe complete (no "Incomplet"), of a base whose yield is a weight, and of a drink (CPT-26.9; question 14).
- **M10.** The lines of Activité for a change of an article's allergens, traces, values or name on the label (CPT-26.17).
- **M11.** The articles table with both its prices and its allergens (CPT-26.3; question 6).
- **M12.** How "Imprimer" of the technical sheet chooses its printer and its layout, "Fiche technique" or "Dossier" (CPT-26.13, CPT-26.21; questions 32, 33).
