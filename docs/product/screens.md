# Screens

The screens of the first milestone and the rules they share, decided in lot 4 on 2026-11-30 (Q-401 to Q-416). The mockups are HTML files in [`../../mockups/`](../../mockups/), validated by Bram; a screen is mocked up before it is built.

## Navigation

Four entries, which hold in a phone's bar: Recipes, Purchasing, Profitability, Activity. An entry appears with its first screen: Recipes, Purchasing and Activity (read only, Q-801) in M1, Profitability in M2 (Q-705). Since 2026-12-02 there is no sign-in, no account and no authorisation of an assistant ([`../decisions.md`](../decisions.md), "A desktop application"): their screens below are those of the mockups, not built.

| Entry | Screen | Holds |
|---|---|---|
| | Sign-in | E-mail and password |
| Recipes | List of recipes (home) | Every recipe with its cost and its margin rate on one channel, chosen with a selector. On top: recipes under their target and recipes whose cost is incomplete |
| Recipes | Recipe page | Two modes. Reading: the technical sheet, for the tablet and for print, without the costs. Editing: components typed in a table, steps, yield, with the cost recomputed beside |
| Purchasing | Articles and offers | Ingredients, packaging and resold articles, their offers, their dated prices, the preferred offer |
| Purchasing | Suppliers and supplier report | List per supplier, comparison of offers for one article, evolution of prices |
| Profitability | Channels | The channels, their VAT rates, their flat amount per piece |
| Profitability | Settings of the venue | Fixed charges and appliances; the name, the time zone, the VAT, the target hourly rate, the production hours and the price of the kWh are given in Réglages, Établissement, and summed up there (CPT-35) |
| Activity | Activity | Requests of the assistant to validate on top, then the journal of changes with undo. A counter in the navigation signals a pending request |
| | Account and connected assistants | Password, assistants authorised through OAuth and the removal of their access. In M1 (Q-702) |
| | Authorisation of an assistant | Which assistant asks for access, what it will read and change, authorise or refuse (Q-703) |

## Shared rules

- The full cost is always broken down: material, labour, energy, share of the workshop, costs of the channel. Three switches of Réglages remove labour, energy or the share of the workshop from the total and from the margin, each still shown "hors du coût", gathered under the total behind a button closed until asked, and no subtitle repeats what is left out; the material always counts.
- The home screen is cards grouped by category, with a group "À regarder" on top.
- On the recipe page, channels are side by side, one column per channel where the recipe is sold.
- An incomplete cost is shown, marked incomplete, with the list of what is missing and a link to complete it.
- A light and a dark appearance, the window following the system or held in one by a setting; macOS 10.13 stays light (decisions.md, "The redesign on Prune A, lot 12", P-1). Plain CSS with design tokens, shared by the mockups and the application.
- Components are a package of our own on accessible unstyled primitives.
- Texts are in French, in a catalog of texts, with the words of [`glossary.md`](glossary.md).

## Visual direction

Direction J "Carte" in its plum palette, chosen by Bram on 2026-11-30 (Q-412): a side navigation, one card per recipe grouped by category, a bar with a tick at the target, a large margin rate coloured by its state. The reference mockup is [`../../mockups/directions.html`](../../mockups/directions.html); its tokens are the starting point of the design tokens. The teal and ink palettes and the directions A and C stay in the file as the alternatives that were not kept.

What Bram refused on the way, so it is not tried again: A alone ("très lisible, mais trop simple"), C ("peut-être trop childish"), a warm stone and green mix ("trop IA"), recolourings of A ("trop coincé, trop straight"), and directions that change the shape of the screen much further, a menu board, till receipts, coloured tiles ("trop trop loin").

## Mockups of M1

[`../../mockups/m1.html`](../../mockups/m1.html), written on 2026-11-30 and validated by Bram the same day, after ten versions (Q-603). Nine views: sign-in (in its error state), the list of recipes, the recipe page in editing and as a technical sheet, the articles, one article with its offers and its dated prices, the suppliers, the account with its connected assistants, and the authorisation of an assistant.

What the mockups settle beyond the decisions, for Bram to confirm with them:

- In M1 a recipe card shows the material cost only; the price, the margin and the tick at the target come in M2.
- Purchasing has two tabs, Articles and Suppliers; the account is reached from the bottom of the side navigation.
- A supplier is a name and a note.
- The authorisation page lists what the assistant can and cannot do in M1: it reads, creates and changes; it deletes nothing.
- The technical sheet shows the quantities on the left and the numbered steps on the right.

The tokens are the `:root` block at the top of the file; CPT-03.2 moves them to `packages/ui` unchanged.

Bram, 2026-11-30, on the first version: not convinced by the recipe page in editing, the technical sheet and the article, without knowing why. Claude's reading, to confirm: those three were forms in boxes with capital labels, and had lost what the list of recipes has. Their second version puts the facts of the object in its header, makes each component or offer a line of its own with a coloured edge, shows the cost in a bar split by component and the price with its curve, and gives the technical sheet a band and two columns, the bases to prepare and what is weighed.

Bram, the same day, on that second version: views 3 and 4 still not right, then "trop différent", then the cause: "il manque peut être un peu d'images, icones, couleurs", and "ça vaut pour tout en fait, c'est un peu triste". Third version, on every view: each category of recipe and each type of article has a colour and an icon, carried by a badge on cards, lines, tiles, headings and the navigation. The recipe page in editing takes Toby's principle (what can be added on the left, the recipe and its cost on the right); the technical sheet is the same page without the left column nor the costs. The icons are Lucide (ISC licence), inlined in the mockup; the icon library of the application is chosen under the dependency rule in the ticket of the first components.

Bram, the same day, on the third version: "Bien mieux !", with two remarks. The list of recipes scrolls too long and he wants no table: it now has filter chips per category, one for the recipes to complete, and compact cards on one line each. And the recipe page lacks its steps: the mockup now shows them, under the components in editing and as a numbered method on the technical sheet. Steps were placed in M2 by Q-601; showing them in M1 means moving the steps as text with their times into M1 and keeping the labour and energy computed from them in M2. Bram agreed the same day: steps and their times are in M1 (docs/decisions.md, "Steps in the first slice").

Bram's remarks on the fourth version, 2026-11-30, all applied in the mockup: a recipe's name has its own row on a card, so a long name does not wrap around the cost; on the recipe page the components are on the left with the field to add one under them, the cost and the steps on the right; the type filter of that field is a row of chips, not tiles; every component and every step has its bin, a step moves by its handle, and the recipe is duplicated or deleted from its header; a deletion can be undone from a banner shown for a few seconds. A view shows the printed technical sheet: an A4 page in black on white, quantities on the left, the method on the right, no cost.

Two things the mockup adds that no decision covered, for Bram to confirm: duplicating a recipe, and the undo banner after a deletion.

Bram, on the fifth version: the cards of the list of recipes were still wrong, "trop de différences, trop d'espace libre parfois", and the printed sheet had to be prettier. The list is now one grid of identical tiles, the same size and the same construction (category on top, name, then batch and material cost), following each other without a row per category; the chips filter. The printed sheet keeps the icon of the category, the times as pills with their icons and numbered steps, on light grounds that stay readable in black and white.

Bram, on the sixth version: grouping by category was good after all ("regroupé par type quand même c'était bien"), one category per line ("1 catégorie par ligne"), and the printed sheet had too much space around it and may run over several pages. Final shape of the list: one line per category under its heading, tiles of one fixed size (the name, then the batch and the material cost; an incomplete recipe shows its alert in place of the batch), chips to filter. The printed sheet has narrow margins and large type, and a long recipe continues on a second page.

Bram, on the seventh version: a real step is several sentences, not four words, so the method cannot sit in a narrow column; and the "Incomplet" pill cut the cost on a tile. The example now has steps of two or three sentences. On the technical sheet and on paper the quantities take a narrow column and the method a wide one; in editing the steps are under the components and the cost, across the full width. On a tile the incomplete signal is a badge in the corner, and the cost never shrinks.

Bram, on the eighth version: the recipe page in editing was badly laid out once the steps took the full width, which is to keep; and the actions Dupliquer and Supprimer belong on the right with the mode switch, possibly in a contextual menu. Final layout of that page: the header carries the name and the facts on the left, the mode switch and a "…" menu (duplicate, delete) on the right; then two columns of equal weight, the components with the field to add one, and the cost with what each component weighs; then the steps across the full width. The proposals of the field and the menu open over the page.

Added after the validation, with the decision to recover a password by e-mail: two pages in the form of the sign-in screen, the request of a recovery and the choice of a new password (views 1 bis and 1 ter), validated by Bram the same day: "Ok pour les deux pages".

Added after framing lot 8, shown to Bram with their tickets: the Activity page in reading (view 7 bis, CPT-09.3) and the popover that chooses and creates a category (view 3, the chip of the category, CPT-07.13). The chip Emballages left the proposals of components: packaging belongs to the channels.


## Mockups of M2

[`../../mockups/m2.html`](../../mockups/m2.html), written on 2026-12-01 and validated by Bram the same day: "Oui, validée" (Q-603). Seven views: the list of recipes with the margin, the recipe page in editing with the full cost and its channels, a recipe whose cost is incomplete, and the three tabs of the new entry Profitability (channels, venue, appliances), plus the authorisation of an assistant, whose list of what it reads grows. The technical sheet and its printed page do not change: they stay without costs. The example data are those of M1, carried on with three changes (the lime gets a price, the entremets gains a gelatine without a price, a lemonade is resold; CPT-14.9): a target hourly rate of 20 EUR, 115 hours of production a month, 1 035 EUR of fixed charges, a workshop at 9 EUR an hour, a kWh at 0,25 EUR, invented VAT rates.

The choices that are Bram's were framing lot 10 (Q-1001 to Q-1010), decided on 2026-12-01: Bram followed every recommendation, and the mockup shows them. The smaller choices Claude made to draw the screens, confirmed with the mockup:

- Profitability opens on three tabs, Channels, Venue and Appliances; the appliances leave the settings of the venue for a tab of their own.
- On the list of recipes a tile keeps one fixed size and gains a bar (the price excluding tax, the full cost in dark, the tick at the target), the cost, the price including tax and the margin rate with one decimal. A recipe not sold on the channel chosen shows its cost and "Pas vendue ici"; a base shows its cost per kilogram.
- A recipe to look at appears in the group "À regarder" and also stays in its category. The group follows the channel chosen: under the target of that channel, or a cost incomplete whatever the channel.
- A recipe is sold on a channel when it has a price there. On its page each channel it is sold on is a card with its price, VAT, price excluding tax, cost of the recipe, packaging, flat amount, full cost, margin, margin rate and, under the target, the price that would reach it. The cards show two side by side; with more, the arrows at the end of the title line move them one card at a time, beside where they stand ("1 et 2 sur 3"), and one card alone keeps half the row. The channels where it is not sold are named on one line under the cards ("Pas vendue en Événement."), with "Lui donner un prix" for each (CPT-43 of the acceptance of 0.3.0-rc.3). From CPT-33.4, each sale is one line of its card, its price, its margin and its margin rate, which unfolds to the rest, and the cards follow each other two by row without arrows.
- A price, a VAT rate and a packaging are changed on the recipe page and on the page of the channel, which lists every product sold there, what is under its target or incomplete first.
- The minimum price is shown including tax, rounded up to the cent.
- The full cost is split in four, material, labour, energy and share of the workshop, each with what it is made of; the costs of a channel are added in its card. With the labour removed, its line stays visible, struck through.
- An incomplete cost reads "au moins", its margin rate "au plus", in amber.
- A step shows what its times cost; the appliance of a step is chosen among those of the venue, and a name typed in M1 that matches none is listed on the Appliances tab, to link or to create, and makes its recipes incomplete.
- A missing setting of the venue (target hourly rate, production hours, price of the kWh) makes every recipe incomplete the same way.
- A fixed charge is typed per month or per year, and shown per month.
- The venue has its name, its time zone (until now configuration values) and whether it is subject to VAT on the Venue tab. Since the acceptance of 0.3.0-rc.2 they are given, with the target hourly rate, the production hours and the price of the kWh, in Réglages, on its tab Établissement; Établissement and Appareils sum them up with "Modifier dans les Réglages" (decisions.md, "The settings of the venue in Réglages").
- An article resold as it is costs its purchase price, plus the packaging and the flat amount of the channel; no labour and no share of the workshop.
