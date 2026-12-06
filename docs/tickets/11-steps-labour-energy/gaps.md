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
