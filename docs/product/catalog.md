# Feature catalog

Every feature idea, grouped by area, each with its state: idea, framed, in a milestone, or dropped with its reason. The roadmap takes from this catalog; an idea never leaves it silently.

Nothing is framed yet. The ideas below come from what Bram said on 2026-11-30, from a competitor analysis kept in the private archive and from the catalog discussion of 2026-11-30, where Bram sorted them; the areas are provisional until lot 1.

The column "Sorting" holds Bram's sorting of 2026-11-30. It is an input for framing, not a milestone:

- **first**: counts from the start.
- **later**: wanted, secondary for now.
- **parked**: set aside for now, an idea to make precise and to discuss again.
- **not sorted**: not discussed yet.

## Context of the sorting

What Bram said on 2026-11-30, which explains the sorting:

- The target is a small tea room and pâtisserie: home-made pastries, teas and coffees, sold through several channels (the tea room, orders, markets).
- Everything in pastry is home-made by a pastry chef who works mostly alone, and who is the user.
- The forecast ("prévisionnel") is wanted early, built on the costs.
- The main worry is order: recipe sheets, supplier data, comparisons, costs, steps and margins, all clear in one place.
- AI assistance is at the heart of the product.
- Automation is welcome wherever it removes manual entry, hardware included (NFC reader, barcode scanner, label printer, temperature probe): "si on peut automatiser des choses c'est chouette".
- No access for an accountant for now; an Excel export is probably enough.
- The till ("caisse") is not chosen yet; it is to choose together. On 2026-12-04 Bram leaned to SumUp, outside Comptoir, which imports its export.

## Margins and costs

| Idea | State | Sorting | Source |
|---|---|---|---|
| Recipe sheets ("fiches recettes") with the cost of their ingredients | idea | first | Bram, 2026-11-30 |
| Labour in the cost of a recipe, at a target hourly rate for the owner's own work | idea | first | Bram, 2026-11-30 |
| Energy, rent and other charges in the cost, up to the full cost ("coût de revient complet") | idea | first | Bram, 2026-11-30 |
| Steps of a recipe with their durations (work time, oven time, resting time), used to compute labour and energy | idea | first | Catalog discussion |
| Margin of each recipe against a target, and the minimum price that reaches it | idea | first | Competitor analysis |
| Preparations reused in recipes, with their yield, nested for layered pastry (a base, a cream, a glaze, an assembly) | idea | first | Competitor analysis |
| Margin and selling price per channel (tea room, market, order, event), with the costs proper to the channel | idea | first | Catalog discussion |
| Comparison of two versions of a recipe | idea | first | Catalog discussion |
| Grocery ("épicerie"): products bought and resold as they are, with their margin | idea | first | Catalog discussion |
| Cost per cup of teas and coffees (weight of leaves, milk, sugar): a drink is a recipe of one cup, in a category Boissons, with its full cost and its margin per channel | in milestone M2 (decisions.md, "The drinks in milestone M2") | first | Catalog discussion |
| Set menus ("formules") made of recipes | idea | later | Competitor analysis |
| Tracking of the time really spent, to correct the times of the recipes | idea | later | Catalog discussion |
| Record of competitors' prices, to place one's own | dropped: not important, there will not be much competition (Bram, 2026-11-30) | | Catalog discussion |

## Suppliers and purchases

| Idea | State | Sorting | Source |
|---|---|---|---|
| Supplier report ("rapport fournisseur") | idea | first | Bram, 2026-11-30 |
| Purchase prices with their history and their source | idea | first | Competitor analysis |
| Comparison of suppliers for the same ingredient | idea | first | Catalog discussion |
| Reading of supplier invoices from a photo or a PDF | idea | later (milestone after the first, Q-109) | Competitor analysis |
| Alert when a price rise pushes a recipe under its target | idea | later | Competitor analysis |

## Forecast and steering

| Idea | State | Sorting | Source |
|---|---|---|---|
| Forecast ("prévisionnel") produced by the tool: volume assumptions per channel, income statement, cash plan | idea | first | Catalog discussion |
| Break-even of the venue ("seuil de rentabilité") | idea | first | Competitor analysis |
| Forecast scenarios (cautious, optimistic) and their comparison | idea | first | Catalog discussion |
| Excel export of the forecast and for the accountant | idea | first | Catalog discussion |
| Entry or import of real sales, compared with the forecast: the till imported, the orders, the markets entered after them at any precision | in milestone V (decisions.md, "Sales and accounts, milestone V") | later | Catalog discussion |
| Link with a till ("caisse"): its export imported, its API later; SumUp probably | in milestone V (decisions.md, "Sales and accounts, milestone V") | later | Catalog discussion |
| Real cash tracking: the bank statement and the cash tied to the sales and the spending, what is missing for complete accounts | in milestone V (decisions.md, "Sales and accounts, milestone V") | later | Catalog discussion |
| Dashboard: the year against the year before, by month and by book, the actual against the forecast, the average basket, what rises and falls, the month read by the AI | in milestone V, to validate with its mockups (decisions.md, "Sales and accounts, milestone V") | first | Bram, 2026-12-04 |
| Preparing a market: what to bring, proposed from the comparable markets and the weather announced, the expected sales; the list printed | in milestone V, its extras (decisions.md, "Sales and accounts, milestone V") | first | Bram, 2026-12-04 |
| The weather of each market, fetched for its place and date and kept with it | in milestone V, its extras | first | Bram, 2026-12-04 |
| A question on the sales asked in a sentence, answered with Comptoir's figures (⌘K, MCP) | in milestone V, its extras | first | Bram, 2026-12-04 |
| The category of a spending proposed by the assistant from the spendings before | in milestone V, its extras | first | Bram, 2026-12-04 |
| What is out of the usual, spotted by the assistant, and the prices to look at again | in milestone V, its extras | first | Bram, 2026-12-04 |
| Year-end orders foreseen, customers who stop coming, anniversaries of orders, cash of the coming weeks, fees and spending that rise, VAT to foresee | dropped: Bram, 2026-12-04 | | Claude, 2026-12-04 |
| Spending with its VAT and its bank line, its proof as a setting off by default; the month exported to the accountant | in milestone V (decisions.md, "Sales and accounts, milestone V") | | Bram, 2026-12-04 |

## Selling

| Idea | State | Sorting | Source |
|---|---|---|---|
| Customer order book: pick-up or delivery date, payments noted and tied; the quote and the invoice written in the accountant's tool | in milestone V (decisions.md, "Sales and accounts, milestone V") | later | Catalog discussion |
| Separate list of made-to-order cakes with prices set by hand, linked to the showcase or e-commerce site; to make precise | idea | parked | Catalog discussion |
| Price of a made-to-order cake computed from its options (size, flavour, decoration) | dropped: "ne sera jamais automatique, c'est une liste séparée" (Bram, 2026-11-30) | | Catalog discussion |
| Markets: what was brought and what was sold, entered after each market from a photo or a sentence (in milestone V (decisions.md, "Sales and accounts, milestone V")); the analysis of their history by the AI stays an idea | idea | later | Catalog discussion |
| Workshops ("ateliers") and brunches: registrations, capacity, cost and profitability of each event | idea | later | Catalog discussion |
| Menu of the tea room with prices and seasonal variations | idea | later | Catalog discussion |
| Loyalty and customer file: a simple file, points added by hand | in milestone V (decisions.md, "Sales and accounts, milestone V") | later | Catalog discussion |
| Loyalty cards read by NFC, with a reader built on a small Raspberry Pi; to make precise | idea | later | Bram, 2026-11-30 |

## Production

Set aside on 2026-11-30 "pour le moment", to discuss again. Bram on stock: "la mise à jour du stock sera difficile à tenir".

| Idea | State | Sorting | Source |
|---|---|---|---|
| Production plan of the week: what to make for the orders, the market and the tea room, in which order | idea | parked | Catalog discussion |
| Shopping list drawn from the production plan | idea | parked | Catalog discussion |
| Stock and inventory of raw materials | idea | parked | Catalog discussion |
| Tracking of losses and unsold items | idea | parked | Catalog discussion |
| Barcode scanner to follow lots and stock; to make precise | idea | parked | Bram, 2026-11-30 |

## Compliance

| Idea | State | Sorting | Source |
|---|---|---|---|
| Allergens and nutrition values per recipe, drawn from its ingredients, shown on the technical sheet and in the printed dossier, printed alone as a poster, window labels or the product label (ingredients, allergens, values) | in milestone AL (decisions.md, "The order of the milestones after M1") | first | Catalog discussion; decisions.md, "The technical sheet on paper, and the allergens" |
| The product label of milestone AL completed for takeaway and grocery (name of sale, weight, storage, lot, use-by date), one label and not a second one (decisions.md, "One product label") | idea | later | Catalog discussion |
| Hygiene of the laboratory: temperature records, cleaning plan, traceability of lots | idea | later | Catalog discussion |
| Label printer driven by the tool, for the labels above; to make precise | idea | later | Bram, 2026-11-30 |
| Temperature probe feeding the temperature records without manual entry; to make precise | idea | later | Bram, 2026-11-30 |

## Sharing

| Idea | State | Sorting | Source |
|---|---|---|---|
| Kitchen sheet without prices, printable for the production workshop | idea | first | Competitor analysis |
| The menu with selling prices, shared by link or as images, possibly through a QR code; further away, since ordering at the counter is to be favoured | idea | later | Competitor analysis; Bram, 2026-11-30 |

## AI assistance

Bram, 2026-11-30: "L'assistance par IA sera au coeur." and "le côté MCP est crucial". The connector comes first; every other feature is then looked at for what AI can add to it, which is to frame.

| Idea | State | Sorting | Source |
|---|---|---|---|
| MCP connector giving an AI assistant access to the product's data, reading and writing from the first milestone (Q-110) | idea | first | Bram, 2026-11-30 |
| AI assistance across the product: for each feature, what AI can add; to frame | idea | first | Catalog discussion |
| Reading of supplier invoices (see Suppliers and purchases) | idea | later (milestone after the first, Q-109) | Competitor analysis |
| Reading of a product's or a supplier's label into its article: composition, allergens and traces, brand and net weight, nutrition values (mockup `IA-etiquette`) | idea | later | Bram, 2026-12-04 |
| Analysis of the history of markets (see Selling) | idea | later | Catalog discussion |
