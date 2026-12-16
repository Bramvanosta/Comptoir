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
- Followed: Draw them in CPT-14.4, which owns the pop-up, the tiles and "À regarder" on the preferences of this ticket; done in CPT-14.4: the list has the pop-up, the subtitle on the channel, "À regarder" and the tiles of the core on the channel and the labour of the station (evidence/14.4.md).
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
- Followed: Draw the subtitle and the channel cards in CPT-14.7, which owns them. Closed by CPT-14.7: the toolbar says "vendue sur 3 canaux" or "coût incomplet" after the batch, and "Par canal" stands between the components and the steps (evidence/14.7/recipe-channels-default-light-1280.png, recipe-channels-without-labour-light-1280.png, recipe-channels-incomplete-light-1280.png).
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

## CPT-14.7, the channels on the page of a recipe

### G-14.7-1
- Ticket: CPT-14.7
- Gap: Each channel has the badge of the mockup (Salon de thé a copper cup, Commande a blue bag, Marché a green stall, Événement a lavender calendar), but a channel has no icon of its own in this version: the badge is that of its place in the order the channels were created, the four of the mockup in turn.
- Followed: The badges by the order of creation, which never changes since a channel is never deleted (Q-1105); an icon chosen for each channel, as for a recipe, is a question for Bram.
- Mockup: assets/14.7/mockup-recipe-editing-channels-light-1280.png
- Built: evidence/14.7/recipe-channels-default-light-1280.png

### G-14.7-2
- Ticket: CPT-14.7
- Gap: In the sheet, the line "Emballage" says "0,28 € la pièce" under it, where the mockup writes "0,28 € la boîte".
- Followed: The unit price of the article as the core writes it for every packaging (`list_packaging_choices`, CPT-13.11), in the unit the article is bought in; the core never names the packaging by its kind.
- Mockup: assets/14.7/mockup-recipe-editing-give-a-price-light-1280.png
- Built: evidence/14.7/recipe-channels-give-a-price-light-1280.png

### G-14.7-3
- Ticket: CPT-14.7
- Gap: The toolbar keeps the chip of the category and says the batch without the category ("12 pièces par fournée, vendue sur 3 canaux"), where the mockups write "Tartes et flans, 12 pièces par fournée, vendue sur 3 canaux" and draw no chip.
- Followed: The chip of CPT-25.18, as G-14.8-2; what the core says of the channels follows the batch.
- Mockup: assets/14.7/mockup-recipe-editing-channels-light-1280.png
- Built: evidence/14.7/recipe-channels-default-light-1280.png

### G-14.7-4
- Ticket: CPT-14.7
- Gap: In the screenshots of the sheet and of the incomplete cost, "Par canal" stands 14 points higher than in the mockups, and the components above it are a little taller than drawn.
- Followed: The content scrolled so that no field of the components is cut under the toolbar, which the accessibility rules of the stage refuse (a target smaller than 24 points); the rows of the components are those of CPT-25.17.
- Mockup: assets/14.7/mockup-recipe-editing-incomplete-channels-light-1280.png
- Built: evidence/14.7/recipe-channels-incomplete-light-1280.png

### G-14.7-5
- Ticket: CPT-14.7
- Gap: With labour left out, the card of Salon de thé says 72,2 % and "À l'objectif de 40 % dès 3,20 € TTC.", and that of Commande 61,2 % and 3,29 €, where the mockup writes 72,3 % and 3,19 €, 61,3 % and 3,28 €.
- Followed: The figures of the core, computed on exact amounts, where the mockup computes on rounded ones (as the margin of 2,79 € the ticket names).
- Mockup: assets/14.7/mockup-recipe-editing-without-labour-light-1280.png
- Built: evidence/14.7/recipe-channels-without-labour-light-1280.png

## CPT-14.4, the signals on the home screen

### G-14.4-1
- Ticket: CPT-14.4
- Gap: The mockups draw seventeen recipes with their own figures; the example data has ten, so the counts differ ("10 recettes", "Tartes et flans 2"), the flan, the cookie and the financier say "Pas vendue ici" on Salon de thé where the mockup gives them a rate and a bar, the entremets costs 16,65 € where the mockup writes 21,40 €, and each category lists its cards in the order of their names (the flan before the tart), where the mockups set them by hand.
- Followed: The example data and the figures the core computes on it, as the ticket says, and the order of the names of CPT-25.16; the tart, the entremets, a base and the frame are the ones compared.
- Mockup: assets/14.4/mockup-recipes-list-tea-room-light-1280.png
- Built: evidence/14.4/recipes-list-margins-light-1280.png

### G-14.4-2
- Ticket: CPT-14.4
- Gap: On Salon de thé the toolbar has "Main d'oeuvre" and its separator after the pop-up, and the subtitle ends with "sur Salon de thé", where the mockup `Recettes` draws neither and writes "17 recettes, 2 à regarder".
- Followed: The scope of the ticket and the mockup `Recettes-marge-marche`, which draw the button and the subtitle on the channel: the toolbar is the same on every channel.
- Mockup: assets/14.4/mockup-recipes-list-tea-room-light-1280.png
- Built: evidence/14.4/recipes-list-margins-light-1280.png

### G-14.4-3
- Ticket: CPT-14.4
- Gap: The flan and the entremets read their cost "/ pièce", where the mockups write "/ part" and "/ entremets".
- Followed: The unit of the cost as the core writes it for a yield in pieces, the question of the noun in the singular being open (questions.md, "/ part").
- Mockup: assets/14.4/mockup-recipes-list-market-light-1280.png
- Built: evidence/14.4/recipes-list-market-light-1280.png

### G-14.4-4
- Ticket: CPT-14.4
- Gap: The foot of the incomplete entremets says "Au moins : Purée de framboise, aucune offre", where the mockups write "Au moins : la purée de framboise n'a pas de prix".
- Followed: The sentence the core writes of what the cost misses first, its name and why, as the panel of the recipe says it (CPT-14.3, G-rc5-2, G-rc5-8).
- Mockup: assets/14.4/mockup-recipes-list-market-light-1280.png
- Built: evidence/14.4/recipes-list-market-light-1280.png

### G-14.4-5
- Ticket: CPT-14.4
- Gap: The callout without a channel writes a narrow space before its colon ("vente : les marges"), where the mockup draws a word space.
- Followed: The typography of the other texts of the catalogue, a narrow no-break space before a colon.
- Mockup: assets/14.4/mockup-recipes-list-no-channel-light-1280.png
- Built: evidence/14.4/recipes-list-no-channel-light-1280.png

## CPT-14.13, a component on demand, out of the cost

### G-14.13-1
- Ticket: CPT-14.13
- Gap: The toolbar keeps the chip of the category and "Main d'oeuvre" after the mode switch, and its subtitle says "1 tasse par fournée, vendue sur 2 canaux", where the mockup draws neither and writes "Boissons, 1 tasse par fournée, vendue sur 2 canaux".
- Followed: The toolbar of every recipe, as G-14.7-3 and G-14.8-2: the chip of CPT-25.18 and the button of CPT-14.8.
- Mockup: assets/14.13/mockup-cup-editing-default-light-1280.png
- Built: evidence/14.13/cup-editing-on-demand-light-1280.png

### G-14.13-2
- Ticket: CPT-14.13
- Gap: The milk reads "20 ml" in its stepper, where the mockup writes "2 cl".
- Followed: The quantity in the unit it was typed in, as the core writes it: the core has no centilitre (millilitre and litre for a volume), and adding one is a question for Bram.
- Mockup: assets/14.13/mockup-cup-editing-default-light-1280.png
- Built: evidence/14.13/cup-editing-on-demand-light-1280.png

### G-14.13-3
- Ticket: CPT-14.13
- Gap: The sugar's note "1 morceau" follows its name ("Sucre semoule, 1 morceau"), where the mockup writes it after its type ("Ingrédient, 1 morceau").
- Followed: The note in place after the name, as every row of the components (CPT-07.6, CPT-25.17), where it is edited.
- Mockup: assets/14.13/mockup-cup-editing-default-light-1280.png
- Built: evidence/14.13/cup-editing-on-demand-light-1280.png

### G-14.13-4
- Ticket: CPT-14.13
- Gap: The tea says "Revendu tel quel" under its name, where the mockup writes "Article revendu tel quel".
- Followed: The label of the type of an article, the same on every screen (Articles, the page of an article, the rows of a recipe).
- Mockup: assets/14.13/mockup-cup-editing-default-light-1280.png
- Built: evidence/14.13/cup-editing-on-demand-light-1280.png

### G-14.13-5
- Ticket: CPT-14.13
- Gap: The cost reads "0,66 € par pièce", "Par pièce", "0,33 € la fournée" under Travail and "0,66 € la fournée de 1 pièce, avant les coûts de chaque canal.", where the mockup writes "par tasse", "Par tasse", "0,33 € la tasse" and "Avant les coûts de chaque canal.".
- Followed: The cost per unit with "pièce" and the batch as the core writes them for every recipe in pieces; the noun of a piece in a cost is the open question of G-14.3-3 and G-14.4-3.
- Mockup: assets/14.13/mockup-cup-editing-default-light-1280.png
- Built: evidence/14.13/cup-editing-on-demand-light-1280.png

### G-14.13-6
- Ticket: CPT-14.13
- Gap: The details of the parts are those of every recipe: Matière "0,16 € la fournée, au prix des offres retenues", Main d'oeuvre "1 min de travail à 20,00 € de l'heure", Énergie "Bouilloire" and Part de l'atelier "1 min à 9,00 € de l'heure, le coût de l'atelier", where the mockup writes "4 g de feuilles à 38,00 € le kg", "1 min à 20,00 € de l'heure", "bouilloire, 2 kW" and "1 min à 9,00 € de l'heure".
- Followed: The sentences of the core of CPT-14.3, the same for a cup as for a tart, and the names of the appliances as typed (G-14.3-2).
- Mockup: assets/14.13/mockup-cup-editing-default-light-1280.png
- Built: evidence/14.13/cup-editing-on-demand-light-1280.png

### G-14.13-7
- Ticket: CPT-14.13
- Gap: Les temps says "Repos" and "non compté" for the 3 minutes in the teapot, where the mockup writes "Infusion" and "non comptée".
- Followed: The resting time of a step as the core names it for every recipe; a step has no kind of rest to name an infusion.
- Mockup: assets/14.13/mockup-cup-editing-default-light-1280.png
- Built: evidence/14.13/cup-editing-on-demand-light-1280.png

### G-14.13-8
- Ticket: CPT-14.13
- Gap: Par canal shows Commande, not sold, beside Salon de thé, Marché after it (out of the screenshot), and the Salon de thé card ends on "À l'objectif de 40 % dès 1,21 € TTC." and Marché's on "dès 1,58 € TTC", where the mockup draws Salon de thé and Marché side by side, "La tasse est dans les charges fixes." and "dès 1,57 €".
- Followed: The cards of CPT-14.7: every channel of the fictional venue in the order they were created, those where the cup is not sold included, and the notes the core writes on exact amounts, as G-14.7-5.
- Mockup: assets/14.13/mockup-cup-editing-default-light-1280.png
- Built: evidence/14.13/cup-editing-on-demand-light-1280.png

### G-14.13-9
- Ticket: CPT-14.13
- Gap: The frame: the sidebar has no footer "Assistant exemple connecté" and no count on Activité, the names of the components are underlined as links, and the rows are a little taller than drawn.
- Followed: The frame and the rows of every screen (CPT-25.17, G-14.7-4); the footer of the assistant and the count of Activité are not those of this ticket.
- Mockup: assets/14.13/mockup-cup-editing-default-light-1280.png
- Built: evidence/14.13/cup-editing-on-demand-light-1280.png

## CPT-14.14, the drinks

### G-14.14-1
- Ticket: CPT-14.14
- Gap: The cards and the lines of the table come as Café crème, Chocolat chaud, Matcha latte, Thé vert sencha, where the mockup draws the tea first, then the coffee, the chocolate and the matcha.
- Followed: The order of the names of every section of the list (CPT-25.16, G-14.4-1), the table in the order of the cards, as AC2 asks.
- Mockup: assets/14.14/mockup-drinks-list-light-1280.png
- Built: evidence/14.14/drinks-list-light-1280.png

### G-14.14-2
- Ticket: CPT-14.14
- Gap: Each card reads its cost "/ pièce", where the mockup writes "/ tasse".
- Followed: The unit of the cost as the core writes it for every yield in pieces; the noun of a piece in a cost is the open question of G-14.4-3 and G-14.13-5.
- Mockup: assets/14.14/mockup-drinks-list-light-1280.png
- Built: evidence/14.14/drinks-list-light-1280.png

### G-14.14-3
- Ticket: CPT-14.14
- Gap: What is in a cup says the components by the names of their articles and in the unit typed ("4 g de thé vert en vrac, 5 g de sucre semoule", "120 ml de lait entier"), where the mockup writes "4 g de feuilles, 1 sucre", "12 cl de lait".
- Followed: The core writes the line from the components of the recipe, as they are named and typed, so that it follows any change; the core has no centilitre (G-14.13-2) and the note "1 morceau" stays a note of the line.
- Mockup: assets/14.14/mockup-drinks-list-light-1280.png
- Built: evidence/14.14/drinks-list-light-1280.png

### G-14.14-4
- Ticket: CPT-14.14
- Gap: The coffee reads "1 min" of work, 0,85 € and 73,4 %, where the mockup writes "1 min 30", 1,09 € and 65,7 %.
- Followed: A step takes whole minutes; with one minute the core computes 0,85 € and 73,4 % on the coffee of the example data, its material 0,32 € as drawn. A time in seconds or the coffee given two minutes is for Bram.
- Mockup: assets/14.14/mockup-drinks-list-light-1280.png
- Built: evidence/14.14/drinks-list-light-1280.png

### G-14.14-5
- Ticket: CPT-14.14
- Gap: The toolbar has "Main d'oeuvre" and its separator after the pop-up, where the mockup draws neither.
- Followed: The toolbar of the list on every channel and every category (G-14.4-2).
- Mockup: assets/14.14/mockup-drinks-list-light-1280.png
- Built: evidence/14.14/drinks-list-light-1280.png

### G-14.14-6
- Ticket: CPT-14.14
- Gap: The sidebar counts 2, 2, 1, 1, 4 and 4 recipes and has no footer "Assistant exemple connecté" and no count on Activité, where the mockup counts 4, 4, 3, 2, 4 and 4 with the footer and a count of 1.
- Followed: The counts of the core on the example data (G-14.4-1) and the frame of every screen (G-14.13-9).
- Mockup: assets/14.14/mockup-drinks-list-light-1280.png
- Built: evidence/14.14/drinks-list-light-1280.png

### G-14.14-7
- Ticket: CPT-14.14
- Gap: On the tea's page the card of Marché says the gobelet as "Emballage 0,12 €", where the mockup writes "Gobelet à emporter 0,12 €".
- Followed: The lines of every channel card of CPT-14.7, whose mockup writes "Emballage"; the name of the packaging is in the sheet of the sale.
- Mockup: assets/14.14/mockup-cup-editing-default-light-1280.png
- Built: evidence/14.14/cup-editing-light-1280.png

### G-14.14-8
- Ticket: CPT-14.14
- Gap: The rest of the tea's page differs as in CPT-14.13: the chip and "Main d'oeuvre" in the toolbar, "20 ml", the note after the name, "Revendu tel quel", "par pièce", "Repos", Commande beside Salon de thé, Marché under them, and the notes "dès 1,21 € TTC" and "dès 1,58 € TTC".
- Followed: The page of every recipe, as G-14.13-1 to G-14.13-9 follow it; the cup of the example data is the cup of CPT-14.13.
- Mockup: assets/14.14/mockup-cup-editing-default-light-1280.png
- Built: evidence/14.14/cup-editing-light-1280.png

### G-14.14-9
- Ticket: CPT-14.14
- Gap: The prices of the coffee, the chocolate and the matcha on Marché (3,00 €, 3,80 € and 4,50 €) are not drawn by any mockup.
- Followed: Fictional prices of the example data, below those of Salon de thé as the tea's are, each with the gobelet and at 10 %.
- Mockup: assets/14.14/mockup-drinks-list-light-1280.png
- Built: evidence/14.14/drinks-list-light-1280.png

## CPT-14.10, the journeys of the full cost

### G-14.10-1
- Ticket: CPT-14.10
- Gap: On the example data the venue has no name: the sidebar shows no "Pâtisserie exemple" under "Comptoir" on every screen the journeys cross, and the field "Nom" of Établissement shows its placeholder "Le nom de ton établissement", where the mockups write "Pâtisserie exemple" in both.
- Followed: The venue as the journeys' shell makes it: the loader of the example data writes the settings of the venue but not the set's name, which a ticket of the example data would add (the question of the report of CPT-14.10).
- Mockup: assets/14.10/mockup-profitability-venue-light-1280.png
- Built: evidence/14.10/profitability-venue-journey-light-1280.png

### G-14.10-2
- Ticket: CPT-14.10
- Gap: In the journeys' screenshots the narrow space that groups the thousands is drawn almost without width: "1035 € de charges fixes par mois", "1035 € par mois", "1140,00 € par an", where the mockup writes "1 035 €" and "1 140,00 €"; the screenshots of the container draw it.
- Followed: The core's narrow no-break space, as French writes the thousands; the journeys run in Chromium on macOS, whose system font draws that space narrower than the container's font. The app, in WebKit, is looked at when the milestone is accepted.
- Mockup: assets/14.10/mockup-profitability-venue-light-1280.png
- Built: evidence/14.10/profitability-venue-journey-light-1280.png

### G-14.10-3
- Ticket: CPT-14.10
- Gap: On the example data Établissement says "au 30 nov. 2026" beside "Coût horaire de l'atelier", 21,00 € and three lines in the history once the rate is changed, and "5" beside Appareils, where the mockup, on 1 December, writes "au 1er déc. 2026", 20,00 € with two lines, and "4".
- Followed: The set's today, the rate the journey sets as AC2 asks, and the kettle the drinks added to the appliances (CPT-14.14).
- Mockup: assets/14.10/mockup-profitability-venue-light-1280.png
- Built: evidence/14.10/profitability-venue-journey-light-1280.png

### G-14.10-4
- Ticket: CPT-14.10
- Gap: In the journeys' screenshots the subtitle of Recettes is cut with an ellipsis, "15 recettes, 2 à regarder sur Salon de …", where the mockup writes "17 recettes, 2 à regarder" in full; the screenshots of the container, in a narrower font, show it whole.
- Followed: The ellipsis of Prune A's toolbar on a title too long for its place; the subtitle ending on the channel is G-14.4-2, and the mockup's shorter subtitle, if Bram takes it there, fits.
- Mockup: assets/14.4/mockup-recipes-list-tea-room-light-1280.png
- Built: evidence/14.10/recipes-list-margins-journey-light-1280.png

### G-14.10-5
- Ticket: CPT-14.10
- Gap: The components of the tart of the example data read "Recette, Bases" under the bases, "Beurre doux 82 %, pour les moules" and "Ingrédient,   60 % de perte" with a wide space after the comma, where the mockup writes "Recette, base", "Beurre doux, pour les moules" and "Ingrédient, 60 % de perte"; its labour reads 2,10 €, its cost 3,84 € and "14,00 € la fournée" under Travail, where the mockup, before the change of the rate, writes 2,00 €, 3,74 € and 13,33 €.
- Followed: The name of the category and of the article of the example data, the line of the component as CPT-25.17 draws it, and the rate of 21,00 € AC2 sets.
- Mockup: assets/14.10/mockup-recipe-editing-default-light-1280.png
- Built: evidence/14.10/recipe-editing-journey-rate-changed-light-1280.png

## Acceptance of 0.2.0-rc.1

### G-rc1-1
- Ticket: Recette M2 2, the selling price on the tile, the bar told on hover
- Gap: The tile of a recipe sold says "Vendue 6,90 € TTC" under its cost, and its bar, hovered, says the price, the channel, the full cost, the margin, the rate, the target and where the rate stands; the tiles of the mockups have neither.
- Followed: A deliberate change decided by Bram at the acceptance of 0.2.0-rc.1 (decisions.md, "The selling price on the tile, the bar told on hover"): the rate alone did not say the price it comes from.
- Mockup: assets/14.4/mockup-recipes-list-tea-room-light-1280.png
- Built: evidence/rc1/recipes-list-selling-price-light-1280.png

### G-rc1-2
- Ticket: Recette M2 4, the total weight of the ingredients beside Composants
- Gap: The heading of the components says "Poids total 1,24 kg" at the end of its line, after the count of the components; the mockups of the page of a recipe have nothing there.
- Followed: A deliberate change decided by Bram at the acceptance of 0.2.0-rc.1 (decisions.md, "The total weight of the ingredients of a recipe"): the page said how many components a recipe holds, not what they weigh.
- Mockup: assets/14.10/mockup-recipe-editing-default-light-1280.png
- Built: evidence/rc1/recipe-editing-ingredients-weight-light-1280.png

## Acceptance of 0.2.0-rc.2

### G-rc2-1
- Ticket: Recette M2, the parts a cost counts, chosen in Réglages
- Gap: Réglages, pane Général, holds a group "Ce que comptent les coûts": a line "Matière" always counted, then three switches, "Main d'oeuvre", "Énergie" and "Part de l'atelier", each with its line; the mockup of the pane has none of them, and the switch "Compter la main d'oeuvre" of 0.2.0-rc.1 is gone.
- Followed: A deliberate change decided by Bram at the acceptance of 0.2.0-rc.2 (decisions.md, "The parts a cost counts, chosen in Réglages"); the rows follow the switches of Réglages.
- Mockup: ../25-interface-on-prune-a/assets/25.28/mockup-settings-general-light-1280.png
- Built: evidence/rc2/settings-general-counted-parts-light-1280.png

### G-rc2-2
- Ticket: Recette M2, the parts a cost counts, chosen in Réglages
- Gap: With the energy and the share of the workshop left out, the full cost of the tart reads 2,80 € a piece with nothing beside its title nor beside Par canal, its breakdown lists the material and labour alone above the total, and under it a button "2 parties hors du coût", closed, opens the lines of the energy and of the workshop struck through and said "hors du coût"; "Les temps" says "hors du coût" under the oven. The mockups draw labour alone left out (Recette-sans-main-oeuvre), its line struck through among the others and "sans main d'oeuvre" beside the title.
- Followed: A deliberate change decided by Bram at the acceptance of 0.2.0-rc.2 (decisions.md, "The parts a cost counts, chosen in Réglages"): no subtitle says what is left out, and the parts left out are gathered under the total, closed until asked.
- Mockup: assets/14.3/mockup-recipe-editing-without-labour-light-1280.png
- Built: evidence/rc2/recipe-editing-energy-and-workshop-left-out-light-1280.png, evidence/rc2/recipe-editing-parts-left-out-open-light-1280.png
