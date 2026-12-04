# Open questions

What is still open, one line each with what it blocks. A question leaves this file when it is decided; the decision goes to [`decisions.md`](decisions.md).

The column "First answer" holds what Bram said in the catalog discussion of 2026-11-30. It is an input for a lot, not a decision yet. The questions of lots 1 to 6 were decided on 2026-11-30 and left this file. The choices that the mockups of the redesign, of the later milestones and of the future ideas had to make are asked in lots 12, 13 and 14 on the decision board (private, [`framing.md`](framing.md)), not repeated here.

| Question | Blocks | First answer |
|---|---|---|
| What does the forecast hold, and in which form is it exported? | M4 | Income statement, cash plan, break-even, scenarios; Excel export |
| Are sales volumes needed (typed, imported, from a till), and which till? | The domain, a possible till integration | The till is not chosen, to choose together; real sales are sorted "later" |
| Which VAT rates apply per product and per channel, and does the business start without VAT? | The first real figures; to confirm with the accountant | Rates are typed, the tool decides none (Q-311) |
| Which appliances are the main ones, and what are their powers and the price of the kWh? | The first real figures | Typed for the venue (Q-107) |
| The change journal keeps personal data (the names and notes of suppliers today, their contacts later) in a table that refuses deletion. Who may erase an entry on a person's request, what does an erased entry still show, and how long are entries kept? Technically it goes through a new migration that replaces the triggers, the erasure itself journaled | The first deployment with real people's data | |
| The cost per unit of a recipe yielding pieces with a noun ("8 parts") reads "/ pièce" today, since the noun is kept in the plural; the mockup writes "0,62 € / part" for the flan but "/ pièce" elsewhere. The batch shows the noun as it is kept too, so a batch of one piece reads "1 parts". Should the noun be kept in the singular too, to read "/ part" and "1 part"? | Nothing; the next lot of choices on the screens | |
| Since CPT-23.6 a Purchasing form, and since CPT-23.9 a Recipes form, says one refused field at a time, the first the core refuses in the order of the form's fields (the domain refuses one field at a time), where the screen used to say every bad field at once. Should the core answer every refusal of a form at once, a change of the aggregates of Purchasing and Recipes and of their use cases? | Nothing; the next lot of choices on the screens | |
| The popover of the category of a recipe lists the categories only, as the mockup does: a recipe put in a category cannot be taken out of every category from the screen. Should the popover offer "Sans catégorie"? | Nothing; the next lot of choices on the screens | |
| Where does the synchronisation server run, with its address, its secrets and the backups of its data? | The synchronisation milestone | A server run by whoever deploys it |
| Does an article record its allergens, drawn to its recipes, or does the person tick them on the recipe, and are traces ("peut contenir") recorded? | Milestone AL (decisions.md, "The order of the milestones after M1"); asked in lot 13 | Bram wants them on paper (decisions.md, "The technical sheet on paper, and the allergens") |
