# The gaps of the redesign with its mockups

Every gap between a screen of milestone UI and its Prune A mockup that a ticket could not or should
not close. Decided by Bram on 2026-12-04: each gap follows Claude's recommendation for now, and
Bram reviews them all at the acceptance of the milestone, where he may reverse any
([`../../decisions.md`](../../decisions.md), "The gaps of the redesign follow the recommendation").
Each entry names the mockup and the screenshot of what was built, both under this folder, which the
page of the gaps shows side by side.

Format of an entry, read by the script that draws the page: a heading `### G-<ticket>-<n>`, then
the lines `- Ticket:`, `- Gap:`, `- Followed:`, `- Mockup:` and `- Built:`.

## CPT-25.19, the technical sheet

### G-25.19-1
- Ticket: CPT-25.19
- Gap: The mockup draws a "…" menu after "Imprimer"; it is not on the sheet, since its "Supprimer la recette" would change the recipe from the sheet (CPT-07.7 AC2).
- Followed: Keep it off the sheet.
- Mockup: assets/25.19/mockup-recipe-sheet-default-light-1280.png
- Built: evidence/25.19/recipe-sheet-default-light-1280.png

### G-25.19-2
- Ticket: CPT-25.19
- Gap: An ingredient's badge is its type's green wheat, where the mockup draws the article's own icon (gold butter, green lemon): the sheet's answer from the core carries no icon.
- Followed: Add the article's icon to the sheet's line in the core in a later ticket. Closed at the acceptance of 0.1.0-rc.5: the core gives the icon of the article on the sheet and on the page of a recipe.
- Mockup: assets/25.19/mockup-recipe-sheet-default-light-1280.png
- Built: evidence/25.19/recipe-sheet-default-light-1280.png

### G-25.19-3
- Ticket: CPT-25.19
- Gap: "Citron vert, zestes" says "Ingrédient" where the mockup says "Ingrédient, 60 % de perte": the sheet's answer carries no loss.
- Followed: Add the loss to the sheet's line in the core and show it as the mockup does.
- Mockup: assets/25.19/mockup-recipe-sheet-default-light-1280.png
- Built: evidence/25.19/recipe-sheet-default-light-1280.png

### G-25.19-4
- Ticket: CPT-25.19
- Gap: "Beurre doux, pour les moules" keeps its line's note, where the mockup writes "Beurre doux".
- Followed: Keep the note, an instruction for the kitchen.
- Mockup: assets/25.19/mockup-recipe-sheet-default-light-1280.png
- Built: evidence/25.19/recipe-sheet-default-light-1280.png

### G-25.19-5
- Ticket: CPT-25.19
- Gap: The totals of "Déroulé" say "25 min de Four ventilé", the appliance as the core names it, where the mockup says "25 min de four".
- Followed: Write the appliance's name in lower case: "25 min de four ventilé".
- Mockup: assets/25.19/mockup-recipe-sheet-default-light-1280.png
- Built: evidence/25.19/recipe-sheet-default-light-1280.png

### G-25.19-6
- Ticket: CPT-25.19
- Gap: The frame keeps its M1 gaps: no traffic lights or venue in the capture, no "À regarder" (M2), no Rentabilité, no pill on Activité, Réglages at the foot instead of the assistant's card.
- Followed: Leave them to their own tickets and milestones.
- Mockup: assets/25.19/mockup-recipe-sheet-default-light-1280.png
- Built: evidence/25.19/recipe-sheet-default-light-1280.png

## CPT-25.20, the articles and their inspector

### G-25.20-1
- Ticket: CPT-25.20
- Gap: The first article is selected when Achats opens, where the mockup selects Beurre, the second row.
- Followed: Select the first article.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

### G-25.20-2
- Ticket: CPT-25.20
- Gap: The rows follow the core's order (without a price first, then the names in French), not the mockup's.
- Followed: Keep the core's order.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

### G-25.20-3
- Ticket: CPT-25.20
- Gap: The line under the price says "plaque de 1 kg" where the mockup says "la plaque de 1 kg": the gender of a pack is not known.
- Followed: Without the article.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

### G-25.20-4
- Ticket: CPT-25.20
- Gap: Each offer keeps a bin, which the mockup does not draw.
- Followed: Move the deletion of an offer into a "…" with CPT-25.21.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

### G-25.20-5
- Ticket: CPT-25.20
- Gap: The deletion of the article stays at the foot of the inspector until the "…" of CPT-25.21.
- Followed: Keep it there until CPT-25.21, which moved it into the "…" (P-16).
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

### G-25.20-6
- Ticket: CPT-25.20
- Gap: The pill of the unit price M1 drew on each offer is gone; the figure shows the unit price of the offer kept, the chart the prices of its pack.
- Followed: Keep it gone.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

### G-25.20-7
- Ticket: CPT-25.20
- Gap: The tag "6 recettes" is hidden when no recipe uses the article, and "Sert dans" then says "Aucune recette ne l'utilise.", which no mockup draws.
- Followed: Keep it.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

### G-25.20-8
- Ticket: CPT-25.20
- Gap: A price of an earlier year shows its year ("depuis le 8 sept. 2025"); one of this year does not.
- Followed: Keep it.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

### G-25.20-9
- Ticket: CPT-25.20
- Gap: A price dated tomorrow is no longer drawn dashed on the chart; it is listed and said in a line.
- Followed: Give the chart a waiting style later.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

### G-25.20-10
- Ticket: CPT-25.20
- Gap: The lime's badge is gold, the catalogue's hue of the lemon, where the mockup draws it green.
- Followed: The catalogue's hue.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

### G-25.20-11
- Ticket: CPT-25.20
- Gap: The inspector of an article without an offer or a price is not mocked up; it says "Aucune offre pour l'instant." with "Ajouter une offre".
- Followed: Mock it up with CPT-25.21.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

### G-25.20-12
- Ticket: CPT-25.20
- Gap: The frame keeps its M1 gaps: no venue, no Rentabilité, no pill on Activité, no assistant's card.
- Followed: As in the earlier tickets.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

### G-25.20-13
- Ticket: CPT-25.20
- Gap: The sentence of the empty state wraps before "quel." in the container's font.
- Followed: Leave it.
- Mockup: assets/25.20/mockup-articles-list-empty-light-1280.png
- Built: evidence/25.20/articles-list-empty-light-1280.png

### G-25.20-14
- Ticket: CPT-25.20
- Gap: "Nouvel article" still opened the inline form of M1.
- Followed: Until the sheet of CPT-25.21, which replaced it.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

### G-25.20-16
- Ticket: CPT-25.20
- Gap: The pack, the price and the difference of an offer wrap rather than end in an ellipsis, the difference on its own line in euros for the reference quantity and in percent (`0,50 € de moins par kg (5,3 %)`), dearer in the tone of an alert, cheaper in the tone of a good outcome; the mockup cuts them on one line ("Carton de 10 kg, 5,3 % …"). Bram reversed the mockup at the acceptance of 0.1.0-rc.5: "garder le pourcentage et ajouter l'écart en euros".
- Followed: The difference whole on its own line; the core writes its amount (`OfferDifference.amount`, `per`).
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

### G-25.20-15
- Ticket: CPT-25.20
- Gap: The badge of the article stands on the top of its name, where the mockup centres it on the name and its tags; Bram found the mockup wrong at the acceptance of 0.1.0-rc.5.
- Followed: The badge on the top of the name.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/25.20/articles-list-default-light-1280.png

## CPT-25.21, the sheets and states of an article

### G-25.21-1
- Ticket: CPT-25.21
- Gap: The "…" menu of an article sits at the top right of the inspector's head; no mockup draws it.
- Followed: Keep it there.
- Mockup: assets/25.21/mockup-articles-list-deletion-refused-light-1280.png
- Built: evidence/25.21/articles-list-deletion-refused-light-1280.png

### G-25.21-2
- Ticket: CPT-25.21
- Gap: The popovers of the conversions and of a price point line up with their trigger, where the mockups draw them further inside the inspector.
- Followed: Line them up with their trigger.
- Mockup: assets/25.21/mockup-articles-list-conversions-light-1280.png
- Built: evidence/25.21/articles-list-conversions-light-1280.png

### G-25.21-3
- Ticket: CPT-25.21
- Gap: The mockup of an offer added leaves out "Prix de l'offre retenue"; it is kept, and the inspector scrolls to the form.
- Followed: Keep it.
- Mockup: assets/25.21/mockup-articles-list-offer-light-1280.png
- Built: evidence/25.21/articles-list-offer-light-1280.png

### G-25.21-4
- Ticket: CPT-25.21
- Gap: The mockup of a price refused leaves out "Offres" and "Sert dans" under the price; they are kept.
- Followed: Keep them.
- Mockup: assets/25.21/mockup-articles-list-price-refused-light-1280.png
- Built: evidence/25.21/articles-list-price-refused-light-1280.png

### G-25.21-5
- Ticket: CPT-25.21
- Gap: The first offer of a new article has three fields (Taille, Unité, Nom), where the mockup has one, "Conditionnement" ("pot de 1 kg"): the core takes them apart.
- Followed: Three fields now; the core may read "pot de 1 kg" later.
- Mockup: assets/25.21/mockup-articles-list-new-light-1280.png
- Built: evidence/25.21/articles-list-new-light-1280.png

### G-25.21-6
- Ticket: CPT-25.21
- Gap: "Se dose en" offers grams, pieces and litres alone, as drawn.
- Followed: Keep it.
- Mockup: assets/25.21/mockup-articles-list-new-light-1280.png
- Built: evidence/25.21/articles-list-new-light-1280.png

### G-25.21-7
- Ticket: CPT-25.21
- Gap: The list of suppliers in the new article's sheet has an option "Aucun", not drawn, so that the offer stays optional.
- Followed: Keep it.
- Mockup: assets/25.21/mockup-articles-list-new-light-1280.png
- Built: evidence/25.21/articles-list-new-light-1280.png

### G-25.21-8
- Ticket: CPT-25.21
- Gap: The units are short ("g", "kg"), as drawn, where the component adder names them whole ("Gramme").
- Followed: The short units here.
- Mockup: assets/25.21/mockup-articles-list-new-light-1280.png
- Built: evidence/25.21/articles-list-new-light-1280.png

### G-25.21-9
- Ticket: CPT-25.21
- Gap: An article only its offers use opens the same sheet, saying "Ses offres l'utilisent : supprime-les d'abord."; no mockup draws it.
- Followed: This copy.
- Mockup: assets/25.21/mockup-articles-list-deletion-refused-light-1280.png
- Built: evidence/25.21/articles-list-deletion-refused-light-1280.png

### G-25.21-10
- Ticket: CPT-25.21
- Gap: The focus ring is the components' black outline, where the mockups draw a halo of the accent; it was so before this ticket.
- Followed: Align the ring in packages/ui later. In a popover the ring is the blue of the system since the acceptance of 0.1.0-rc.5 (`decisions.md`, "Popovers on the material of the menu"); elsewhere it stays.
- Mockup: assets/25.21/mockup-articles-list-new-light-1280.png
- Built: evidence/25.21/articles-list-new-light-1280.png

### G-25.21-11
- Ticket: CPT-25.21
- Gap: The price point is drawn filled with a halo (the existing PriceChart), where the mockup draws a ring.
- Followed: Restyle PriceChart in a ticket of its own.
- Mockup: assets/25.21/mockup-articles-list-price-corrected-light-1280.png
- Built: evidence/25.21/articles-list-price-corrected-light-1280.png

### G-25.21-12
- Ticket: CPT-25.21
- Gap: The entry "Supprimer l'article" shows no ⌘⌫.
- Followed: No shortcut unless Bram wants it.
- Mockup: assets/25.21/mockup-articles-list-deletion-refused-light-1280.png
- Built: evidence/25.21/articles-list-deletion-refused-light-1280.png

### G-25.21-13
- Ticket: CPT-25.21
- Gap: "facultatif" is the placeholder of the weight field rather than a mark after its label.
- Followed: Keep the placeholder.
- Mockup: assets/25.21/mockup-articles-list-new-light-1280.png
- Built: evidence/25.21/articles-list-new-light-1280.png

## CPT-25.22, the suppliers and Activité

### G-25.22-1
- Ticket: CPT-25.22
- Gap: The mockup has a field "Chercher un fournisseur… ⌘F"; the core cannot search the suppliers.
- Followed: A search of the suppliers in the core, in a ticket of its own; the field left out until then.
- Mockup: assets/25.22/mockup-suppliers-list-default-light-1280.png
- Built: evidence/25.22/suppliers-list-default-light-1280.png

### G-25.22-2
- Ticket: CPT-25.22
- Gap: The mockup's inspector of a supplier draws bordered fields with "Enregistrer"; the name and the note are edited in place (redesign 2.3, "A value edited in place, as Prune A draws it").
- Followed: Edited in place.
- Mockup: assets/25.22/mockup-suppliers-list-default-light-1280.png
- Built: evidence/25.22/suppliers-list-default-light-1280.png

### G-25.22-3
- Ticket: CPT-25.22
- Gap: Deleting a supplier is not drawn; "Supprimer le fournisseur" sits where "Enregistrer" is drawn.
- Followed: Move it into a "…" of the inspector, as for an article.
- Mockup: assets/25.22/mockup-suppliers-list-default-light-1280.png
- Built: evidence/25.22/suppliers-list-default-light-1280.png

### G-25.22-4
- Ticket: CPT-25.22
- Gap: The mockup orders the suppliers by their number of offers; the core orders them by their names in French.
- Followed: By name.
- Mockup: assets/25.22/mockup-suppliers-list-default-light-1280.png
- Built: evidence/25.22/suppliers-list-default-light-1280.png

### G-25.22-5
- Ticket: CPT-25.22
- Gap: A note of two lines shows both in its row; the mockup draws notes of one line.
- Followed: Both lines.
- Mockup: assets/25.22/mockup-suppliers-list-default-light-1280.png
- Built: evidence/25.22/suppliers-list-default-light-1280.png

### G-25.22-6
- Ticket: CPT-25.22
- Gap: With "Nouveau fournisseur" open, the mockup draws the list full width without the inspector; the inspector stays beside it.
- Followed: Keep the inspector.
- Mockup: assets/25.22/mockup-suppliers-list-new-light-1280.png
- Built: evidence/25.22/suppliers-list-new-light-1280.png

### G-25.22-7
- Ticket: CPT-25.22
- Gap: An older day of Activité is headed "Hier" or "28 nov. 2026", as the core writes it, where the mockup says "Lundi 30 novembre".
- Followed: The core's wording.
- Mockup: assets/25.22/mockup-activity-list-default-light-1280.png
- Built: evidence/25.22/activity-list-default-light-1280.png

### G-25.22-8
- Ticket: CPT-25.22
- Gap: The chips of Activité follow the core's order, the latest to act first, not the mockup's.
- Followed: The core's order.
- Mockup: assets/25.22/mockup-activity-list-default-light-1280.png
- Built: evidence/25.22/activity-list-default-light-1280.png

## CPT-25.23, a recipe from a photo

### G-25.23-1
- Ticket: CPT-25.23
- Gap: The entry of the menu says "Depuis une photo…" where the mockup says "Depuis une photo ou un PDF…".
- Followed: Keep it until a PDF is read.
- Mockup: assets/25.23/mockup-recipes-list-new-menu-light-1280.png
- Built: evidence/25.23/recipes-list-new-recipe-menu-light-1280.png

### G-25.23-2
- Ticket: CPT-25.23
- Gap: "Depuis un texte collé…" is not in the menu: IA1 reads no pasted text.
- Followed: Leave it out until that feature exists.
- Mockup: assets/25.23/mockup-recipes-list-new-menu-light-1280.png
- Built: evidence/25.23/recipes-list-new-recipe-menu-light-1280.png

### G-25.23-3
- Ticket: CPT-25.23
- Gap: The menu is 220 wide, the context menu's least width, where the mockup draws it 264.
- Followed: 220.
- Mockup: assets/25.23/mockup-recipes-list-new-menu-light-1280.png
- Built: evidence/25.23/recipes-list-new-recipe-menu-light-1280.png

### G-25.23-4
- Ticket: CPT-25.23
- Gap: Each line of the draft keeps "Lu « … »" under its name, which the mockup does not draw.
- Followed: Keep it, so that the reading can be checked.
- Mockup: assets/25.23/mockup-recipe-photo-draft-light-1280.png
- Built: evidence/25.23/recipe-photo-draft-light-1280.png

### G-25.23-5
- Ticket: CPT-25.23
- Gap: The yield is three fields (Rendement, Unité, Nom d'une pièce), where the mockup has one, "Une fournée donne".
- Followed: Three fields, as in the sheet of a new recipe.
- Mockup: assets/25.23/mockup-recipe-photo-draft-light-1280.png
- Built: evidence/25.23/recipe-photo-draft-light-1280.png

### G-25.23-6
- Ticket: CPT-25.23
- Gap: The sheet is taller than the window and scrolls inside, its buttons under the edge at first.
- Followed: Accept the scroll.
- Mockup: assets/25.23/mockup-recipe-photo-draft-light-1280.png
- Built: evidence/25.23/recipe-photo-draft-light-1280.png

### G-25.23-7
- Ticket: CPT-25.23
- Gap: Each line ends with an ✕ that leaves it (the invoice line of Prune A), which the mockup does not draw.
- Followed: Keep it, part of the flow of CPT-24.9.
- Mockup: assets/25.23/mockup-recipe-photo-draft-light-1280.png
- Built: evidence/25.23/recipe-photo-draft-light-1280.png

### G-25.23-8
- Ticket: CPT-25.23
- Gap: "Changer de photo" sits beside the file's name, which the mockup does not draw.
- Followed: Keep it there.
- Mockup: assets/25.23/mockup-recipe-photo-draft-light-1280.png
- Built: evidence/25.23/recipe-photo-draft-light-1280.png

### G-25.23-9
- Ticket: CPT-25.23
- Gap: The photo is shown on the mockup's paper ground, turned by −0.6°, a real photo included.
- Followed: Keep the tilt, as drawn.
- Mockup: assets/25.23/mockup-recipe-photo-draft-light-1280.png
- Built: evidence/25.23/recipe-photo-draft-light-1280.png

### G-25.23-10
- Ticket: CPT-25.23
- Gap: "Graines de pavot" gets the amber wheat, the lexicon of icons having no word for "pavot" or "graines", where the mockup draws a slate nut.
- Followed: Add the words to the lexicon in CPT-25.24, done there: the nut answers to "graine" and "pavot".
- Mockup: assets/25.23/mockup-recipe-photo-draft-light-1280.png
- Built: evidence/25.23/recipe-photo-draft-light-1280.png

### G-25.23-11
- Ticket: CPT-25.23
- Gap: The mockup's wording wins over the ticket's "the texts are kept": "à créer" on a new ingredient, the two hints under the lines and the steps gone.
- Followed: The mockup's wording (P-21).
- Mockup: assets/25.23/mockup-recipe-photo-draft-light-1280.png
- Built: evidence/25.23/recipe-photo-draft-light-1280.png

### G-25.23-12
- Ticket: CPT-25.23
- Gap: The states no mockup draws (lines to review, choosing the photo, the reading, a failed reading) are drawn in the same sheet with Prune A's parts: the count in a warning callout, the triangle badge, the reason in orange.
- Followed: As drawn in the evidence.
- Mockup: assets/25.23/mockup-recipe-photo-draft-light-1280.png
- Built: evidence/25.23/recipe-photo-to-review-light-1280.png

### G-25.23-13
- Ticket: CPT-25.23
- Gap: A quantity typed in place counts once Return is pressed or the focus leaves it, as every value edited in place.
- Followed: Keep it.
- Mockup: assets/25.23/mockup-recipe-photo-draft-light-1280.png
- Built: evidence/25.23/recipe-photo-draft-light-1280.png

## CPT-25.24, the icon chosen by hand

No mockup draws the popover of an icon: it is drawn from Prune A's IconGrid and the category popover of CPT-25.18.

### G-25.24-1
- Ticket: CPT-25.24
- Gap: The popover of the icon is 760 wide, to hold a row of eight tiles, where the category popover is 340; in Articles it is pushed left to stay in the window and covers part of the table.
- Followed: Prune A's IconGrid of eight tiles to a row, under the badge, kept inside the window. Closed at the acceptance of 0.1.0-rc.5: Bram asked for the compact grid of the emoji picker of macOS, nine badges of 28 to a row with no tile and no name under them, each named under the pointer, the whole catalogue scrolled after the icons of the name, in a popover 330 wide.
- Mockup: assets/25.18/mockup-recipe-editing-category-light-1280.png
- Built: evidence/25.24/articles-list-icon-light-1280.png

### G-25.24-2
- Ticket: CPT-25.24
- Gap: No mockup draws a badge that opens something; it takes a `line-strong` ring under the pointer and while the grid is open.
- Followed: The ring of a tag that opens something.
- Mockup: assets/25.18/mockup-recipe-editing-category-light-1280.png
- Built: evidence/25.24/recipe-editing-icon-light-1280.png

### G-25.24-3
- Ticket: CPT-25.24
- Gap: A search that finds no icon says "Aucune icône ne correspond." in the grid's place, muted and centred; no mockup draws it.
- Followed: Keep it.
- Mockup: assets/25.18/mockup-recipe-editing-category-light-1280.png
- Built: evidence/25.24/recipe-editing-icon-nothing-light-1280.png

## CPT-25.25, Aller à

### G-25.25-1
- Ticket: CPT-25.25
- Gap: A category found has its own group "Catégories" in the core, where the mockup puts it under "Recettes".
- Followed: Follow the mockup: the core puts the categories under "Recettes", after the recipes, done when CPT-25.25 was chained on CPT-25.24.
- Mockup: assets/25.25/mockup-recipes-list-palette-light-1280.png
- Built: evidence/25.25/recipes-list-palette-light-1280.png

### G-25.25-2
- Ticket: CPT-25.25
- Gap: "Saisir un nouveau prix ⌥⌘P" is not listed: it needs an article.
- Followed: Keep it for an article's menus (CPT-25.27); done in CPT-25.27: the menu Article holds "Saisir un nouveau prix… ⌥⌘P", greyed but on an article, and the palette keeps to the actions that need no page.
- Mockup: assets/25.25/mockup-recipes-list-palette-light-1280.png
- Built: evidence/25.25/recipes-list-palette-light-1280.png

### G-25.25-3
- Ticket: CPT-25.25
- Gap: The core lists "Nouvelle catégorie", but no screen creates a category outside a recipe; the palette hides it.
- Followed: The core stops listing it until such a place exists, done when CPT-25.25 was chained on CPT-25.24.
- Mockup: assets/25.25/mockup-recipes-list-palette-light-1280.png
- Built: evidence/25.25/recipes-list-palette-light-1280.png

### G-25.25-4
- Ticket: CPT-25.25
- Gap: A command highlighted keeps its keys and says no "Ouvrir"; the mockup draws a highlighted recipe alone.
- Followed: Keep it.
- Mockup: assets/25.25/mockup-recipes-list-palette-light-1280.png
- Built: evidence/25.25/recipes-list-palette-light-1280.png

### G-25.25-5
- Ticket: CPT-25.25
- Gap: An empty field shows the recent recipes and every command, without a placeholder; no mockup draws it.
- Followed: Keep it without a placeholder.
- Mockup: assets/25.25/mockup-recipes-list-palette-light-1280.png
- Built: evidence/25.25/recipes-list-palette-light-1280.png

### G-25.25-6
- Ticket: CPT-25.25
- Gap: Nothing found says "Aucun résultat", and a search or a command that fails says it in red under the field; neither is drawn.
- Followed: Keep both.
- Mockup: assets/25.25/mockup-recipes-list-palette-light-1280.png
- Built: evidence/25.25/recipes-list-palette-light-1280.png

### G-25.25-7
- Ticket: CPT-25.25
- Gap: "Nouvel article" shows ⇧⌘N (P-4) while the menu gives ⇧⌘N to "Nouvelle recette depuis une photo".
- Followed: Settle it in CPT-25.27; done in CPT-25.27, following the mockup of the menus: "Nouvel article" takes ⇧⌘N in Fichier and the photo ⌥⌘N, and the palette reads its keys from the menu bar (G-25.27-2).
- Mockup: assets/25.25/mockup-recipes-list-palette-light-1280.png
- Built: evidence/25.25/recipes-list-palette-light-1280.png

### G-25.25-8
- Ticket: CPT-25.25
- Gap: The foot has no "⌘⏎ dans une nouvelle fenêtre": no new window (P-8).
- Followed: Keep it out.
- Mockup: assets/25.25/mockup-recipes-list-palette-light-1280.png
- Built: evidence/25.25/recipes-list-palette-light-1280.png

## CPT-25.26, the dark appearance

### G-25.26-1
- Ticket: CPT-25.26
- Gap: In dark as in light, the list of recipes keeps the gaps of its M1 version (CPT-25.16): no pop-up "Marge sur", no rate and no margin bar on a card, "À compléter" where the mockup says "À regarder", the recipes of the example data rather than the mockup's seventeen.
- Followed: Keep the M1 version in both appearances; the parts of M2 come with M2.
- Mockup: assets/25.26/mockup-recipes-list-default-dark-1280.png
- Built: evidence/25.26/recipes-list-default-dark-1280.png

### G-25.26-2
- Ticket: CPT-25.26
- Gap: In dark as in light, the page of a recipe keeps the gaps of its M1 version (CPT-25.17, CPT-25.18): no "Main d'oeuvre" in the toolbar, no "Par canal", "Coût matière" and its components where the mockup draws the full cost and its four parts, the category's chip in the toolbar.
- Followed: Keep the M1 version in both appearances; the parts of M2 come with M2.
- Mockup: assets/25.26/mockup-recipe-editing-default-dark-1280.png
- Built: evidence/25.26/recipe-editing-default-dark-1280.png

### G-25.26-3
- Ticket: CPT-25.26
- Gap: In dark as in light, Articles keeps the gaps of CPT-25.20: the first article selected, the core's order of the rows, the lime's badge gold, a bin on each offer.
- Followed: Keep them as G-25.20-1, G-25.20-2, G-25.20-4 and G-25.20-10 decided.
- Mockup: assets/25.26/mockup-articles-list-default-dark-1280.png
- Built: evidence/25.26/articles-list-default-dark-1280.png

### G-25.26-4
- Ticket: CPT-25.26
- Gap: In dark as in light, the frame keeps its M1 gaps: no venue under "Comptoir", no Rentabilité, no pill on Activité, Réglages at the foot where the mockups draw the assistant's card.
- Followed: Leave them to their own tickets and milestones (CPT-25.28 for Réglages).
- Mockup: assets/25.26/mockup-recipes-list-default-dark-1280.png
- Built: evidence/25.26/recipes-list-default-dark-1280.png

### G-25.26-5
- Ticket: CPT-25.26
- Gap: A screenshot of a page longer than the window ends the sidebar at the window's height, the ground of the page below it, where the mockups are cut at 800; in the window the sidebar stays as high as the window while the page scrolls.
- Followed: Keep the whole page in the screenshot, as the light ones do.
- Mockup: assets/25.26/mockup-recipes-list-default-dark-1280.png
- Built: evidence/25.26/recipes-list-default-dark-1280.png

## CPT-25.27, the menus and the right click

### G-25.27-1
- Ticket: CPT-25.27
- Gap: The menu Comptoir has no "Rechercher les mises à jour…".
- Followed: Leave it to CPT-25.29, whose window of the notes it opens (P-25); done in CPT-25.29: "Rechercher les mises à jour…" follows "À propos de Comptoir", reads the feed now and opens the window of the notes on its outcome.
- Mockup: assets/25.27/mockup-menus-file-light-1280.png
- Built: evidence/25.27.md (a native menu, checked once on the Mac)

### G-25.27-2
- Ticket: CPT-25.27
- Gap: Fichier has no "Nouvelle fenêtre ⌥⌘N" (P-8); in its place it holds "Nouvelle recette depuis une photo… ⌥⌘N", the item of IA1 the mockup does not draw, its ⇧⌘N given to "Nouvel article" as the mockup draws it.
- Followed: Keep the photo in Fichier under ⌥⌘N, the keys the new window leaves free.
- Mockup: assets/25.27/mockup-menus-file-light-1280.png
- Built: evidence/25.27.md (a native menu, checked once on the Mac)

### G-25.27-3
- Ticket: CPT-25.27
- Gap: Recette has no "Monter ⌥⌘↑", "Descendre ⌥⌘↓", "Donner un prix sur un canal…" nor "Ajouter un emballage…": P-4 takes only "Ajouter un composant" and "Ajouter une étape", the channel and the packaging being M2.
- Followed: Keep them out until their milestones.
- Mockup: assets/25.27/mockup-menus-file-light-1280.png
- Built: evidence/25.27.md (a native menu, checked once on the Mac)

### G-25.27-4
- Ticket: CPT-25.27
- Gap: Article holds "Saisir un nouveau prix… ⌥⌘P" alone: "Ajouter une offre… ⌥⌘O", "Retenir cette offre" and "Voir les recettes qui l'utilisent" are not among the items of P-4.
- Followed: Keep them out; "Saisir un nouveau prix…" is in, for G-25.25-2.
- Mockup: assets/25.27/mockup-menus-file-light-1280.png
- Built: evidence/25.27.md (a native menu, checked once on the Mac)

### G-25.27-5
- Ticket: CPT-25.27
- Gap: Aide is empty, with the search field macOS gives it: no "Aide de Comptoir", "Raccourcis clavier ⌘/" nor "Brancher un assistant…" (the help is out of P-4).
- Followed: Keep it empty until the help has a milestone.
- Mockup: assets/25.27/mockup-menus-file-light-1280.png
- Built: evidence/25.27.md (a native menu, checked once on the Mac)

### G-25.27-6
- Ticket: CPT-25.27
- Gap: Édition says the system's "Annuler", not "Annuler la suppression de Crème citron": the undo through the journal is M3.
- Followed: Keep the system's undo.
- Mockup: assets/25.27/mockup-menus-edit-light-1280.png
- Built: evidence/25.27.md (a native menu, checked once on the Mac)

### G-25.27-7
- Ticket: CPT-25.27
- Gap: Présentation has no "Rentabilité ⌘3", "Avec la main d'oeuvre ⇧⌘L", "Marge sur le canal ›" (M2), nor "Masquer la barre latérale ⌃⌘S" and "Masquer l'inspecteur ⌥⌘I", which P-4 does not take.
- Followed: Keep them out; ⌘3 stays free for Rentabilité.
- Mockup: assets/25.27/mockup-menus-edit-light-1280.png
- Built: evidence/25.27.md (a native menu, checked once on the Mac)

### G-25.27-8
- Ticket: CPT-25.27
- Gap: Fenêtre has no "Afficher l'onglet suivant" nor "Fusionner toutes les fenêtres": no tabs and no second window (P-8).
- Followed: Keep them out; "Tout ramener au premier plan" is in.
- Mockup: assets/25.27/mockup-menus-edit-light-1280.png
- Built: evidence/25.27.md (a native menu, checked once on the Mac)

### G-25.27-9
- Ticket: CPT-25.27
- Gap: The right click on a card has no "Ouvrir dans une nouvelle fenêtre ⌘↩" (P-8); "Supprimer…" is written "Supprimer", since no question follows (P-16); "Changer de catégorie ›", whose submenu the mockup does not open, lists the categories with the recipe's own checked.
- Followed: Keep the menu so.
- Mockup: assets/25.27/mockup-recipes-list-right-click-light-1280.png
- Built: evidence/25.27.md (a native menu, checked once on the Mac)

### G-25.27-10
- Ticket: CPT-25.27
- Gap: About says "© 2026 Bram van Osta" (P-21) where the mockup writes "© 2026 Exemple", and the build is the abbreviated commit, as "Version 0.1.0 (a1b2c3d)", where the mockup draws a number, "(12)": the application has no build number.
- Followed: Keep the commit as the build until a release numbers its builds.
- Mockup: assets/25.27/mockup-about-light-1280.png
- Built: evidence/25.27.md (the native About panel, checked once on the Mac)

### G-25.27-11
- Ticket: CPT-25.27
- Gap: The menu of "Nouvelle recette" says "Depuis une photo… ⌥⌘N", where the mockup of CPT-25.23 draws ⇧⌘N: the keys follow the item of Fichier (G-25.27-2).
- Followed: Keep ⌥⌘N, the keys of the menu bar.
- Mockup: assets/25.23/mockup-recipes-list-new-menu-light-1280.png
- Built: evidence/25.27/recipes-list-new-recipe-menu-light-1280.png

## CPT-25.28, the Réglages window

### G-25.28-1
- Ticket: CPT-25.28
- Gap: Général holds "Apparence" alone, where the mockup draws "Nom de l'établissement" above it: the name of the venue is M2's (CPT-12.5).
- Followed: Keep the M1 version, Apparence alone; the name comes with M2.
- Mockup: assets/25.28/mockup-settings-general-light-1280.png
- Built: evidence/25.28/settings-general-default-light-600.png

### G-25.28-2
- Ticket: CPT-25.28
- Gap: The toolbar has three panes, without "Mises à jour".
- Followed: Leave the pane to CPT-25.29, which adds its tab; done in CPT-25.29: the toolbar has its four panes, Mises à jour last (evidence/25.29/settings-updates-default-light-600.png).
- Mockup: assets/25.28/mockup-settings-general-light-1280.png
- Built: evidence/25.28/settings-general-default-light-600.png

### G-25.28-3
- Ticket: CPT-25.28
- Gap: The screenshots show the window alone, 600 by 520, without its lights, which macOS draws, and without the main window behind; the window keeps one height for its three panes, where the mockups draw each pane its own height, so Général and Données leave the ground of the page under their cards.
- Followed: Keep one height, the one of Assistant: fitting each pane needs a call that sizes the window from the page, which the tests of the screens cannot answer; the window is looked at on the Mac at AC1.
- Mockup: assets/25.28/mockup-settings-data-light-1280.png
- Built: evidence/25.28/settings-data-default-light-600.png

### G-25.28-4
- Ticket: CPT-25.28
- Gap: The folder of the data is written as it is, under the bundle identifier (`~/Library/Application Support/com.exemple.comptoir` in the example), where the mockup writes `~/Library/Application Support/Comptoir`.
- Followed: Show the real folder, the one "Afficher dans le Finder" opens.
- Mockup: assets/25.28/mockup-settings-data-light-1280.png
- Built: evidence/25.28/settings-data-default-light-600.png

### G-25.28-5
- Ticket: CPT-25.28
- Gap: The last export says "1 déc. 2026, Comptoir 2026-12-01.comptoir", where the mockup says "1er déc. 2026 à 18:04, …": the export keeps the day it was written alone, and the core writes the first of a month "1", as everywhere.
- Followed: Keep the day, which the name of the file repeats, and the core's writing of it.
- Mockup: assets/25.28/mockup-settings-data-light-1280.png
- Built: evidence/25.28/settings-data-default-light-600.png

### G-25.28-6
- Ticket: CPT-25.28
- Gap: The card of the assistant says "Dernière modification : Aujourd'hui, 14:12" and has no green dot, where the mockup says "Connecté, dernière demande aujourd'hui à 14:12" beside a dot: the core does not know whether an assistant is connected, nor its requests that change nothing (P-13).
- Followed: Say the last change an assistant made, from the journal, as P-13 decided, without a dot.
- Mockup: assets/25.28/mockup-settings-assistant-light-1280.png
- Built: evidence/25.28/settings-assistant-default-light-600.png

### G-25.28-7
- Ticket: CPT-25.28
- Gap: The key says "Dans le trousseau de ce Mac, se termine par 7Qa2", where the mockup says "Vérifiée aujourd'hui à 9:12, dans le trousseau de ce Mac": IA1 keeps no time of the check of a key.
- Followed: Keep IA1's sentence, its ending telling one key from another.
- Mockup: assets/25.28/mockup-settings-assistant-light-1280.png
- Built: evidence/25.28/settings-assistant-default-light-600.png

### G-25.28-8
- Ticket: CPT-25.28
- Gap: No row "Plafond du mois" ("10,00 $", "41 lectures en décembre, 0,86 $"): IA1 has no cap and counts no reading.
- Followed: Leave the row out until a ticket of the AI gives a cap and its count.
- Mockup: assets/25.28/mockup-settings-assistant-light-1280.png
- Built: evidence/25.28/settings-assistant-default-light-600.png

### G-25.28-9
- Ticket: CPT-25.28
- Gap: What leaves the Mac says IA1's truth, "À chaque lecture que tu demandes, Comptoir envoie à Anthropic le fichier à lire et les noms de tes articles et de tes recettes. Jamais tes prix, tes coûts ni ton journal." (worded again at the acceptance of rc.3, CPT-37, which also removed the note on the price of the readings), where the mockup names a text given and the cost of a recipe questioned, which IA1 never sends.
- Followed: Keep the sentence true to what leaves, in the mockup's form; it changes with the features of the AI that send more.
- Mockup: assets/25.28/mockup-settings-assistant-light-1280.png
- Built: evidence/25.28/settings-assistant-default-light-600.png

### G-25.28-10
- Ticket: CPT-25.28
- Gap: The ring of the appearance chosen and the switch on take the blue of the tokens, `--menu-highlight` (#0a68d8), where the mockup draws #0a6ff0; the lines of the thumbnails take `--seg-4` of each appearance, a little darker in light and lighter in dark than the mockup's.
- Followed: Keep the tokens: the check of the stylesheets refuses a colour outside them, and the blue is the one the menus already use for the system's accent.
- Mockup: assets/25.28/mockup-settings-general-light-1280.png
- Built: evidence/25.28/settings-general-default-light-600.png

## CPT-25.29, updates in the background

### G-25.29-1
- Ticket: CPT-25.29
- Gap: The screenshots show the window of the notes and the window Réglages alone, at their own sizes (540 by 262, 600 by 520), without their lights, which macOS draws, and without the main window behind them.
- Followed: Keep the windows of their own, as for Réglages (G-25.28-3): the lights of the window of the notes, its close alone lit, are checked on the Mac.
- Mockup: assets/25.29/mockup-update-offer-light-1280.png
- Built: evidence/25.29/update-notes-available-light-540.png

### G-25.29-2
- Ticket: CPT-25.29
- Gap: The notes are under "Nouveautés", in the window and in the pane, where the mockups write "Nouveautés, exemple".
- Followed: Write "Nouveautés": the mockups mark their notes as an example, which the notes of a release are not.
- Mockup: assets/25.29/mockup-settings-update-available-light-1280.png
- Built: evidence/25.29/settings-updates-available-light-600.png

### G-25.29-3
- Ticket: CPT-25.29
- Gap: The notes shown are those the feed carries, one news a line, and the feed of CPT-18.7 writes `Comptoir <version>` as its notes (`scripts/publish-update.mjs`): until a release writes its notes in French, the window and the pane show that one line under "Nouveautés", where the mockups draw three news.
- Followed: Show the feed's notes as they are, a line a news without the mark of a list; the notes in French are written at the publication of a release, which a ticket of the releases brings, not the interface.
- Mockup: assets/25.29/mockup-update-offer-light-1280.png
- Built: evidence/25.29/update-notes-available-light-540.png

### G-25.29-4
- Ticket: CPT-25.29
- Gap: "Installer et redémarrer" in the window of the notes and the switch "Rechercher automatiquement" take the blue of the tokens, `--menu-highlight` (#0a68d8), where the mockups draw #0a6ff0; "Plus tard" takes `--menu-line` on `--menu-fg`.
- Followed: Keep the tokens, as G-25.28-10: the check of the stylesheets refuses a colour outside them.
- Mockup: assets/25.29/mockup-update-offer-light-1280.png
- Built: evidence/25.29/update-notes-available-light-540.png

### G-25.29-5
- Ticket: CPT-25.29
- Gap: The card at the foot of the sidebar takes the tokens of the sidebar: its ground `--side-raised` (white at 8 %) where the mockup draws 10 %, its texts and "Redémarrer" in `--side-fg` (#ffffff) where the mockup draws #fbf4f1, the second line in `--side-muted` (72 %) where the mockup lowers it to 75 %, and the ring of "Nouveautés" in `--side-muted` where the mockup draws 40 %.
- Followed: Keep the tokens of the sidebar, the nearest of each colour: no token holds the others.
- Mockup: assets/25.29/mockup-update-ready-light-1280.png
- Built: evidence/25.29/recipes-list-update-ready-light-1280.png

### G-25.29-6
- Ticket: CPT-25.29
- Gap: The icon of the application in the window of the notes is drawn with the tokens: its corners at `--radius-12` where the mockup rounds them at 23 % (14.7), its square in `--side` (#3a1f3d) where the mockup draws #3a1840, its last line in `--raspberry-on-side` (#d9577a) where it draws #d2557d.
- Followed: Keep the tokens, the icon held in its light colours in both appearances, as the icon of the application stays.
- Mockup: assets/25.29/mockup-update-offer-light-1280.png
- Built: evidence/25.29/update-notes-available-dark-540.png

### G-25.29-7
- Ticket: CPT-25.29
- Gap: The mockups draw the update found alone; the window of the notes also says the check under way ("Recherche des mises à jour…"), that Comptoir is up to date ("Comptoir est à jour", "Tu as la version 0.1.0, la plus récente.", "OK") and a failure (the title of CPT-18.8, its reason, "Comptoir et tes données n'ont pas changé."), and the pane says "Pas encore vérifié", "Recherche en cours…" and a failure with the time of the last check.
- Followed: Draw them in the form of the mockups, the title and the hint of the window, the row of the pane, with the words of CPT-18.8 and of the screen `Mise-a-jour-echec` of the redesign; "Rechercher les mises à jour…" opens the window on them.
- Mockup: assets/25.29/mockup-update-offer-light-1280.png
- Built: evidence/25.29/update-notes-up-to-date-light-540.png

### G-25.29-8
- Ticket: CPT-25.29
- Gap: No bar of the download nor of the install (the screens `Mise-a-jour-telechargement` and `Mise-a-jour-installation` of the redesign, not among the mockups of this ticket): the download runs in the background before the card shows, and "Installer et redémarrer" says "Installation en cours…" until Comptoir starts again.
- Followed: Keep the download in the background, as P-25 decided, without a bar: the card shows once the update is downloaded; an update found but not downloaded yet installs from "Installer et redémarrer" after its download, the button saying it.
- Mockup: assets/25.29/mockup-update-offer-light-1280.png
- Built: evidence/25.29.md (the download, the install at quit and the start again are checked once on the Mac)

## Recette 0.1.0-rc.5, the offers and their details

### G-rc5-1
- Ticket: Recette rc.5 B
- Gap: The form of "Modifier l'offre…" opens in a popover on the left of the card, its top on the top of the card, where the mockup raises it above the card to centre it on the window.
- Followed: Place it as every popover anchored on a row is placed, its top on the row, kept inside the window: it moves with its card and never hides the head of the card.
- Mockup: assets/rc5/Offre-modifier.png
- Built: evidence/rc5/article-offers-offer-edit-light-1280.png

### G-rc5-2
- Ticket: Recette rc.5 A
- Gap: The mockup draws the full cost of M2 beside the components ("Coût de revient complet", its line "Matière" saying "au prix des offres retenues, 2 offres choisies sur la recette", its notice "Citron vert, offre sans prix"); the panel of D0 is the material cost, which says the lime under what it misses, "aucun prix", with "Donner un prix".
- Followed: Keep the material cost of D0 and say the offers chosen in the heading of the components ("5, dont 1 sur une offre choisie"); the full cost of M2 says the line "Matière" and the offer without a price when it lands. Closed by CPT-14.3: the full cost on the page says "Matière connue, sans citron vert, 2 offres choisies sur la recette" and the cause "Citron vert, offre sans prix" with "Donner un prix" (tickets/14-full-cost-margins/gaps.md, G-14.3-7).
- Mockup: assets/rc5/Offre-recette-choisie.png
- Built: evidence/rc5/recipe-editing-offer-details-light-1280.png

### G-rc5-3
- Ticket: Recette rc.5 E
- Gap: The mockup draws the line of an ingredient whose price grew old on two lines, its name, then "Ingrédient, prix du 28 juil."; the line built is a line taller, the preferred offer and the empty loss, unseen until the line is under the pointer, wrapping under the day of the price. The mockup's inspector is the full cost of M2; D0 says the old prices under its material cost.
- Followed: Keep the fields of the line in their place, as every line does (CPT-07.6), and the material cost of D0 above "Prix anciens"; the part "Prix anciens" is the one the mockup draws.
- Mockup: assets/rc5/Prix-ancien-recette.png
- Built: evidence/rc5/recipe-editing-old-prices-light-1280.png

### G-rc5-4
- Ticket: Recette rc.5, entry 15
- Gap: The mockup 25.23 writes the name of the file above the photo; the photo then stands lower than the frame of the reading beside it.
- Followed: The photo on the top of the frame of the reading, its name and "Changer de photo" under it, as Bram asked at the acceptance of 0.1.0-rc.5.
- Mockup: assets/25.23/mockup-recipe-photo-draft-light-1280.png
- Built: evidence/rc5/recipe-photo-name-under-light-1280.png

### G-rc5-5
- Ticket: Recette rc.5 J
- Gap: The mockups list the variants by name, 50 %, 64 %, 70 %, in the pop-up of a line; the core gives the variant for the article first, then the others by name, so the pop-up and the inspector show 64 %, 50 %, 70 %.
- Followed: Show the variants in the order the core gives them, as every list of the interface does: the core sorts, the interface does not.
- Mockup: assets/rc5/Variante-recette-choix.png
- Built: evidence/rc5/recipe-editing-variant-choice-light-1280.png

### G-rc5-6
- Ticket: Recette rc.5 J
- Gap: In the inspector, the offer preferred within its variant says "Retenue", where the mockup leaves "Retenir" on every offer; the menu "…" of a variant has one more entry, "Ajouter une offre", for a variant that has offers, and "Supprimer la variante" is in the tone of what removes; the chart of the prices stays above "Variantes", which so stands lower than in the mockup.
- Followed: Say the offer each variant buys at, as the offers of an article without variants say theirs; give a variant with offers a way to take one more, since the button sits only on a variant without offer; keep the tone every removal has in a menu, and the chart of the prices every article shows.
- Mockup: assets/rc5/Variante-article.png
- Built: evidence/rc5/articles-list-variants-light-1280.png

### G-rc5-7
- Ticket: Recette rc.5 J
- Gap: The mockup titles the popover "Des variantes pour la farine" and writes "de la farine" in its text; the weight field says "g" after it, which the mockup does not draw.
- Followed: Use the name of the article as it is written, as every other text of the interface does: an article named by the person has no article the interface could know. The weight is typed in grams and the field says so.
- Mockup: assets/rc5/Variante-premiere.png
- Built: evidence/rc5/articles-list-first-variant-light-1280.png

### G-rc5-8
- Ticket: Recette rc.5 J
- Gap: The mockup draws the full cost of M2 beside the components, its notice "Chocolat noir 50 %, aucune offre", and writes "manque" on the line of the ganache; D0 shows its material cost, which lists the chocolate under what it misses, "50 %, aucune offre", and the line says "Sans prix" as every line without a price does.
- Followed: Keep the material cost of D0 and the word of every line without a price; the full cost of M2 says the variant without offer when it lands (as G-rc5-2). Closed by CPT-14.3: the line of a component without a price says "manque", and the full cost on the page says the cause "Chocolat noir 50 %, aucune offre" (tickets/14-full-cost-margins/gaps.md, G-14.3-8).
- Mockup: assets/rc5/Variante-recette-lignes.png
- Built: evidence/rc5/recipe-editing-variant-lines-light-1280.png

### G-rc5-9
- Ticket: Recette rc.5 J
- Gap: The mockup writes "Toute variante" under the flour of the sheet; the sheet of the core says nothing of the variant a line does not ask for, so the line says "Ingrédient".
- Followed: Show what the core gives; "Toute variante" on the sheet needs a field of the core, left for its ticket.
- Mockup: assets/rc5/Variante-fiche.png
- Built: evidence/rc5/recipe-sheet-variants-light-1280.png

### G-rc5-10
- Ticket: Recette rc.5, entries 9 to 13, 16 and 19
- Gap: The mockup 25.23 draws the draft with the name, the components and the steps as the reading proposes them and no mark; the draft built puts the sparkles, named "Interprété par l'IA", before every value the reading proposed in the place of what the sheet writes, quotes what was read under the name and under each step ("Lu « … »"), and says "à créer" under a category to create, which the mockup does not draw.
- Followed: Mark what the reading interpreted and keep what was read in sight, as Bram asked at the acceptance of 0.1.0-rc.5 (decisions.md, "The reading of a sheet proposes"); a value taken as written has no mark.
- Mockup: assets/25.23/mockup-recipe-photo-draft-light-1280.png
- Built: evidence/rc5/recipe-photo-draft-interpreted-light-1280.png

### G-rc5-11
- Ticket: Recette rc.5 K
- Gap: The mockup ends the group "IA dans Comptoir" with the hint on the price; the pane keeps under it the hint that says what leaves the Mac at each reading.
- Followed: Keep both: what leaves the Mac is said wherever the reading is turned on (CPT-24.2).
- Mockup: assets/rc5/Cout-lectures.png
- Built: evidence/rc5/settings-assistant-default-light-600.png

### G-rc5-12
- Ticket: Recette rc.5, entry 32
- Gap: The mockup draws the section in an inspector 440 wide, its chart 392 wide and the columns of "Derniers prix" 104 and 128; the inspector of D0 is 352 wide (`--size-inspector`), so the chart is 304 wide, the columns 92 and 116, and the line of the offer and the line of the change wrap where the mockup keeps them on one line ("… à 27,65 € HT", "depuis le 2 déc., avant 54,00 € / kg" under the pill).
- Followed: Keep the width every inspector has; the chart, its margins, its labels and its marks are those of the mockup, scaled to the width.
- Mockup: assets/rc5/Prix-historique-4.png
- Built: evidence/rc5/article-prices-history-many-light-1280.png

### G-rc5-13
- Ticket: Recette rc.5, entry 32
- Gap: The line "Cliquer pour corriger" of the tooltip is in the muted colour, where the mockup draws it faint; the title of "Derniers prix" stands on a line of 24, "Voir tout" a target of 24, where the mockup gives it 19 and 2 under it. "Voir tout (30)" lists every price in place, then reads "Voir moins", which the mockup does not draw.
- Followed: The faint colour does not hold the contrast of a text on the surface, and a target is 24 high (WCAG 2.5.8); the list grows in place, as the section shows the rest.
- Mockup: assets/rc5/Prix-historique-4.png
- Built: evidence/rc5/article-prices-history-tooltip-light-1280.png

## Acceptance of 0.1.0-rc.6

The mockup of the popover of an icon is the pane "Après" of the section "Icône de la recette" of the mockup of the popovers of 0.1.0-rc.5 (artifact "Comptoir, popovers à la manière de macOS"), which no file of the repository holds.

### G-rc6-1
- Ticket: Recette rc.6, the icon picker by groups
- Gap: The mockup notes that for a category the icons the name suggests come first in the catalogue; the catalogue that "…" opens shows the groups alone, and the icons of the name stay in the row of seven of the form, beside "…".
- Followed: One grid of the catalogue, the same for a recipe, an article and a category, as the emoji picker of macOS has; the suggestions of the name are already the row the form offers.
- Mockup: artifact "Comptoir, popovers à la manière de macOS", section "Icône de la recette", pane "Après"
- Built: evidence/rc6/recipe-editing-category-catalogue-light-1280.png

### G-rc6-2
- Ticket: Recette rc.6, the icon picker by groups
- Gap: The mockup draws the grid while nothing is typed; once a text is typed, the grid built shows the icons the core finds, in the order of the search, without the names of the groups and without the bar of the groups, which the mockup does not draw.
- Followed: The emoji picker of macOS answers a search in one list without its groups.
- Mockup: artifact "Comptoir, popovers à la manière de macOS", section "Icône de la recette", pane "Après"
- Built: evidence/rc6/recipe-editing-icon-groups-light-1280.png

## CPT-15.3, the supplier report

The mockup and the screenshot are those of epic 15, under `../15-supplier-report/`.

### G-15.3-1
- Ticket: CPT-15.3
- Gap: The row of the butter under "Moins cher ailleurs" has no "Comparer les offres", which the mockup draws at its end.
- Followed: The button opens the comparison of the offers, which CPT-15.1 builds and adds to the row; a button that opens nothing is not drawn until then.
- Mockup: ../15-supplier-report/assets/15.3/mockup-supplier-report-default-light-1280.png
- Built: ../15-supplier-report/evidence/15.3/supplier-report-default-light-1280.png

### G-15.3-2
- Ticket: CPT-15.3
- Gap: The mockup draws the row of Laiterie exemple selected; no row of the suppliers is selected, and a row opens nothing.
- Followed: A row opens its supplier's page, which CPT-15.12 builds; the row is selected then, as the page it opens. Closed by CPT-15.12: a row opens its supplier's page, and back returns to the report on the same day with that supplier's row selected; a report opened from the sidebar has no row selected, since no supplier was opened from it.
- Mockup: ../15-supplier-report/assets/15.3/mockup-supplier-report-default-light-1280.png
- Built: ../15-supplier-report/evidence/15.3/supplier-report-default-light-1280.png

### G-15.3-3
- Ticket: CPT-15.3
- Gap: "Chercher un article" is 220 wide where the mockup gives it 200, so "Depuis" starts about 20 points further left.
- Followed: The width of Prune A's `SearchField` in every toolbar but that of Recettes (232); no third width for one screen.
- Mockup: ../15-supplier-report/assets/15.3/mockup-supplier-report-default-light-1280.png
- Built: ../15-supplier-report/evidence/15.3/supplier-report-default-light-1280.png

### G-15.3-4
- Ticket: CPT-15.3
- Gap: The figures and the order are the core's on the example data, where the mockup draws its own: "16 offres retenues" for 14, "4 prix changés" for 8, Emballages exemple second with 3 offers retained, Grossiste exemple at 6, 1, 1, Laiterie exemple at 2, aucune, 1 and "le 17 nov.", the sucre semoule with "11, dont 1 sous l'objectif" in the bad tone; no pistache émondée, crème liquide, lait entier nor framboise surgelée changed.
- Followed: The interface shows what the core computes and words; the ticket compares the frame, the butter's rows and the order.
- Mockup: ../15-supplier-report/assets/15.3/mockup-supplier-report-default-light-1280.png
- Built: ../15-supplier-report/evidence/15.3/supplier-report-default-light-1280.png

### G-15.3-5
- Ticket: CPT-15.3
- Gap: The sidebar shows no status card and no pill "3" on Activité, and its entries stand 32 points apart where the PNG of the mockup puts them 34 apart.
- Followed: As G-12.4-4 follows: no status card (P-13), the pill of Activité with the requests to validate (epic 16), the spacing of Prune A's tokens. Closed by CPT-16.4 for the pill: Activité carries the count of the requests waiting, as the core writes it (G-16.4-5); the status card stays.
- Mockup: ../15-supplier-report/assets/15.3/mockup-supplier-report-default-light-1280.png
- Built: ../15-supplier-report/evidence/15.3/supplier-report-default-light-1280.png

## CPT-15.12, one supplier in the report

### G-15.12-1
- Ticket: CPT-15.12
- Gap: The price of a pack reads "retenue, plaque de 1 kg à 9,40 €" where the mockup writes "retenue, 9,40 € la plaque": the gender of a pack is not known (G-25.20-3), as the core writes it (CPT-15.8).
- Followed: Without the article, as the core writes it and as the prices of an article say it.
- Mockup: ../15-supplier-report/assets/15.12/mockup-supplier-report-one-supplier-light-1280.png
- Built: ../15-supplier-report/evidence/15.12/supplier-report-one-supplier-light-1280.png

### G-15.12-2
- Ticket: CPT-15.12
- Gap: The packs of Emballages exemple read "Lot de 100 pièces" and "retenue, lot de 100 pièces à 28,00 €", the wording of the offers the core writes, where the mockup shortens them to "Lot de 100" and "retenue, 28,00 € le lot".
- Followed: The wording of the offers, which the core writes alike everywhere.
- Mockup: ../15-supplier-report/assets/15.12/mockup-supplier-report-prices-unchanged-light-1280.png
- Built: ../15-supplier-report/evidence/15.12/supplier-report-prices-unchanged-light-1280.png

### G-15.12-3
- Ticket: CPT-15.12
- Gap: The figures are the core's on the example data, where the mockup draws its own: Laiterie exemple has two offers (the butter and the milk, "2 offres retenues"), no crème liquide, the milk "1,00 € / l" "depuis le 17 nov." "inchangé" with 4 recipes, so one curve; Emballages exemple has three ("3 offres retenues"), the sachet kraft beside, the gobelet "Lot de 100 pièces" at 0,12 € "depuis le 3 nov.", each with 0 recipes.
- Followed: The interface shows what the core computes and words; the evidence compares the frame and the butter.
- Mockup: ../15-supplier-report/assets/15.12/mockup-supplier-report-one-supplier-light-1280.png
- Built: ../15-supplier-report/evidence/15.12/supplier-report-one-supplier-light-1280.png

### G-15.12-4
- Ticket: CPT-15.12
- Gap: The butter's curve labels "min 8,95 €" and "9,40 € max", leaves 9,10 € unlabelled and marks "oct. 2026" and "nov." on its axis, where the mockup labels each of its three prices without "min" nor "max" and marks the days of the prices ("4 sept.", "2 oct.", "12 nov.").
- Followed: The curve of the inspector of an article, as Bram decided it on 2026-12-05 ("The price history in the inspector of an article"): only the current price, the lowest and the highest carry an amount, the axis marks four days at most.
- Mockup: ../15-supplier-report/assets/15.12/mockup-supplier-report-one-supplier-light-1280.png
- Built: ../15-supplier-report/evidence/15.12/supplier-report-one-supplier-light-1280.png

### G-15.12-5
- Ticket: CPT-15.12
- Gap: The sidebar shows no status card and no pill "3" on Activité, and its entries stand 32 points apart where the PNG of the mockup puts them 34 apart.
- Followed: As G-15.3-5 follows. Closed by CPT-16.4 for the pill: Activité carries the count of the requests waiting, as the core writes it (G-16.4-5); the status card stays.
- Mockup: ../15-supplier-report/assets/15.12/mockup-supplier-report-one-supplier-light-1280.png
- Built: ../15-supplier-report/evidence/15.12/supplier-report-one-supplier-light-1280.png

### G-15.1-1
- Ticket: CPT-15.1
- Gap: The detail of an offer reads "plaque de 1 kg à 9,40 €" and "carton de 10 kg à 89,00 €" where the mockup writes "9,40 € la plaque" and "89,00 € le carton": the gender of a pack is not known (G-25.20-3), as the core writes it (CPT-15.9).
- Followed: Without the article, as the core writes it and as G-15.12-1 follows.
- Mockup: ../15-supplier-report/assets/15.1/mockup-article-offers-compared-light-1280.png
- Built: ../15-supplier-report/evidence/15.1/article-offers-compared-light-1280.png

### G-15.1-2
- Ticket: CPT-15.1
- Gap: The figures are the core's on the example data, where the mockup draws its own: the carton's price dates from 20 October, not 3 November; "Si tu retiens Grossiste exemple" lists the cookie and the financier "Pas vendue ici" (they are not sold on Salon de thé in the set), the Paris-brest at 31,7 % in the bad tone and no flan vanille; the bases cost 12,48 € and 19,86 € per kg; Articles counts 17 articles, 1 without a price.
- Followed: The interface shows what the core computes and words; the evidence compares the frame, the offers and the figure of the inspector.
- Mockup: ../15-supplier-report/assets/15.1/mockup-article-offers-compared-light-1280.png
- Built: ../15-supplier-report/evidence/15.1/article-offers-compared-light-1280.png

### G-15.1-3
- Ticket: CPT-15.1
- Gap: "Son prix" draws no curve for the carton and has no meta "depuis septembre": in the example data the carton has one price, from 20 October 2026, and one that waits for 1 December, where the mockup draws two (9,20 € on 4 September, 8,90 € on 3 November).
- Followed: How a price shows, as Bram decided it on 2026-12-05: one price, "Prix inchangé depuis le …" and the price waiting under it; the compact chart from three prices (the plaque's). The day the prices start is said in each line, so no meta.
- Mockup: ../15-supplier-report/assets/15.1/mockup-article-offers-compared-light-1280.png
- Built: ../15-supplier-report/evidence/15.1/article-offers-compared-light-1280.png

### G-15.1-4
- Ticket: CPT-15.1
- Gap: Under the butter's offers, "Ajouter une offre", "Comparer les offres" and "Ajouter une variante" wrap on two lines, where the mockup shows the first two alone on one line; the inspector also keeps the curve and the form of a new price of CPT-06.8 above the offers, and the offers read "Grossiste exemple", "Carton de 10 kg à 89,00 €" and "0,50 € de moins par kg (5,3 %)" as CPT-15.9 words them.
- Followed: "Ajouter une variante" stays, as the acceptance of 0.1.0-rc.5 added it, so the actions wrap; the screenshot shows the inspector scrolled to its offers.
- Mockup: ../15-supplier-report/assets/15.1/mockup-article-compare-button-light-1280.png
- Built: ../15-supplier-report/evidence/15.1/article-compare-button-light-1280.png

### G-15.1-5
- Ticket: CPT-15.1
- Gap: The sidebar shows no status card and no pill "3" on Activité.
- Followed: As G-15.3-5 follows. Closed by CPT-16.4 for the pill: Activité carries the count of the requests waiting, as the core writes it (G-16.4-5); the status card stays.
- Mockup: ../15-supplier-report/assets/15.1/mockup-article-offers-compared-light-1280.png
- Built: ../15-supplier-report/evidence/15.1/article-offers-compared-light-1280.png

## CPT-15.2, what a price's last change did

### G-15.2-1
- Ticket: CPT-15.2
- Gap: The entremets, whose cost is incomplete, reads "au moins, par pièce" in its detail where the mockup and AC4 write "au moins, par entremets": the cost per unit of a recipe yielding pieces with a noun says "pièce", and whether it should say the noun is open in `docs/questions.md`.
- Followed: The detail the core writes, as every cost per unit says it today; the comma of the mockup is taken.
- Mockup: ../15-supplier-report/assets/15.2/mockup-articles-price-rise-light-1280.png
- Built: ../15-supplier-report/evidence/15.2/articles-price-rise-light-1280.png

### G-15.2-2
- Ticket: CPT-15.2
- Gap: The figures are the core's on the example data, where the mockup draws its own on the crème liquide 35 %, which the set does not have: the butter changes "6 recettes", four pieces then two bases ("Pâte sucrée" and "Crème citron", "par kg"), the tart and the cookie at the same cost before and after; its callout holds four sentences, on Salon de thé and on the set's other channels, Commande and Marché, where the mockup holds one, "sur le salon de thé" where the core names the channel "Salon de thé".
- Followed: The interface shows what the core computes and words (the sentences on every channel, decided on 2026-12-07); the evidence compares the section on the butter.
- Mockup: ../15-supplier-report/assets/15.2/mockup-articles-price-rise-light-1280.png
- Built: ../15-supplier-report/evidence/15.2/articles-price-rise-light-1280.png

### G-15.2-3
- Ticket: CPT-15.2
- Gap: Above the section, the inspector keeps the form of a new price of CPT-06.8 under the curve, where the mockup has the chart alone; Articles counts 17 articles, 1 without a price.
- Followed: "Prix de l'offre retenue" as Bram decided it on 2026-12-05, which the ticket keeps; the screenshot shows the inspector scrolled to the section.
- Mockup: ../15-supplier-report/assets/15.2/mockup-articles-price-rise-light-1280.png
- Built: ../15-supplier-report/evidence/15.2/articles-price-rise-light-1280.png

### G-15.2-4
- Ticket: CPT-15.2
- Gap: The sidebar shows no status card and no pill "3" on Activité.
- Followed: As G-15.3-5 follows. Closed by CPT-16.4 for the pill: Activité carries the count of the requests waiting, as the core writes it (G-16.4-5); the status card stays.
- Mockup: ../15-supplier-report/assets/15.2/mockup-articles-price-rise-light-1280.png
- Built: ../15-supplier-report/evidence/15.2/articles-price-rise-light-1280.png

## CPT-15.15, the journeys of the supplier report

### G-15.15-1
- Ticket: CPT-15.15
- Gap: On the example data the venue has no name: the sidebar shows no "Pâtisserie exemple" under "Comptoir" on the screens the journeys cross.
- Followed: As G-14.10-1 follows: the loader of the example data writes the settings of the venue but not the set's name.
- Mockup: ../15-supplier-report/assets/15.15/mockup-supplier-report-default-light-1280.png
- Built: ../15-supplier-report/evidence/15.15/supplier-report-journey-light-1280.png

### G-15.15-2
- Ticket: CPT-15.15
- Gap: In the application at 1280, the comparison of the butter's offers cuts Grossiste exemple's "Livraison le mardi et le vendredi" with an ellipsis, where the mockup writes it whole: the column "Offre" takes the width of "carton de 10 kg à 89,00 €", longer than the mockup's "89,00 € le carton" (G-15.1-1), and the fonts of macOS are wider than those of the container of the component tests.
- Followed: The day under a price stays on one line, as Prune A's `pa-num` keeps it, and the name of a table is the column that gives up its width, its subtitle cut with the ellipsis Prune A's row text has, rather than the day breaking before its month or the table growing past its column. The shorter detail of a pack waits for its gender (G-25.20-3).
- Mockup: ../15-supplier-report/assets/15.15/mockup-article-offers-compared-light-1280.png
- Built: ../15-supplier-report/evidence/15.15/article-offers-compared-journey-light-1280.png

## CPT-16.16, the journal read by write

### G-16.16-1
- Ticket: CPT-16.16
- Gap: The line of a recipe created with its components and its steps says "Rendement : 24 financiers. 4 composants, 2 étapes.", where `Activite-demandes` draws "8 composants, 5 étapes." alone.
- Followed: The ticket: the detail keeps the fields of the object the write is told by, as its entry said them, then counts the other objects of the write (decisions.md, "The journal read by write"). The figures are those of the ticket's case, four components and two steps, not the mockup's.
- Mockup: ../16-activity/assets/16.4/mockup-activity-requests-light-1280.png
- Built: ../16-activity/evidence/16.16/activity-list-by-write-light-1280.png

### G-16.16-2
- Ticket: CPT-16.16
- Gap: Activité keeps its toolbar of M1: the subtitle "Ce qui a changé, du plus récent au plus ancien" in place of "3 demandes à valider", the chips of the actors with their counts in place of the segmented control "Qui" without counts, no field "Chercher", no section "À valider", no pill on Activité and no card of the connected assistant in the sidebar.
- Followed: Out of the ticket: the subtitle that counts the requests, the segmented control and the requests are CPT-16.4's, the search CPT-16.19's. The chips count writes since this ticket. Closed by CPT-16.4: the subtitle counts the requests waiting (else says the journal, or that it is empty), "Qui" names the actors without a count, "Chercher" searches the journal, "À valider" lists the requests on top and the pill of Activité counts them; what remains is G-16.4-4 (the order of "Qui", no "Système") and G-16.4-5 (no card of the connected assistant).
- Mockup: ../16-activity/assets/16.4/mockup-activity-requests-light-1280.png
- Built: ../16-activity/evidence/16.16/activity-list-by-write-light-1280.png

### G-16.16-3
- Ticket: CPT-16.16
- Gap: The line of a price added says "Laiterie exemple : 9,40 €, à partir du ...", its supplier, its amount and its day, where `Activite-demandes` draws "Laiterie exemple, plaque de 1 kg : 9,10 € devient 9,40 €".
- Followed: AC2, word for word: a write of one entry is said as that entry has been said since CPT-23.10. The price's line is CPT-16.13's to compare.
- Mockup: ../16-activity/assets/16.4/mockup-activity-requests-light-1280.png
- Built: ../16-activity/evidence/16.16/activity-list-by-write-light-1280.png

## CPT-15.13, moving an offer and merging two articles

### G-15.13-1
- Ticket: CPT-15.13
- Gap: The menu "…" of an offer holds "Modifier l'offre…", "Déplacer vers un autre article…" and "Supprimer l'offre", in the danger tone and without an ellipsis, where `Article-offre-menu` draws "Retenir cette offre" first and "Supprimer l'offre…".
- Followed: The ticket: "Retenir cette offre" is out of its scope, the button "Retenir" of the card already does it (CPT-25.20); "Supprimer l'offre" asks nothing, the offer leaving at once behind its banner, so no ellipsis, as macOS writes an entry that opens nothing.
- Mockup: ../15-supplier-report/assets/15.13/mockup-article-offer-menu-light-1280.png
- Built: ../15-supplier-report/evidence/15.13/article-offer-menu-light-1280.png

### G-15.13-2
- Ticket: CPT-15.13
- Gap: The menu of an article is the menu "…" of its inspector and holds "Fusionner avec un autre article…" and "Supprimer l'article ⌘⌫", without an ellipsis, where `Article-menu-fusion` draws it on the row of the article with "Renommer…" and "Changer l'icône…" first and "Supprimer l'article…".
- Followed: The ticket: the inspector is the place of the actions of an article, which renames it and changes its icon in place; "Supprimer l'article" deletes at once behind its banner, so no ellipsis.
- Mockup: ../15-supplier-report/assets/15.13/mockup-article-menu-merge-light-1280.png
- Built: ../15-supplier-report/evidence/15.13/article-menu-merge-light-1280.png

### G-15.13-3
- Ticket: CPT-15.13
- Gap: The cases are the ticket's on the example data, where the mockups draw their own: the carton of butter of Grossiste exemple moved to "Beurre doux" in place of a filet of citrons verts moved from Citron jaune to Citron vert, so "Ce qui change" holds two lines and no recipe that "a maintenant un coût"; "Beurre doux" made for the test reads "Ingrédient", not "lu sur une photo", and the recipe made for the test, "Recette exemple" at "au moins 0,94 € / kg", stands for "Sablé breton" at "0,38 € / pièce"; the inspector of the butter shows what the last change of its price did above its offers.
- Followed: The interface shows what the core computes and words on the ticket's cases (the example data has no filet and no butter read from a photo); the evidence compares the frame, the menus and the sheets.
- Mockup: ../15-supplier-report/assets/15.13/mockup-article-offer-move-light-1280.png
- Built: ../15-supplier-report/evidence/15.13/article-offer-move-light-1280.png

### G-15.13-4
- Ticket: CPT-15.13
- Gap: The note under the article chosen reads "Un article qui se dose en grammes, comme le conditionnement de l'offre : carton de 10 kg.", where the mockup writes "…, comme son filet de 1 kg.".
- Followed: The core's words (CPT-15.11): the gender of a pack is not known, so no possessive before its name (G-25.20-3).
- Mockup: ../15-supplier-report/assets/15.13/mockup-article-offer-move-light-1280.png
- Built: ../15-supplier-report/evidence/15.13/article-offer-move-light-1280.png

### G-15.13-5
- Ticket: CPT-15.13
- Gap: Both sheets stand over the middle of the content, where the mockups draw them 436 points from the left of the window.
- Followed: The place every sheet of the application takes. Their widths are the mockups': 560 for the move (`SheetWidth.Sale`), 600 for the merge (`SheetWidth.Consequences`, added for it at the review).
- Mockup: ../15-supplier-report/assets/15.13/mockup-article-merge-light-1280.png
- Built: ../15-supplier-report/evidence/15.13/article-merge-light-1280.png

### G-15.13-6
- Ticket: CPT-15.13
- Gap: The sidebar shows no status card, no pill "3" on Activité and no "Pâtisserie exemple" under "Comptoir".
- Followed: As G-15.3-5 and G-15.15-1 follow. Closed by CPT-16.4 for the pill: Activité carries the count of the requests waiting, as the core writes it (G-16.4-5); the status card stays.
- Mockup: ../15-supplier-report/assets/15.13/mockup-article-merge-light-1280.png
- Built: ../15-supplier-report/evidence/15.13/article-merge-light-1280.png

## CPT-15.17, a merge refused when a quantity would not convert

### G-15.17-1
- Ticket: CPT-15.17
- Gap: No mockup draws the sheet saying this refusal; the screenshot shows "Beurre doux" merged into "Beurre doux 82 %", its preview refused as the core says it for "Recette exemple" taken as holding "Beurre doux" in pieces, where the ticket's case is "Oeufs exemple" into "Oeufs entiers exemple"; "Ce que la fusion change" is not shown and "Fusionner" is disabled, as for every refusal of a preview.
- Followed: The sheet as CPT-15.13 built it, which says a refusal of the core in its text (the ticket's mockup line); the component stage answers the merge of "Beurre doux" and has no eggs, and the sentence is the core's (CPT-15.17 tests on SQLite).
- Mockup: ../15-supplier-report/assets/15.13/mockup-article-merge-light-1280.png
- Built: ../15-supplier-report/evidence/15.17/article-merge-quantity-refused-light-1280.png

## CPT-16.4, the requests on Activité and its toolbar

### G-16.4-1
- Ticket: CPT-16.4
- Gap: The requests come the latest asked first (the recipe at 16:05, the prices at 15:52, the deletion at 15:40), where `Activite-demandes` draws the earliest first.
- Followed: The core's order (`list_requests`, "the latest asked first", CPT-16.2 and CPT-16.11), as the journal under it: the screen orders nothing itself. Reversing it is a change of the core's listing. Decided on 2026-12-17 (`decisions.md`, "Four questions of M3, answered by Claude"): the earliest first. Built by CPT-16.21: the core lists the requests waiting the earliest asked first, then the decided ones the latest decided first, and `list_requests` with them; the gap is closed.
- Mockup: ../16-activity/assets/16.4/mockup-activity-requests-light-1280.png
- Built: ../16-activity/evidence/16.4/activity-requests-light-1280.png

### G-16.4-2
- Ticket: CPT-16.4
- Gap: The requests are those of the example data (CPT-16.11): the deletion of "Pâte sucrée (copie)", "1,2 kg par fournée, sur aucun canal.", the six prices with "thé vert en vrac", "Tarte amandine exemple" with 4 components and 3 steps, where the mockup draws "Tarte fine aux pommes" sold on 2 channels, "poudre d'amande" and "Tarte amandine" with 7 components and 4 steps; the lines of the day say a price as the core says it ("Laiterie exemple : 9,40 €, à partir du 2 déc. 2026.") and a recipe with its yield first.
- Followed: The ticket: the screen shows what the core writes, the mockup's figures being out of the example data (a sold recipe cannot be asked for deletion); the lines of the day are G-16.16-1 and G-16.16-3.
- Mockup: ../16-activity/assets/16.4/mockup-activity-requests-light-1280.png
- Built: ../16-activity/evidence/16.4/activity-requests-light-1280.png

### G-16.4-3
- Ticket: CPT-16.4
- Gap: Once the deletion is refused, the screen shows no inspector of the request ("La demande", "Ouvrir la recette") and no line selected; its line of the day takes the focus.
- Followed: Out of the ticket: the inspector of a request, and the selection that opens it, are CPT-16.21's. Closed by CPT-16.21: the line of a refusal opens the inspector of its request, "La demande" and "Ouvrir la recette", and is shown selected (G-16.21-1 for the figures).
- Mockup: ../16-activity/assets/16.4/mockup-activity-request-refused-light-1280.png
- Built: ../16-activity/evidence/16.4/activity-request-refused-light-1280.png

### G-16.4-4
- Ticket: CPT-16.4
- Gap: "Qui" offers "Tout", "Assistant exemple", "Ce poste", where the mockup draws "Tout", "Ce poste", "Assistant exemple", "Système".
- Followed: The actors the core lists, in its order (the latest to act first), and only those that wrote: the system has no write in the case of the test, so no "Système".
- Mockup: ../16-activity/assets/16.4/mockup-activity-requests-light-1280.png
- Built: ../16-activity/evidence/16.4/activity-requests-light-1280.png

### G-16.4-5
- Ticket: CPT-16.4
- Gap: The sidebar shows no card "Assistant exemple connecté par le serveur MCP local" at its foot, and its entries stand 32 points apart where the PNG of the mockup puts them 34 apart.
- Followed: As G-15.3-5 follows (no status card, P-13, and the spacing of Prune A's tokens); the pill of Activité now shows, as drawn.
- Mockup: ../16-activity/assets/16.4/mockup-activity-requests-light-1280.png
- Built: ../16-activity/evidence/16.4/activity-requests-light-1280.png

## CPT-16.21, the inspector of a request

### G-16.21-1
- Ticket: CPT-16.21
- Gap: The inspectors show the requests of the example data and of the tests: the deletion of "Pâte sucrée (copie)" with 4 components, 2 steps and "Prix sur les canaux" "aucun", the six prices with thé vert en vrac, limonade, café and thé matcha, "Ce que ça change" on Matcha latte for 14 recipes, "Tarte amandine exemple" with 6 components, 4 steps and "Four exemple", the merge repointing "Sablé exemple" from "au moins 0,00 €" to "au moins 0,09 €" (its name then wraps on two lines); the mockups draw "Tarte fine aux pommes" with 5 components, 4 steps and 2 channels, poudre d'amande and pistache, Financier noisette for 11 recipes, "Tarte amandine" with 7 components, and "Sablé breton" from "au moins 0,31 €" to "0,38 €".
- Followed: The ticket and G-16.4-2: the inspector shows what `read_request` writes of the example data (CPT-16.17); the mockups' figures are out of it, and the merge's recipe is the one the tests make, as CPT-15.13 does.
- Mockup: ../16-activity/assets/16.4/mockup-activity-request-deletion-light-1280.png
- Built: ../16-activity/evidence/16.21/activity-request-deletion-light-1280.png

### G-16.21-2
- Ticket: CPT-16.21
- Gap: The prices read "1,35 € / kg" becomes "1,41 € / kg", each with its unit, under "Les prix" "6"; the mockup draws bare amounts under "Les prix" "6, le kg".
- Followed: The core's words (CPT-16.17): the six prices of the example data are not all by the kilogram (the limonade is by the piece), so each says its unit and the meta says the count alone.
- Mockup: ../16-activity/assets/16.4/mockup-activity-request-bulk-light-1280.png
- Built: ../16-activity/evidence/16.21/activity-request-bulk-light-1280.png

### G-16.21-3
- Ticket: CPT-16.21
- Gap: "Qui" offers "Tout", "Assistant exemple", "Ce poste" and the sidebar has no card of the connected assistant, where the mockups draw "Système" and the card.
- Followed: As G-16.4-4 and G-16.4-5 follow.
- Mockup: ../16-activity/assets/16.21/mockup-activity-request-merge-light-1280.png
- Built: ../16-activity/evidence/16.21/activity-request-merge-light-1280.png

## CPT-16.13, the undo on Activité

### G-16.13-1
- Ticket: CPT-16.13
- Gap: The inspector and the sheet show the figures of the tests: the price of Beurre doux 82 % from 9,40 € to 9,70 € "du 30 nov.", the costs of the six recipes it changes, and "Rendement : 24 financiers." before the components of Financier noisette; the mockups draw 9,10 € to 9,40 € "du 12 nov." and other costs.
- Followed: The ticket's example (AC1 and AC2: 9,70 € from 30 November 2026 over 9,40 €), as G-16.21-1 follows: the screen shows what `read_write_to_undo` and the journal write of the case the tests give, and `undo_operations.rs` asserts the same texts on the core's side.
- Mockup: ../16-activity/assets/16.13/mockup-activity-undo-ask-light-1280.png
- Built: ../16-activity/evidence/16.13/activity-undo-ask-light-1280.png

### G-16.13-2
- Ticket: CPT-16.13
- Gap: "Ce que ça change" lists the six recipes under its meta "6 recettes"; the mockups draw four lines under the same meta.
- Followed: The core's list, whole, as the inspector of a request shows its recipes (CPT-16.21): the screen leaves none out, and the inspector scrolls when it runs long.
- Mockup: ../16-activity/assets/16.13/mockup-activity-undone-light-1280.png
- Built: ../16-activity/evidence/16.13/activity-undone-light-1280.png

### G-16.13-3
- Ticket: CPT-16.13
- Gap: The line of a price reads "Laiterie exemple : 9,70 €, à partir du 30 nov. 2026.", and the line of its undo the same detail; the mockups draw "Laiterie exemple, plaque de 1 kg : 9,10 € devient 9,40 €." and, for the undo, "Le prix de 9,40 € est retiré, 9,10 € redevient le prix actuel."
- Followed: The journal's words (CPT-16.16), which the screen does not rewrite: a price added says its new value and its day, and an undo says the detail of the change it undoes. The sentence of the mockup's undo is the sheet's, which the core writes in `said`.
- Mockup: ../16-activity/assets/16.13/mockup-activity-undone-light-1280.png
- Built: ../16-activity/evidence/16.13/activity-undone-light-1280.png

### G-16.13-4
- Ticket: CPT-16.13
- Gap: The banner after an undo has a close button at its end and is as wide as the removals' banner; the mockup draws "Rétablir" and ⇧⌘Z without a close button, in a narrower banner.
- Followed: The ticket reuses `UndoBanner` and the removals' banner, whose close button lets the person dismiss it without restoring; it is the same banner on every screen.
- Mockup: ../16-activity/assets/16.13/mockup-activity-undone-light-1280.png
- Built: ../16-activity/evidence/16.13/activity-undone-light-1280.png

### G-16.13-5
- Ticket: CPT-16.13
- Gap: The badge of Crème citron in "Le changement" is in the yellow of the icon of a component; the mockup draws it lavender.
- Followed: The hue the catalogue gives the icon the core names (`hueOfIcon`), as the rows of the inspector of a request take it (CPT-16.21).
- Mockup: ../16-activity/assets/16.13/mockup-activity-no-longer-undoable-light-1280.png
- Built: ../16-activity/evidence/16.13/activity-no-longer-undoable-light-1280.png

### G-16.13-6
- Ticket: CPT-16.13
- Gap: "Qui" offers "Tout", "Assistant exemple", "Ce poste" and the sidebar has no card of the connected assistant, where the mockups draw "Système" and the card.
- Followed: As G-16.4-4 and G-16.4-5 follow.
- Mockup: ../16-activity/assets/16.13/mockup-activity-undo-ask-light-1280.png
- Built: ../16-activity/evidence/16.13/activity-undo-ask-light-1280.png

## CPT-16.22, deleting a channel or an appliance

### G-16.22-1
- Ticket: CPT-16.22
- Gap: The banner "Canal Événement supprimé" has no bin before its message, no ⌘Z beside "Annuler", a close button at its end, and is about 560 points wide; `Canal-supprime` draws the bin and ⌘Z, without a close button, in a banner about 340 points wide.
- Followed: The banner of every deletion of the application, unchanged (CPT-16.13 kept them as they were, G-16.13-4 for its width): ⌘Z stays the undo of the field being typed in, and the close button lets the person keep the deletion without waiting.
- Mockup: ../16-activity/assets/16.22/mockup-channel-deleted-light-1280.png
- Built: ../16-activity/evidence/16.22/channel-deleted-light-1280.png

### G-16.22-2
- Ticket: CPT-16.22
- Gap: Once Événement is deleted, Marché shows its settings and its five products under them; `Canal-supprime` draws its settings alone.
- Followed: Canaux shows the channel chosen whole, its products with its settings, as `Canaux` draws Marché; the mockup crops what the banner is about.
- Mockup: ../16-activity/assets/16.22/mockup-channel-deleted-light-1280.png
- Built: ../16-activity/evidence/16.22/channel-deleted-light-1280.png

### G-16.22-3
- Ticket: CPT-16.22
- Gap: The cases are the tests': Événement aims at 40 % and its "Forfait par pièce" shows its placeholder "0,00 €"; the refusal is Commande's, whose products the core names in the order of their names (Entremets framboise pistache first), above the products of the fixture; the sidebar counts 3 channels once one is deleted. The mockups draw Événement at 30 % with an empty flat amount, the refusal of Marché with the tart first, and 4 channels in the sidebar under a toolbar of 3.
- Followed: The ticket: Commande sells in the example data and Événement does not; the screen shows the names in the core's order, and counts as the core does (the ticket says the sidebar follows the core).
- Mockup: ../16-activity/assets/16.22/mockup-channel-deletion-refused-light-1280.png
- Built: ../16-activity/evidence/16.22/channel-deletion-refused-light-1280.png

### G-16.22-4
- Ticket: CPT-16.22
- Gap: Événement, which sells nothing, shows the search row "Vendre une recette ou un article revendu sur ce canal" under "Produits vendus sur ce canal"; `Canal-menu-supprimer` draws the empty state "Rien n'est vendu ici".
- Followed: Canaux as CPT-13.x built it, out of the ticket: the row that sells is the way to sell the first product.
- Mockup: ../16-activity/assets/16.22/mockup-channel-menu-delete-light-1280.png
- Built: ../16-activity/evidence/16.22/channel-menu-delete-light-1280.png

### G-16.22-5
- Ticket: CPT-16.22
- Gap: Appareils shows the name without an appliance above the list, the inspector of the price of the kWh, every appliance with the flame badge and the figures of the example ("Sert dans 1 recette"), and the row whose menu is open is not tinted; `Appareil-menu-supprimer` draws the list alone, an icon per appliance, other figures and the row tinted. The menus are a little narrower than the mockups'.
- Followed: Appareils as CPT-11.6 built it, out of the ticket (an appliance has no icon of its own); the menus are the `Menu` of every screen, as wide as their entries.
- Mockup: ../16-activity/assets/16.22/mockup-appliance-menu-delete-light-1280.png
- Built: ../16-activity/evidence/16.22/appliance-menu-delete-light-1280.png

### G-16.22-6
- Ticket: CPT-16.22
- Gap: The sidebar shows no pill "3" on Activité and no card of the connected assistant at its foot.
- Followed: As G-16.4-5 follows: the stage has no request waiting, and the card is not built (P-13).
- Mockup: ../16-activity/assets/16.22/mockup-channel-menu-delete-light-1280.png
- Built: ../16-activity/evidence/16.22/channel-menu-delete-light-1280.png

### G-16.22-7
- Ticket: CPT-16.22
- Gap: The menu "…" of the channel is about 220 points wide; `Canal-menu-supprimer` draws it about 264 points wide.
- Followed: The `Menu` of every screen, as wide as its entries and their keys, as G-16.22-5 follows for the menu of an appliance.
- Mockup: ../16-activity/assets/16.22/mockup-channel-menu-delete-light-1280.png
- Built: ../16-activity/evidence/16.22/channel-menu-delete-light-1280.png

### G-16.14-1
- Ticket: CPT-16.14
- Gap: The undo asked shows no request waiting (the toolbar says "Ce qui a changé, du plus récent au plus ancien", no "À valider", no pill on Activité), the lines of the day are the example data's ("Données d'exemple a mis en vente…") under the assistant's price, and the sheet and the inspector read 9,40 € to 9,70 € "du 30 nov." and six recipes; `Activite-annuler` draws one request waiting, three lines of the day, 9,10 € to 9,40 € and four recipes.
- Followed: The ticket's case (AC1 and AC2: 9,70 € from 30 November 2026 over 9,40 €, on the example data, no request asked), as G-16.13-1 and G-16.13-2 follow: the screen shows what the core writes of the journey's data.
- Mockup: ../16-activity/assets/16.14/mockup-activity-undo-ask-light-1280.png
- Built: ../16-activity/evidence/16.14/activity-undo-journey-light-1280.png

### G-16.14-2
- Ticket: CPT-16.14
- Gap: Both screens show the line "Ouverture a créé l'établissement sans nom" under the day the journeys ran (18 déc. 2026, the day of this run), between two sections "Aujourd'hui", and the sidebar no name of the venue under "Comptoir"; the mockups draw one day and "Pâtisserie exemple".
- Followed: The journeys' shell as CPT-05.10 built it: it makes the venue at its opening on the time of the system, while its clock starts on the set's today, and the example data names no venue. The application makes the venue and writes on one clock, so this shows in the journeys alone; out of the ticket. Closed for the day by the fix of the journeys' shell (branch `fix-the-venue-day-in-the-journeys`): the shell makes the venue on its own clock, at noon of its `--day` at the venue (`startup::opened_with_its_station` takes the day, `tests/journeys_shell.rs`, `the_binary_started_with_a_day_makes_the_venue_at_noon_at_the_venue_on_its_own_clock`), so its creation falls under the one "Aujourd'hui" of the set's today. Closed for the name by the decision of Bram of 2026-12-18 (`decisions.md`, "The example data names its venue", branch `example-data-names-the-venue`): the loader names the venue the core made "Pâtisserie exemple", journaled by "Données d'exemple" (`tests/load_example_data.rs`, `the_venue_made_at_the_opening_is_named_as_the_set_names_it_by_example_data_its_zone_kept`; `tests/journeys_shell.rs`, `the_binary_on_the_example_data_reads_the_venue_named_as_the_set_names_it`), so the sidebar shows "Pâtisserie exemple" under "Comptoir". The line of the creation still says "Ouverture a créé l'établissement sans nom", since the core makes every venue without a name; the change of its name by "Données d'exemple" follows it.
- Mockup: ../16-activity/assets/16.14/mockup-activity-requests-light-1280.png
- Built: ../16-activity/evidence/16.14/activity-requests-journey-light-1280.png

### G-16.14-3
- Ticket: CPT-16.14
- Gap: The requests are the journey's two, the deletion of "Pâte sucrée (copie)" ("1,2 kg par fournée, sur aucun canal.") then "Tarte amandine exemple" ("6 composants dont 2 nouveaux articles, 4 étapes."), both "Demandé à 12:00.", with "À valider 2" and the pill 2; `Activite-demandes` draws three, with "Tarte fine aux pommes" sold on 2 channels, the six prices of Grossiste exemple and "Tarte amandine" with 7 components.
- Followed: The ticket's AC3 and the core's order, the earliest asked first since CPT-16.21 (G-16.4-1, closed), as G-16.4-2 follows for the example data; the clock of the connector starts at noon of the set's today.
- Mockup: ../16-activity/assets/16.14/mockup-activity-requests-light-1280.png
- Built: ../16-activity/evidence/16.14/activity-requests-journey-light-1280.png

### G-16.14-4
- Ticket: CPT-16.14
- Gap: "Qui" offers the actors of the journey's data ("Tout", "Assistant exemple" or "Ce poste", "Ouverture", "Données d'exemple") and the sidebar has no card of the connected assistant, where the mockups draw "Tout", "Ce poste", "Assistant exemple", "Système" and the card.
- Followed: As G-16.4-4 and G-16.4-5 follow: the actors the core lists, only those that wrote, and no status card (P-13).
- Mockup: ../16-activity/assets/16.14/mockup-activity-undo-ask-light-1280.png
- Built: ../16-activity/evidence/16.14/activity-undo-journey-light-1280.png

## Acceptance of 0.2.0, the forms of an offer and of the first variants

Decided by Bram on 2026-12-18 without a mockup ([`../../decisions.md`](../../decisions.md), "The forms of an offer and of the first variants, made clearer"): each entry compares the form with the mockup it was built from.

### G-0.2.0-1
- Ticket: Acceptance of 0.2.0, the forms of an offer
- Gap: The form "Offre de Épicerie fine exemple" shows the pack in two rows, "Format" with its size and its unit (`3` `kg`), then "Contenant" with its name and the placeholder "sachet, plaque, carton…"; `Offre-modifier` draws one row "Conditionnement" of three inputs.
- Followed: A deliberate change decided by Bram at the acceptance of 0.2.0: the three inputs of one row could not be read.
- Mockup: assets/rc5/Offre-modifier.png
- Built: evidence/0.2.0/article-offers-offer-edit-light-1280.png

### G-0.2.0-2
- Ticket: Acceptance of 0.2.0, the forms of an offer
- Gap: The first offer of a new article reads "Format", its size and its unit under one label, then "Contenant"; the mockup draws one field "Conditionnement" ("pot de 1 kg"), and the sheet of 25.21 had "Taille", "Unité" and "Conditionnement" (G-25.21-5).
- Followed: A deliberate change decided by Bram at the acceptance of 0.2.0: the pack is typed with the same labels wherever it is typed.
- Mockup: assets/25.21/mockup-articles-list-new-light-1280.png
- Built: evidence/0.2.0/articles-list-new-light-1280.png

### G-0.2.0-3
- Ticket: Acceptance of 0.2.0, the forms of an offer
- Gap: "Nouvelle offre" has, under the pack, "Prix HT" and "Depuis le" (today at the venue, `30 nov. 2026`), both optional, and the core adds the offer and its first price in one write; `Article-offre` draws neither, and the offer took its price afterwards, in its prices. No unit price of the article is shown while the price is typed.
- Followed: A deliberate change decided by Bram at the acceptance of 0.2.0; the unit price is left out because no command of the core computes it for a price typed, and the screen computes nothing.
- Mockup: assets/25.21/mockup-articles-list-offer-light-1280.png
- Built: evidence/0.2.0/article-offers-addition-priced-light-1280.png, evidence/0.2.0/article-offers-addition-price-refused-light-1280.png

### G-0.2.0-4
- Ticket: Acceptance of 0.2.0, the first variants
- Gap: "Des variantes pour Farine" says in one sentence that the offer of Minoterie exemple goes into the first variant, that the other starts without an offer and that the recipes keep their price; its fields read "Variante de l'offre de Minoterie exemple" ("Variante des offres actuelles" when several offers move) and "Autre variante", with the examples "En sachet" and "En vrac", in a form 420 points wide whose labels are 168 wide. `Variante-premiere` draws "Offre actuelle" and "Nouvelle variante" in the form of 352 points.
- Followed: A deliberate change decided by Bram at the acceptance of 0.2.0: the two labels did not say they were the names of two variants; the wider labels keep the name of a supplier on two lines at most.
- Mockup: assets/rc5/Variante-premiere.png
- Built: evidence/0.2.0/articles-list-first-variant-light-1280.png, evidence/0.2.0/articles-list-first-variants-of-two-offers-light-1280.png

## Acceptance of 0.3.0-rc.1, the inspector of an article

Asked by Bram at the acceptance of 0.3.0-rc.1 (remarks CPT-7 and CPT-8 of Retouche): each entry compares the inspector with the mockup it was built from.

### G-rc3-7
- Ticket: Acceptance of 0.3.0-rc.1, CPT-7
- Gap: Under the butter's offers, one row: "Comparer les offres", then a button + ("Ajouter") whose menu holds "Ajouter une offre" and "Ajouter une variante"; `Article-comparer-bouton` draws "Ajouter une offre" and "Comparer les offres" side by side, and the acceptance of 0.1.0-rc.5 had added "Ajouter une variante" after them, the three wrapping on two lines (G-15.1-4). An article without offers keeps the button "Ajouter une offre" alone, a menu of one entry hiding its only action; an article with variants keeps "Comparer les offres" and "Ajouter une variante", its offers added from the menu "…" of each variant.
- Followed: The change Bram asked at the acceptance of 0.3.0-rc.1: the actions took several lines, and the two additions framed the comparison. The screenshot is taken natively, the menu open.
- Mockup: ../15-supplier-report/assets/15.1/mockup-article-compare-button-light-1280.png
- Built: evidence/0.3.0-rc.1/article-additions-menu-light-1280.png

### G-rc3-8
- Ticket: Acceptance of 0.3.0-rc.1, CPT-8, reopened at the acceptance of 0.3.0-rc.2
- Gap: "Prix de l'offre retenue" shows its figure, the line of its offer, how it moved and its curve without "À partir du", "Nouveau prix HT" and "Enregistrer", which `Articles` draws under the curve; each offer has "Changer le prix" first in its menu "…", which opens that form in a popover on the left of its card, as "Modifier l'offre" opens its own (`Offre-modifier`), with "Annuler" before "Enregistrer". The mockups draw no form of a price in a popover, and no menu item "Changer le prix".
- Followed: The change Bram asked at the acceptance of 0.3.0-rc.1 (decisions.md, "The price of an offer, changed from its card"): the price change belongs to the offer, whose supplier the card names, and any offer can now take a price; then, at that of 0.3.0-rc.2, the form in a popover rather than in the card (decisions.md, "The price of an offer, changed in a popover"). The screenshot of 0.3.0-rc.1 shows the form in the card; the popover is in the CI artifact.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: evidence/0.3.0-rc.1/article-prices-price-change-in-the-card-light-1280.png (rc.1); the CI artifact `component-screenshots`, article-prices-price-change-in-the-card-light-1280.png (rc.2, the popover)

### G-rc3-10
- Ticket: Acceptance of 0.3.0-rc.1, CPT-10, an article deleted with its offers
- Gap: "Supprimer l'article" on an article with offers and no recipe opens a sheet that no mockup of the article draws, "Supprimer Citron vert ?" (example) with "Ses 2 offres seront supprimées aussi.", "Annuler" and "Supprimer"; `Article-suppression-refusee` draws only the refusal for recipes, and P-16 deleted an article without a question.
- Followed: A deliberate change decided by Bram at the acceptance of 0.3.0-rc.1 ("il faut informer mais toujours autoriser de tout supprimer", decisions.md, "An article deleted with its offers"); the sheet takes the shape of `Geste-supprimer` (the red bin, the question as its title, what goes with it, "Annuler" then "Supprimer" in red).
- Mockup: assets/25.21/mockup-articles-list-deletion-refused-light-1280.png
- Built: the CI artifact `component-screenshots`, articles-list-deletion-asked-light-1280.png

### G-rc3-9
- Ticket: Acceptance of 0.3.0-rc.1, CPT-9, the refusal of the deletion of an article recipes use
- Gap: The sheet "Beurre doux 82 % ne peut pas être supprimé" says what to do after the count, "Ces 6 recettes l'utilisent. Retire-le de ces recettes, ou remplace-le, puis supprime-le.", and names the recipes as tags side by side that wrap, each a link to its recipe; `Article-suppression-refusee` draws "Ces 6 recettes l'utilisent." and one tight line per recipe with its chevron. The sheets of a channel, of an appliance and of a supplier, drawn by the same component, show their tags the same way.
- Followed: A deliberate change decided by Bram at the acceptance of 0.3.0-rc.1: nine lines with chevrons did not say what to do and took the height of the window.
- Mockup: assets/25.21/mockup-articles-list-deletion-refused-light-1280.png
- Built: the CI artifact `component-screenshots`, articles-list-deletion-refused-light-1280.png

### G-rc3-6-1
- Ticket: Acceptance of 0.3.0-rc.1, CPT-6, the unit an article is dosed in
- Gap: In the sheet "Doser … en …", the rows of "Recettes" show the name of the recipe and its quantity without the badge of its category; `Dosage-convertit` and `Dosage-poids-manquant` draw each recipe with its icon in the hue of its category.
- Followed: The preview of the core names the recipe of each line by its identifier, not its category nor its icon, which Recipes would have to give the use case through its port for a badge alone; the rows keep their order, their title and what is said under them, as drawn. To close with the next change of the port of the recipes that hold an article.
- Mockup: assets/rc3/mockup-dosage-convertit-light-1280.png
- Built: evidence/0.3.0-rc.1/article-offers-dose-converts-light-1280.png

### G-rc3-6-2
- Ticket: Acceptance of 0.3.0-rc.1, CPT-6, the unit an article is dosed in
- Gap: Activité says the change "Dosage de Œufs exemple : grammes → pièces", where the note of `Dosage-fait` says "grammes, puis pièces".
- Followed: The arrow of the plan Bram accepted ("Dosage de X : grammes → pièces"), which reads as the other changes of a value in Activité.
- Mockup: assets/rc3/mockup-dosage-convertit-light-1280.png
- Built: the CI artifact `component-screenshots`, article-offers-dose-done-light-1280.png

### G-rc3-6-3
- Ticket: CPT-6 follow-up decided by Bram on 2026-12-23, the invoices still to review in the sheet "Doser … en …"
- Gap: The sentence under "Factures à relire", "Elles restent à relire : chaque ligne est vérifiée de nouveau à l'enregistrement.", is written small and muted; `Dosage-factures` writes it in the text of the sheet.
- Followed: The sentence under "Ce que ça change" of the same sheet, which the build writes small and muted, so that the two parts read alike.
- Mockup: assets/rc3/mockup-dosage-factures-light-1280.png
- Built: the CI artifact `component-screenshots`, article-offers-dose-invoices-light-1280.png

### G-rc3-6-4
- Ticket: CPT-6 follow-up decided by Bram on 2026-12-23, the change of a dose asked by the assistant
- Gap: No mockup draws the inspector of a change of dose asked as a request: the built one shows "Dosage en pièces demandé par …", then "Poids", "Offres", "Recettes", "Emballages", "Factures à relire" and "Ce que ça change", each a section of lines, and "Validée, le changement de dosage s'annule ici.".
- Followed: The sheet `Dosage-convertit` and `Dosage-factures` said in the sections of the inspector of a request, as the inspector of a merge says its preview.
- Mockup: assets/rc3/mockup-dosage-convertit-light-1280.png
- Built: the CI artifact `component-screenshots`, activity-request-dose-light-1280.png

## Acceptance of 0.3.0-rc.2

Asked by Bram at the acceptance of 0.3.0-rc.2 (remarks of Retouche): each entry compares the screen with the mockup it was built from.

### G-rc3-13
- Ticket: Acceptance of 0.3.0-rc.2, CPT-13, what a rise changed in the inspector of an article
- Gap: Each line of "Ce que la hausse a changé" shows the name of the recipe on a line of its own, as wide as the inspector, and under it its detail at the start and its cost before, struck through, then its cost after at the end; `Article-hausse` draws the name and its detail at the start and the two costs beside them, on the same line. "Enregistré par", in "D'où vient ce prix", keeps its width, who recorded the price wrapping beside it.
- Followed: The change Bram asked at the acceptance of 0.3.0-rc.2: in the inspector, beside the two costs, a name was cut to a word a line and ran over the cost before, as "Enregistré par" ran under who recorded the price.
- Mockup: ../15-supplier-report/assets/15.2/mockup-articles-price-rise-light-1280.png
- Built: the CI artifact `component-screenshots`, article-price-rise-names-on-their-line-light-1280.png

### G-rc3-14
- Ticket: Acceptance of 0.3.0-rc.2, CPT-14, Canaux without a channel
- Gap: Canaux without a channel shows, under its toolbar, three badges (a cup, a bag, a shop), "Pas encore de canal de vente", one sentence on what a channel is and "Nouveau canal", which opens the sheet of the toolbar; no mockup draws Canaux without a channel. `Rentabilite-canal-vide` draws a channel without a product.
- Followed: The change Bram asked at the acceptance of 0.3.0-rc.2 (decisions.md, "A list that holds nothing says so"), built as the empty states of `Recettes-vide` and `Fournisseurs-vide`.
- Mockup: assets/25.22/mockup-suppliers-list-empty-light-1280.png
- Built: the CI artifact `component-screenshots`, profitability-channels-no-channel-light-1280.png

### G-rc3-29
- Ticket: Acceptance of 0.3.0-rc.2, CPT-29, the lists that hold nothing
- Gap: Factures without an invoice shows two badges (a receipt, a camera), "Pas encore de facture", one sentence on reading or dropping a file and "Lire une facture", which opens the open panel as the toolbar's does; a supplier or a search that keeps no invoice says "Aucune facture ne correspond." in place of the table. Rapport without a supplier shows the badge of a supplier, "Pas encore de fournisseur", one sentence and "Voir les fournisseurs" in place of its sections. "Lignes" of an invoice read without a line says "Aucune ligne n'a été lue sur ce fichier.", "Ce qui s'achète ici" of a supplier without an offer "Aucune offre chez ce fournisseur pour l'instant.", "Offres" of a comparison without an offer "Aucune offre pour l'instant.". `M5-factures`, `Rapport-fournisseur`, `Rapport-un-fournisseur` and `Article-comparer-offres` draw these screens full; no mockup draws them empty.
- Followed: The change Bram asked at the acceptance of 0.3.0-rc.2 (decisions.md, "A list that holds nothing says so"): Factures showed the head of its table alone. The screens take the empty state of `Recettes-vide`, the sections the muted sentence of the inspector of an article.
- Mockup: assets/25.22/mockup-suppliers-list-empty-light-1280.png
- Built: the CI artifact `component-screenshots`, invoices-no-invoice-light-1280.png, supplier-report-no-supplier-light-1280.png, invoice-no-line-light-1280.png, supplier-report-supplier-without-offer-light-1280.png, article-no-offer-light-1280.png

### G-rc3-18
- Ticket: Acceptance of 0.3.0-rc.2, CPT-18, the window that says Comptoir is up to date
- Gap: The window of an update is as high as what it says, its width kept at 540: up to date, it is the icon, the title, the text and "OK" alone, 110 wide, under the text at its right end, as an alert of macOS lays them out, with no blank under them; it grows with the notes of an update found. `Mise-a-jour-proposee` draws the window 540 wide with its notes and its two buttons; no mockup draws it up to date, and the window was 262 high whatever it said, "OK" 180 wide as "Installer et redémarrer".
- Followed: The change Bram asked at the acceptance of 0.3.0-rc.2 (decisions.md, "The window of an update as an alert"). The stage keeps the window at the size of `tauri.conf.json`: its screenshot shows the page above the size it asks, which the test reads.
- Mockup: assets/25.29/mockup-update-offer-light-1280.png
- Built: the CI artifact `component-screenshots`, update-notes-up-to-date-alert-light-540.png

### G-rc3-34
- Ticket: Acceptance of 0.3.0-rc.2, CPT-34, "Le changement" in the inspector of Activité
- Gap: A component added to a recipe or removed from it is one row of "Le changement", what it is with its quantity ("bicarbonate alimentaire, 4 g", example), struck through and muted when removed, "Ajouté" or "Retiré" under it, with no value at its end; any other row keeps its title whole, its change beside it while both hold on one line, else under it at the end of the row. `Activite-annuler` draws a row per value, its change beside its title on the same line.
- Followed: The change Bram asked at the acceptance of 0.3.0-rc.2 (decisions.md, "The change of a component, in one row"): the change took the room of the title, cut after a few letters, and a component removed was said twice, by its article and by its quantity.
- Mockup: ../16-activity/assets/16.13/mockup-activity-undo-ask-light-1280.png
- Built: the CI artifact `component-screenshots`, activity-undo-component-removed-light-1280.png, activity-undo-component-changed-light-1280.png

### G-rc3-35
- Ticket: Acceptance of 0.3.0-rc.2, CPT-35, the settings of the venue in Réglages
- Gap: Built on the proposals of CPT-35, with these differences. On Établissement: the sentence of a value to come says its days as the core writes them for the history ("Le taux horaire passe à 22,00 € à partir du 1er janv. 2027.", example) where the proposal writes "le 1er janv. 2027"; every charge carries the badge of a house, Électricité too, a charge having no icon of its own, and a row says under its name only the amount to come or the amount before, the notes of the proposal ("hors appareils : éclairage, froid", "téléphone, logiciels") being no data of a charge; the amount of "Changer à partir d'une date" has no label "Période" over the switch nor the placeholder "0,00 €", as the form of a charge had them before; "Nouvelle charge" opens its form in the inspector, which no proposal draws; after a deletion the selection goes back to the first charge; ⌘, opens Réglages on the pane it shows, only "Modifier dans les Réglages" opens it on Établissement. In Réglages: the row of "Heures de production" says the core's sentence of the hours, longer than the proposal's; the window keeps the size of `tauri.conf.json`, 600 by 520, so its pane scrolls under the tabs where the proposal draws a window as high as the pane, and a sheet opens from the top of the window, there being no toolbar of the main window above it; the hint of the time zone is said in its row and not to assistive technology as the description of its pop-up.
- Followed: The change Bram asked at the acceptance of 0.3.0-rc.2 (decisions.md, "The settings of the venue in Réglages"), with the five recommendations he accepted. The data and the writes are the core's as before: no command was added but the pane of `open_settings`.
- Mockup: ../../design/prune-a/proposals-cpt35/Etablissement-charges-light-1280.png, ../../design/prune-a/proposals-cpt35/Etablissement-vide-light-1280.png, ../../design/prune-a/proposals-cpt35/Appareils-kwh-resume-light-1280.png, ../../design/prune-a/proposals-cpt35/Reglages-etablissement-light-1280.png
- Built: the CI artifact `component-screenshots`, profitability-venue-default-light-1280.png, profitability-venue-empty-light-1280.png, profitability-appliances-default-light-1280.png, settings-venue-default-light-600.png

### G-rc3-45
- Ticket: Acceptance of 0.3.0-rc.3, CPT-45, a missing weight in the table of Articles
- Gap: The table says a missing weight "Poids manquant", whichever weight it is, its whole text ("Poids d'un litre manquant", "Poids d'une pièce manquant") under the pointer and to assistive technology; the inspector says it whole, as before. The column Article keeps room for about twenty characters of the name beside its badge, and a tag of the column Prix is never wider than its bound, cut with an ellipsis past it, its whole text under the pointer. `Articles` draws every reason in its tag whole ("Aucune offre"); no mockup draws a missing weight in the table.
- Followed: The change Bram asked at the acceptance of 0.3.0-rc.3 (decisions.md, "A missing weight in the table of Articles"): with "Poids d'un litre manquant" in the column Prix, the column Article narrowed to a few letters of the name.
- Mockup: assets/25.20/mockup-articles-list-default-light-1280.png
- Built: the CI artifact `component-screenshots`, articles-list-missing-weight-light-1280.png
