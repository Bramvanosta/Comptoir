# The gaps of milestone M2 with its mockups

Every gap between a screen of milestone M2 and its Prune A mockup that a ticket could not or should
not close. Each follows Claude's recommendation for now, and Bram reviews them all at the acceptance
of the milestone, where he may reverse any ([`../../decisions.md`](../../decisions.md), "The gaps of
the redesign follow the recommendation"). Each entry names the mockup and the screenshot of what was
built, both under this folder, which the page of the gaps shows side by side.

Format of an entry, read by the script that draws the page: a heading `### G-<ticket>-<n>`, then
the lines `- Ticket:`, `- Gap:`, `- Followed:`, `- Mockup:` and `- Built:`.

## CPT-14.8, the labour switch and the channel remembered on the station

### G-14.8-1
- Ticket: CPT-14.8
- Gap: The list of recipes has "Main d'oeuvre" pressed, as drawn, but not the pop-up "Marge sur Marché" before it, the subtitle on the channel ("17 recettes, 2 à regarder sur Marché"), the group "À regarder", the margin rates, the bars and "Pas vendue ici": it is still the list of M1, its material costs and "À compléter".
- Followed: Draw them in CPT-14.4, which owns the pop-up, the tiles and "À regarder" on the preferences of this ticket.
- Mockup: assets/14.8/mockup-recipes-list-labour-on-light-1280.png
- Built: evidence/14.8/recipes-list-labour-on-light-1280.png

### G-14.8-2
- Ticket: CPT-14.8
- Gap: The recipe in Édition has "Main d'oeuvre" not pressed after the mode switch and a separator, as drawn, but keeps the chip of its category in the toolbar and the page of M1: no "vendue sur 3 canaux", no "Par canal", and "Coût matière" where the mockup draws "Coût de revient complet, sans main d'oeuvre" with its four parts, labour struck through.
- Followed: Keep the chip (CPT-25.18); draw the full cost in CPT-14.3 and the channel cards and the subtitle in CPT-14.7, each on the labour this ticket keeps.
- Mockup: assets/14.8/mockup-recipe-editing-labour-off-light-1280.png
- Built: evidence/14.8/recipe-editing-labour-off-light-1280.png

## CPT-14.3, the cost panel on the page of a recipe

### G-14.3-1
- Ticket: CPT-14.3
- Gap: The toolbar's subtitle ends on the batch ("12 pièces par fournée"), where the mockups add "vendue sur 3 canaux" or "coût incomplet", and there is no "Par canal" under the components, so the screenshots without labour and with a setting missing show the components where the mockups are scrolled to the channel cards.
- Followed: Draw the subtitle and the channel cards in CPT-14.7, which owns them.
- Mockup: assets/14.3/mockup-recipe-editing-without-labour-light-1280.png
- Built: evidence/14.3/recipe-editing-without-labour-light-1280.png

### G-14.3-2
- Ticket: CPT-14.3
- Gap: The line "Énergie" names the appliances as they are typed ("Four ventilé, Plaque à induction et Batteur mélangeur"), where the mockup writes them in small letters and shortens the mixer ("four ventilé, plaque à induction et batteur").
- Followed: The names as the venue typed them, the call of CPT-14.12; the core never rewrites a name.
- Mockup: assets/14.3/mockup-recipe-editing-default-light-1280.png
- Built: evidence/14.3/recipe-editing-full-cost-light-1280.png

### G-14.3-3
- Ticket: CPT-14.3
- Gap: The entremets says its cost "Au moins 16,65 € par pièce" and its total "Au moins, par pièce", where the mockup writes "par entremets"; the mockup's figures (21,40 €, 14,10 € of material, "30 min de travail à 20,00 € de l'heure, par entremets") are not those of the ticket's acceptance criteria, which the screenshot follows.
- Followed: The core writes the cost per unit with "pièce", as every cost of M1 does; the noun of a piece in a cost is a question for Bram (the report of CPT-14.3). The figures are those of AC3.
- Mockup: assets/14.3/mockup-recipe-editing-unknown-appliance-light-1280.png
- Built: evidence/14.3/recipe-editing-unknown-appliance-light-1280.png

### G-14.3-4
- Ticket: CPT-14.3
- Gap: "Matière connue" says "sans purée de framboise", where the mockup writes "sans la purée de framboise".
- Followed: The core joins the names of the articles it misses without an article, which it cannot know for any name typed.
- Mockup: assets/14.3/mockup-recipe-editing-unknown-appliance-light-1280.png
- Built: evidence/14.3/recipe-editing-unknown-appliance-light-1280.png

### G-14.3-5
- Ticket: CPT-14.3
- Gap: In "Ce qui est déjà compté" of the entremets each part has its swatch, the material and the energy, incomplete, in the colour of a warning; the mockup of the entremets draws the parts without swatches.
- Followed: The swatches of the mockup with a setting missing (Recette-reglage-manquant), which draws them, so that both incomplete costs read alike.
- Mockup: assets/14.3/mockup-recipe-editing-unknown-appliance-light-1280.png
- Built: evidence/14.3/recipe-editing-unknown-appliance-light-1280.png

### G-14.3-6
- Ticket: CPT-14.3
- Gap: The screenshot of the entremets shows the panel beside the components of the tart, and "Les temps" says "Appareil inconnu, non compté, 35 min", which the mockup, cut before "Les temps", does not draw; its steps with the inline warning of "Four à sole" are those of CPT-11.
- Followed: The panel is what this ticket draws; the stage answers its own recipe. The line of the unknown appliance is written by the core as every line of "Les temps".
- Mockup: assets/14.3/mockup-recipe-editing-unknown-appliance-light-1280.png
- Built: evidence/14.3/recipe-editing-unknown-appliance-light-1280.png

### G-14.3-7
- Ticket: CPT-14.3
- Gap: An offer chosen without a price (G-rc5-2): the mockup of rc.5 draws "Incomplet" as the figure, a sentence, a callout titled "Citron vert, offre sans prix" with what to do, and "Matière" valued "manque"; the panel built is the incomplete cost of M2: the callout "Au moins 3,71 € par pièce" with "L'offre choisie n'a pas de prix : le coût ne prend jamais une autre offre à sa place.", the line "Citron vert, offre sans prix" with "Donner un prix", then "Ce qui est déjà compté" with "Matière connue, sans citron vert, 2 offres choisies sur la recette".
- Followed: One design for every incomplete cost, that of the mockups of M2 (Recette-reglage-manquant, Recette-etape-inconnu), which are later than those of rc.5.
- Mockup: assets/14.3/mockup-recipe-editing-offer-without-price-light-1280.png
- Built: evidence/14.3/recipe-editing-offer-without-price-light-1280.png

### G-14.3-8
- Ticket: CPT-14.3
- Gap: A variant asked without an offer (G-rc5-8): as G-14.3-7, the mockup of rc.5 draws "Incomplet" and a callout titled "Chocolat noir 50 %, aucune offre", and "Matière" says "au prix des offres retenues, des variantes et des offres demandées"; the panel built says the cause as a line, "Chocolat noir 50 %, aucune offre", and "Matière connue, sans chocolat noir, 1 variante demandée sur la recette".
- Followed: The incomplete cost of M2, as G-14.3-7; the words of the material count what the recipe asks, as Bram asked on 2026-12-05.
- Mockup: assets/14.3/mockup-recipe-editing-variant-without-offer-light-1280.png
- Built: evidence/14.3/recipe-editing-variant-without-offer-light-1280.png
