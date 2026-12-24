# Questions for Bram on the tickets of AL

What the decisions and the mockups of AL leave open, found while writing the tickets of epic 26 on 2026-12-23 and rewritten the same day on the findings of an independent read. Each question has two or three options, Claude's recommendation first, and the tickets it changes. The tickets are written on the recommendations; an answer that differs rewrites the tickets it names before they start. **Answered by Bram on 2026-12-23** ("Oui, tes recos"): every recommendation is taken, recorded in [`../../decisions.md`](../../decisions.md), "The choices of the tickets of AL", under the same numbers, and the tickets are written on them. The file is kept for the options set aside and for the missing mockups, drawn on 2026-12-23 and validated by Bram on 2026-12-24; the sheets of question 25 and the reading of question 26 stay open in [`../../questions.md`](../../questions.md).

What the regulation decides is not asked: the tickets follow it and cite it. Regulation (EU) 1169/2011 was read in French on 2026-12-23 (publications.europa.eu, CELEX 32011R1169 and the consolidated text 02011R1169-20180101), with the guidance of the Commission on the tolerances of December 2012 (table 4, rounding): an allergen of Annex II named and emphasised in the list of ingredients (article 21(1)); a compound ingredient followed by its own ingredients, a compound under 2 % of the product needing only its allergens (Annex VII, part E); the energy calculated with the factors of Annex XIV (article 31(1)), fat 37 kJ or 9 kcal a gram, carbohydrate and protein 17 kJ or 4 kcal; a declaration giving the energy in kJ and in kcal and the words of Annex XV, "dont acides gras saturés" among them (articles 32, 34, 36(1)); the rounding of the guidance, half up; an x-height of at least 1,2 mm (article 13(2), Annex IV); the fourteen of Annex II in their order. Not read: the Code de la consommation, R412-11 to R412-14 (Légifrance refused the reading), and Annex V, point 19 (question 26).

## The article

1. **Which articles hold allergens and values.**
   - A. Ingredients and products resold as they are; a packaging holds none and is never "à compléter". **Recommended**.
   - B. Every article.
   CPT-26.1, CPT-26.2, CPT-26.3.

2. **An article typed "aucun" and an article not typed.** The decision says they differ; the sheet "Modifier" draws chips only.
   - A. An article becomes typed at its first "Enregistrer": with no chip on, it contains none. The values are typed together or not at all, a partial set refused naming the first value missing; "0" is a value. **Recommended**.
   - B. A checkbox "Aucun allergène" beside the chips, and each value typed on its own.
   CPT-26.1, CPT-26.2, CPT-26.4.

3. **The energy of an article.** The recipe's energy is calculated with the factors of Annex XIV from its fat, carbohydrate and protein (article 31(1)), so a recipe never sums the energies its articles were typed with.
   - A. The article keeps "Énergie" in kcal as drawn, typed from its supplier's label and shown for the article only. **Recommended**: as drawn, and it checks the label read.
   - B. The article's energy computed too, from its own values, the field leaving the sheet.
   CPT-26.2, CPT-26.4, CPT-26.6. Fibre, polyols, alcohol and organic acids are not held, so they count in no energy; an article rich in fibre reads a little lower than its label.

4. **Where the name on the label is typed** (settled on 2026-12-04, not drawn).
   - A. A field "Nom sur l'étiquette" at the top of the sheet "Modifier", its placeholder the article's name. **Recommended**.
   - B. Beside the article's name, in its header.
   CPT-26.2, CPT-26.4. Mockup missing (M2 below).

5. **How an article names its allergens on the label** (article 21(1): the substance of Annex II named and emphasised; Annex VII, part E: a compound ingredient followed by its ingredients). Bold on a whole name, as written first, does not meet it: "chocolat noir 64 %" names neither soja nor lait.
   - A. The name on the label marks the words to emphasise between asterisks ("farine de \*blé\*", "\*beurre\*") and holds, for an article made of several ingredients, its own list as its supplier prints it ("chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de \*soja\*, \*lait\* entier en poudre)"); an article with allergens whose name marks no word is followed by its allergens in brackets, emphasised ("chocolat noir 64 % (**soja**, **lait**)"), and the tab says it is to complete. **Recommended**.
   - B. Its allergens in brackets after its name, always, emphasised.
   CPT-26.2, CPT-26.4, CPT-26.8, CPT-26.15. Mockup missing (M2).

6. **"D'après" in the inspector** ("Étiquette du fournisseur, Chocolatier exemple, sac de 5 kg, 2 déc. 2026"): nothing in the sheet "Modifier" types it.
   - A. A source chosen in "Modifier" (Étiquette du fournisseur, Fiche technique du fournisseur, Table de référence, Estimé), the day of the last change kept by the core, and for the first two the supplier and the pack of the preferred offer that day. **Recommended**.
   - B. The day of the last change alone.
   - C. No "D'après".
   CPT-26.2, CPT-26.3, CPT-26.4. Mockup missing (M2).

7. **The table of the articles.** Today it shows "Offre préférée" and "Prix"; the mockup draws "Allergènes" and "Pour 100 g" in their place.
   - A. The table keeps its columns and gains "Allergènes" and "Pour 100 g" after them. **Recommended**: nothing is lost.
   - B. A choice in the toolbar, "Prix" or "Allergènes", switching the two last columns.
   - C. Replaced, as drawn.
   CPT-26.3. Mockup missing (M11).

8. **"à compléter" in the toolbar of Articles.**
   - A. Counts the articles whose allergens or values are not typed, beside what it counts today. **Recommended**.
   - B. Unchanged; the column "Pas saisis" alone says it.
   CPT-26.3.

## The recipe

9. **A component on demand** (the milk offered with a tea, out of the cost).
   - A. Its allergens count, said "sur demande" in what brings each; its values count in nothing, as its cost; it is left out of the list of ingredients. **Recommended**.
   - B. Counted in both, and in the list.
   - C. Counted in nothing.
   CPT-26.5, CPT-26.6, CPT-26.8.

10. **The traces of a recipe.** An article has its traces; no mockup shows a recipe's.
    - A. Drawn from its components, less what it contains, written "Peut contenir : fruits à coque" on the tab, in the detail, on the poster and on both labels. **Recommended**.
    - B. On the screens only.
    - C. On the article only.
    CPT-26.5, CPT-26.7, CPT-26.9 to CPT-26.12. Mockup missing (M4).

11. **"Ne contient pas" while a component is not typed.** The mockups draw "Ne contient pas, 10" beside "Citron vert, allergènes pas saisis".
    - A. On the screens, said with "sous réserve de Citron vert"; on paper, left out until the recipe is complete. **Recommended**.
    - B. As drawn, everywhere.
    - C. Hidden everywhere until complete.
    CPT-26.5, CPT-26.7, CPT-26.9, CPT-26.10, CPT-26.13, CPT-26.21.

12. **Printing a recipe that is incomplete.**
    - A. Printing stays possible, the sheet says what misses before, each paper carrying only what is known. **Recommended**: as drawn.
    - B. Refused until the recipe is complete.
    CPT-26.10 to CPT-26.12.

13. **Where the weight of a piece after baking is typed** (settled on 2026-12-04, not drawn).
    - A. In the yield's form of Édition, "Poids d'une pièce après cuisson" under the number of pieces, and from the line "Poids après cuisson à saisir" of the tab. **Recommended**.
    - B. On the tab Étiquette only.
    CPT-26.23, CPT-26.9. Mockup missing (M1).

14. **The values per piece before the weight after baking is typed.**
    - A. Per piece shown, a batch divided by its pieces; per 100 g said missing. **Recommended**.
    - B. Both missing.
    CPT-26.6, CPT-26.7, CPT-26.9.

15. **A recipe whose yield is a weight** (a base, 1,5 kg).
    - A. It has the tab Étiquette, its values per 100 g of its yield and no piece. **Recommended**.
    - B. Only recipes in pieces have the tab.
    CPT-26.6, CPT-26.9. Mockup missing (M9).

16. **The values of a drink.** A declaration gives the food as sold (article 31(3)); a tea's values drawn from its leaves are not those of the cup, and its water counts nothing.
    - A. A recipe can be marked "sans valeurs nutritionnelles" (the infusions); its tab, its sheet and its labels then give its allergens alone. **Recommended**.
    - B. Per 100 ml, the volume of a cup typed as its weight after baking and the water counting zero, the leaves still counted.
    - C. As any recipe.
    CPT-26.6, CPT-26.9, CPT-26.18. Mockup missing (M13).

17. **What the values write in their small cases.** The guidance writes "< 0,5 g" (fat, carbohydrate, sugars, protein), "< 0,1 g" (saturates) and "< 0,01 g" (salt) at or under its thresholds, or "0 g" when there is none.
    - A. "< 0,5 g", "< 0,1 g", "< 0,01 g" at or under the threshold, "0 g" only when the value is zero; the same on the screens and on paper. **Recommended**.
    - B. "0 g" at or under the threshold.
    CPT-26.6.

18. **The words of the values on the screens.** On paper the declaration says "dont acides gras saturés" (Annex XV); the screens draw "dont saturées".
    - A. Paper as Annex XV, the screens as drawn. **Recommended**: the screens are narrow.
    - B. Annex XV's words on the screens too.
    CPT-26.7, CPT-26.9, CPT-26.12, CPT-26.17.

19. **"dont saturées" on the tab.** The detail draws seven rows, the tab six.
    - A. Seven rows on the tab too. **Recommended**.
    - B. As drawn.
    CPT-26.9.

20. **The date "à jour du"** (detail of the allergens, poster).
    - A. The latest day among the recipe's changes of its components and the changes of the allergens of the articles it reaches. **Recommended**.
    - B. The day it is read.
    CPT-26.5, CPT-26.7, CPT-26.10.

21. **"Saisir" on a component not typed.**
    - A. Opens that article's sheet "Modifier" over the recipe, which reads again once saved; for a base, opens the base on its tab Étiquette. **Recommended**.
    - B. Opens the article on Articles.
    CPT-26.7, CPT-26.9.

22. **The example data and its nuts.** The mockups' pâte sucrée holds almond and the set's does not; and "Cookie chocolat noisette", "Financier noisette" and "Entremets framboise pistache" hold no nut, though their names call one (article 21 asks that a name referring to an allergen not mislead).
    - A. The set keeps its recipes and figures; the three are renamed "Cookie chocolat", "Financier" and "Entremets framboise" in every file that names them. **Recommended**: no cost case of M1 to M5 changes.
    - B. A "Poudre de noisette" and a "Pistache émondée" added to the three, every cost and forecast case recomputed.
    - C. Kept as they are, logged as a gap.
    CPT-26.15, and the names in every ticket of AL.

## The list of ingredients

23. **The case of the names.** The mockup writes them all in lower case.
    - A. Each name with its first letter lowered, unless its second letter is a capital too. **Recommended**.
    - B. As typed.
    - C. A recipe gains a name on the label too.
    CPT-26.8.

24. **A base inside a base** (the crème pâtissière in the crème citron). Annex VII, part E allows a compound ingredient within a compound one.
    - A. Brackets inside brackets: "crème citron (jus de citron, beurre, sucre, crème pâtissière vanille (œufs, sucre, farine de blé), œufs)". **Recommended**.
    - B. Its ingredients merged into the base that holds it.
    CPT-26.8.

## The papers

25. **The sheets of labels.** Three by seven on an A4 sheet are 70 × 42,3 mm, two by four 105 × 74,25 mm; at 42 mm the seventh row drifts by 2 mm.
    - A. The product labels 70 × 42,3 mm, three by seven, no side margin, 0,45 mm at the top; the window labels 105 × 74 mm, two by four, no side margin, 0,5 mm at the top; Bram names the reference of his sheets and the tickets take its figures. **Recommended**.
    - B. Another sheet, its reference given.
    CPT-26.11, CPT-26.12.

26. **What is still to read.** Légifrance refused the reading of R412-11 to R412-14 of the Code de la consommation, and Annex V, point 19 (the craftsman's exemption from the nutrition declaration) was not read.
    - A. Read by Bram, or by a session that reaches Légifrance, before CPT-26.10 and CPT-26.12 start; what differs rewrites them. **Recommended**.
    - B. Built on the frame of 2026-12-04.
    CPT-26.10 to CPT-26.12.
    **Answered on 2026-12-24**: read that day on codes.droit.org and publications.europa.eu, Légifrance still refusing; Bram took the three recommendations of the reading ("Oui, tes recos"): gluten names its cereals and the nuts their kinds, "Ne contient pas" leaves paper, a product label that does not fit tries the short declaration ([`../../decisions.md`](../../decisions.md), "The reading of the Code de la consommation and of Annex V"). CPT-26.1, CPT-26.3 to CPT-26.5, CPT-26.10 to CPT-26.17, CPT-26.19 and CPT-26.21 are rewritten on it.

27. **The window label.** `AL-imprimer-vitrine` draws the allergens as icons only; the page "Impression" draws each by icon and name with the lines "Fait le" and "À consommer avant le".
    - A. The name, then each allergen by its icon and its name, and the traces; no date lines. **Recommended**: an allergen must be named, not only drawn.
    - B. As `AL-imprimer-vitrine`, icons only.
    - C. As the page "Impression".
    CPT-26.11. Mockup missing (M7).

28. **How many labels a recipe starts with.** The mockups start the tartelette at 2 window labels and 12 product labels.
    - A. A window label for each recipe added; product labels as many as the pieces of its batch (12 for the tartelette), at most what is left of the sheet. **Recommended**.
    - B. Both fill what is left of the sheet.
    CPT-26.11, CPT-26.12.

29. **The foot of the product label.** The mockup prints "Pâtisserie exemple. À consommer dans les 2 jours."; a shelf life is left out of AL.
    - A. The venue's name and "fait le 30 nov. 2026", the day of the field "Fait le". **Recommended**.
    - B. As drawn, a shelf life typed on the recipe.
    CPT-26.12.

30. **A product label that does not fit 70 × 42,3 mm at 1,2 mm.**
    - A. Said before printing, that recipe left out of the sheet. **Recommended**: the type never shrinks.
    - B. Continued on the next label.
    CPT-26.12. Mockup missing (M8).

31. **More labels than a sheet, and a sheet already started.**
    - A. More labels give more sheets, "34 sur 42, 2 feuilles", the preview showing the first; printing always starts at the first label. **Recommended** for AL.
    - B. Also "Commencer à l'étiquette n", to finish a sheet already started.
    CPT-26.11, CPT-26.12. Mockup missing (M8).

32. **"Ajouter une recette" on a sheet of labels.**
    - A. A popover searching every recipe of the station, those already on the sheet left out. **Recommended**.
    - B. Only the recipes sold on a channel.
    CPT-26.11, CPT-26.12. Mockup missing (M6).

33. **The poster.**
    - A. The tab's recipe alone, one page, as drawn. **Recommended**.
    - B. Several recipes added as on the labels, one page each.
    - C. Also one table of every recipe, as the notice of the tea room.
    CPT-26.10.

34. **The colour of the poster by default.** `AL-imprimer-affiche` draws "Noir et blanc" chosen.
    - A. "Noir et blanc" by default, as drawn. **Recommended**.
    - B. "Couleur" by default.
    CPT-26.10.

35. **Printing from the sheet.** The mockups choose the printer and the copies in Comptoir's own sheet; the decision of 2026-12-04 says "through the system's print sheet or saved".
    - A. As drawn: "Imprimer" prints the PDF on the printer chosen with its copies, without the system's sheet (PDFKit, from macOS 10.7), amending the wording of 2026-12-04; "Enregistrer en PDF" saves it. **Recommended**.
    - B. "Imprimer" opens the system's print sheet on the PDF; "Imprimante" and "Copies" leave the sheet.
    CPT-26.20, CPT-26.10 to CPT-26.13, CPT-26.21.

36. **"Matériel" on the printed sheet and dossier.** The page "Impression" draws the tools; no recipe holds them.
    - A. Left out in AL. **Recommended**.
    - B. The recipe gains its tools, a field and a mockup to draw.
    CPT-26.13, CPT-26.21.

## Missing mockups

Screens and states no mockup draws, with the ticket that needs each. Recommended: M1, M2 and M7 drawn and validated before their tickets start, as the logo's row was in M4; the others built as their neighbours and logged in [`gaps.md`](gaps.md).

**Drawn on 2026-12-23, validated by Bram on 2026-12-24** ("Ok très bien"), with the thirteen calls made while drawing them ([`../../decisions.md`](../../decisions.md), "The missing mockups of AL"). The thirteen are 27 screens of the array `SCREENS_AL` in `docs/design/prune-a/build/screens-al.mjs`, each with a note in its source saying what it shows and which ticket uses it; the canvas is not republished. Their captures are in `assets/26.N/` and linked from each ticket under "Missing mockups". M7 is drawn as artboards of the canvas, each label enlarged and at its size, not yet as pages of the page "Impression".

- **M1.** The field of the weight of a piece after baking in the yield's form, and the narrow column and the tab before it is typed (CPT-26.23, CPT-26.7, CPT-26.9; question 13).
- **M2.** "Nom sur l'étiquette" with its marks and its list, and the source of "D'après", in the sheet "Modifier" (CPT-26.4; questions 4, 5, 6).
- **M3.** The inspector of an article not typed, and of an article typed "aucun" (CPT-26.3).
- **M4.** A recipe's traces on the screens and on paper (CPT-26.7, CPT-26.9 to CPT-26.12; question 10).
- **M5.** The narrow column of the technical sheet for a recipe incomplete, and for one with no allergen (CPT-26.7).
- **M6.** "Ajouter une recette" on a sheet of labels (CPT-26.11, CPT-26.12; question 32).
- **M7.** The window label and the product label at their size, as pages of the page "Impression", with the energy in kJ and kcal and "dont acides gras saturés" (CPT-26.11, CPT-26.12; questions 25, 27).
- **M8.** A sheet of labels beyond one page, and a recipe whose product label does not fit (CPT-26.11, CPT-26.12; questions 30, 31).
- **M9.** The tab Étiquette of a recipe complete (no "Incomplet") and of a base whose yield is a weight (CPT-26.9; question 15).
- **M10.** The lines of Activité for a change of an article's allergens, traces, values or name on the label (CPT-26.17).
- **M11.** The articles table with both its prices and its allergens (CPT-26.3; question 7).
- **M12.** How "Imprimer" of the technical sheet chooses its printer and its layout, "Fiche technique" or "Dossier" (CPT-26.13, CPT-26.21).
- **M13.** A recipe marked without nutrition values, on its tab and its labels (CPT-26.9; question 16).
