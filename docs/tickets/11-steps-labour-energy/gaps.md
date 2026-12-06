# The gaps of the labour and energy screens with their mockups

Every gap between a screen of epic 11 and its Prune A mockup that a ticket could not or should not
close. Each follows Claude's recommendation for now, and Bram reviews them all at the acceptance of
the milestone, where he may reverse any ([`../../decisions.md`](../../decisions.md), "The gaps of
the redesign follow the recommendation"). Each entry names the mockup and the screenshot of what was
built, both under this folder, which the page of the gaps shows side by side.

Format of an entry, read by the script that draws the page: a heading `### G-<ticket>-<n>`, then
the lines `- Ticket:`, `- Gap:`, `- Followed:`, `- Mockup:` and `- Built:`.

## CPT-11.6, Appareils

### G-11.6-1
- Ticket: CPT-11.6
- Gap: The mockup lists the appliances in an order of its own, "Four ventilé" first and "Cellule de refroidissement" last; the screen lists them in the order of their names, "Batteur mélangeur" first, as the core answers them, and so does the menu of "Relier à un appareil".
- Followed: Keep the order of the names, which the core gives and which finds an appliance among many, as G-12.9-1 follows for the charges; a new appliance takes its place by its name.
- Mockup: assets/11.6/mockup-appliances-default-light-1280.png
- Built: evidence/11.6/appliances-default-light-1280.png

### G-11.6-2
- Ticket: CPT-11.6
- Gap: The mockup draws a flame, a pot, a blender and a snowflake on the four appliances; every appliance shows the flame on the signal hue.
- Followed: An appliance has no icon of its own, so every appliance carries the flame, the icon of an appliance's time in a step; an icon chosen per appliance would be a field of the core first, as G-12.9-2 says of a charge.
- Mockup: assets/11.6/mockup-appliances-default-light-1280.png
- Built: evidence/11.6/appliances-default-light-1280.png

### G-11.6-3
- Ticket: CPT-11.6
- Gap: The mockup of the link (`Rentabilite-appareil-relier`) draws the callout without its sentence, the list without the form of a new appliance and the inspector without the new price and the computation, which the mockup of the screen (`Appareils`) draws and the ticket asks for; the screen keeps them under the open menu.
- Followed: Keep every part in every state, as the ticket's scope and the mockup of the screen give them, as G-12.4-2 follows for the sheet of a setting.
- Mockup: assets/11.6/mockup-appliances-link-light-1280.png
- Built: evidence/11.6/appliances-link-light-1280.png

### G-11.6-4
- Ticket: CPT-11.6
- Gap: The menu of the appliances drops 6 points under "Relier à un appareil", its start on the start of the button, where the mockup draws it 20 points further left and 9 points higher, over the foot of the button; the button shows the outline of a trigger open, where the mockup draws it pressed without its border.
- Followed: The menu of `packages/ui`, placed and drawn as every menu of the application, as Prune A's `Menu` drops under its trigger.
- Mockup: assets/11.6/mockup-appliances-link-light-1280.png
- Built: evidence/11.6/appliances-link-light-1280.png

### G-11.6-5
- Ticket: CPT-11.6
- Gap: The sidebar shows no status card and no pill on Activité, and its entries stand 32 points apart where the PNG of the mockup puts them 34 apart.
- Followed: As G-12.4-4 follows: no status card (P-13), the pill of Activité with the requests to validate in M3, the spacing of Prune A's tokens. The "4" beside Appareils is shown, from the core.
- Mockup: assets/11.6/mockup-appliances-default-light-1280.png
- Built: evidence/11.6/appliances-default-light-1280.png

## CPT-11.11, the appliances of the venue in the reading of a photo

### G-11.11-1
- Ticket: CPT-11.11
- Gap: The mockups draw the steps and the category without a mark; the draft keeps the sparkles before every value the reading proposed in the place of what the sheet writes, the category's included, and "Lu « … »" in italics under each component.
- Followed: Mark what the reading interpreted and keep what was read in sight, as G-rc5-10 and G-25.23-4 follow; the line of a step says the appliance of the venue the reading named under it, as drawn.
- Mockup: assets/11.11/mockup-photo-appliances-light-1280.png
- Built: evidence/11.11/recipe-photo-appliances-light-1280.png

### G-11.11-2
- Ticket: CPT-11.11
- Gap: The draft has the three fields of the yield and an ✕ at the end of each component, which the mockups do not draw, so the steps stand 70 points lower and the buttons of the sheet are under its edge, the sheet scrolling inside.
- Followed: As G-25.23-5, G-25.23-6 and G-25.23-7 follow: three fields as in the sheet of a new recipe, the ✕ of the flow of CPT-24.9, the scroll accepted.
- Mockup: assets/11.11/mockup-photo-appliances-light-1280.png
- Built: evidence/11.11/recipe-photo-appliances-light-1280.png

### G-11.11-3
- Ticket: CPT-11.11
- Gap: The photo is the example sheet of the component tests, a cake on lined paper, where the mockups draw the brioche handwritten; "Changer de photo" is a text button where the mockups draw it outlined.
- Followed: The photo of the tests stands for any photo, as in CPT-25.23; the read draft, its components and its steps are those of the mockups. The button is the draft's of CPT-25.23.
- Mockup: assets/11.11/mockup-photo-appliances-light-1280.png
- Built: evidence/11.11/recipe-photo-appliances-light-1280.png

### G-11.11-4
- Ticket: CPT-11.11
- Gap: The menu lists the appliances in the order of their names, "Batteur mélangeur" first and highlighted, where the mockup puts "Four ventilé" first; it opens above "Four à sole 20 min" with its end on the end of the name, where the mockup draws it 46 points further right; the name open shows the pressed ground of a text trigger, where the mockup draws a ring of 2 points inside.
- Followed: The order of the names, as G-11.6-1 follows for the same menu on Appareils, and the menu of `packages/ui` placed and drawn as every menu of the application, as G-11.6-4 follows.
- Mockup: assets/11.11/mockup-photo-appliance-link-light-1280.png
- Built: evidence/11.11/recipe-photo-appliance-link-light-1280.png

### G-11.11-5
- Ticket: CPT-11.11
- Gap: The sentence "Les appareils lus sont ceux de l'établissement…" shows only while a step names an appliance the venue does not have; the mockups draw it in that state alone.
- Followed: Say it only when it explains a mark on the screen, so that a draft whose appliances are all the venue's says nothing of it.
- Mockup: assets/11.11/mockup-photo-appliances-light-1280.png
- Built: evidence/11.11/recipe-photo-appliances-light-1280.png

### G-11.11-6
- Ticket: CPT-11.11
- Gap: Behind the sheet, the sidebar shows no name of the venue, no status card and no pill on Activité, the toolbar holds "Main d'oeuvre" where the mockup holds "Marge sur Salon de thé", and the counts are those of the stage.
- Followed: The frame of the stage behind the sheet, as G-11.6-5 follows; none of it belongs to this ticket.
- Mockup: assets/11.11/mockup-photo-appliances-light-1280.png
- Built: evidence/11.11/recipe-photo-appliances-light-1280.png
