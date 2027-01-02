# Glossary

The domain's words, one line each: the word of the code (English), the word of the interface (French), the definition and the words it is not. The code and the tickets use the English word, the screens the French one; a new word enters here first. It is the ubiquitous language of [`../rules/ddd.md`](../rules/ddd.md).

Framed in lot 3 on 2026-11-30 (Q-301 to Q-316). A word marked "to confirm" is Claude's proposal, not yet used on a screen Bram has seen.

## Recipes

| Code | Interface | Definition | Is not |
|---|---|---|---|
| Recipe | recette | Ingredients, steps and a yield. It can be a component of another recipe, and it is sold or not | A separate "préparation": there is one notion (Q-302) |
| Base | base | A recipe sold on no channel whose yield is a mass or a volume, a dough or a cream for example; the list of recipes shows its cost per kilogram or per litre, without a bar (Q-1101) | A category: the categories are the venue's own |
| Component | composant | A line of a recipe: an ingredient or another recipe (a nested recipe), with a quantity, an optional note and, for an ingredient, an optional loss. The components of a recipe are in one order, a new one comes last, and the same ingredient may appear twice. The quantity of a nested recipe is in a unit of the dimension of its yield, and a recipe never contains itself, at any depth | Packaging, which belongs to a channel |
| Step | étape | A text, which may hold several lines, and three optional times: a working time, the time of an appliance with the appliance's name, a resting time. The steps of a recipe are in one order | |
| Working time | temps de travail | The time of hands on the product in a step. It gives the labour cost | Appliance time, resting time |
| Resting time | temps de repos | Time without work nor appliance. Shown on the sheet, not costed | |
| Time of an appliance | temps d'appareil | The time an appliance works in a step, given with the appliance's name. It gives the energy cost | Working time |
| Yield | rendement | What the recipe really produces, above zero: a number of pieces, which then carries the noun of a piece ("parts", "entremets"), or a quantity, a mass or a volume, which carries none. It keeps its dimension while another recipe holds the recipe | The sum of its ingredients |
| Reference batch | fournée de référence | The quantity of the yield. The times of the recipe are those of that batch (Q-305) | |
| Cup | tasse | A recipe whose yield is one piece named "tasse", a drink for example. A category whose recipes are all cups shows, under their cards, what is in each cup with its costs and its margin on the channel shown (CPT-14.14) | A unit of the core: a cup is counted as one piece |
| Loss | perte | An optional percentage of an ingredient lost in its preparation, at least 0 and below 100; 0 is no loss. A nested recipe has none: what a recipe loses is in its yield | Unsold pieces, of which the forecast of M4 counts none |
| On demand | sur demande, hors coût | A component offered with a recipe when the customer asks for it, the milk with a tea for example: its line gives its cost, which counts neither in the material cost nor in the full cost of the recipe, at any depth | An optional ingredient of a recipe, which counts |
| Quantity bought | quantité achetée | The quantity of an ingredient to buy for a recipe: its quantity in the recipe divided by one minus its loss | The quantity in the recipe |
| Reference case | cas de référence | A recipe of the example set whose cost is written by hand, line by line, to prove the computation | |
| Category | catégorie | A group of recipes, with a name, a colour and an icon from fixed sets, and a place in one order of all categories. A recipe has one category or none | The family of an article |
| Technical sheet | fiche technique | The printable view of a recipe: components, steps, times | |

## Purchasing

| Code | Interface | Definition | Is not |
|---|---|---|---|
| Article | article | Anything bought: an ingredient, a packaging, a product resold as it is | |
| Type of article | type | Ingredient, packaging or resold as it is | A category, which sorts recipes |
| Icon | icône | The picture of an article, a recipe or a category out of the catalogue of `packages/icons`, suggested from its name by the lexicon of keywords when it is created (else its type's for an article, its category's for a recipe), and changed by hand | A badge, which draws it in a hue |
| Weight of a piece | poids d'une pièce | What one piece of an article weighs, a mass above zero; optional, whatever the unit the article is dosed in | |
| Weight of a litre | poids d'un litre | What one litre of an article weighs, a mass above zero; optional | |
| Dose of an article | se dose en, dosage | The unit an article is counted in, grams, pieces or litres, its offers, the lines of its recipes and its packaging following it. Changed with what follows (CPT-6): what still converts stays as typed, the rest is rewritten or given a value in the new unit, in one write undone whole | The pack of an offer |
| Use of an article | (shown as what it is) | What uses an article: an offer, named by its supplier and its pack, or a recipe, named by its name, once however many of its components are the article. A recipe prevents its deletion; its offers do not, deleted with it, each with its prices (CPT-10). A recipe uses it as an ingredient, which also prevents the article from becoming packaging; an offer does not | |
| Use of a recipe | (shown as what it is) | A recipe that holds the recipe as a component, named by its name, once however many of its components it is | |
| Ingredient | ingrédient | An article used in a recipe. Any article that is not packaging can be one, an article resold as it is included, and an article does not become packaging while a recipe uses it | Packaging |
| Packaging | emballage | An article used to sell a recipe on a channel: a box, a bag, a label | The pack of an offer |
| Allergen | allergène | One of the fourteen of Annex II of Regulation (EU) 1169/2011, in its order and by its words: gluten, crustacés, œufs, poissons, arachides, soja, lait, fruits à coque, céleri, moutarde, sésame, sulfites, lupin, mollusques. Gluten is said with its cereals (blé, seigle, orge, avoine, épeautre, kamut) and fruits à coque with their nuts (amandes, noisettes, noix, noix de cajou, noix de pécan, noix du Brésil, pistaches, noix de macadamia), at least one each. An ingredient or a product resold records those it contains: not typed until its first change of them, which is to complete, then known, none meaning it contains none; a packaging holds none (CPT-26.1) | A trace; an article not typed, which is not one that contains none |
| Trace | trace, "peut contenir" | An allergen an article may contain, as its supplier prints "peut contenir": never also an allergen it contains, and named by its group alone, without a cereal or a nut (CPT-26.1) | An allergen contained |
| Nutrition values | valeurs nutritionnelles, valeurs pour 100 g | What 100 g of an article hold, in the order of the declaration of article 30(1) of Regulation (EU) 1169/2011: its energy in kcal, which serves the article alone, then its fat of which saturates, its carbohydrate of which sugars, its protein and its salt in grams, none below zero, the saturates no more than the fat and the sugars no more than the carbohydrate. Typed together or not at all, "0" a value; an ingredient or a product resold holds them, a packaging none (CPT-26.2) | A recipe's values, drawn from its components, its energy calculated by Annex XIV |
| Values source | d'après | Where the values of an article come from: "Étiquette du fournisseur", "Fiche technique du fournisseur", "Table de référence" or "Estimé", kept with the day of their last change and, for a supplier's label or sheet, the preferred offer of the article that day, which names its supplier and its pack (CPT-26.2) | |
| Name on the label | nom sur l'étiquette | The name an article takes in the list of ingredients of a label, a variant of its name ("farine de blé" for "Farine T55", an example): the words to emphasise between single asterisks, the asterisks paired, a compound article's own list in it; its name when none is typed, nothing marked (CPT-26.2) | The name of the article |
| Supplier | fournisseur | Who sells articles: a name, which belongs to one supplier whatever the case of its letters, and an optional note | |
| Variant | variante | What changes the use of an article among its offers: a type of flour (T55), a percentage of chocolate, a size of box. An article has none or several, each with its offers, its preferred one and its own weights; a recipe asks for the article, whatever the variant, or for one of them. Written after its article and a comma: "Farine, T55" | The brand, the range or the label of an offer, which are its details; a format |
| Offer | offre | A supplier, a pack and a price for one article. Its supplier never changes; its article changes by a move to another article or a merge of two articles alone, its prices with it. An article may have several offers from one supplier | |
| Preferred offer | offre retenue | The one offer of an article used for the computation. The first offer of an article is it; choosing another makes that one the only preferred offer; it is neither deleted nor moved to another article while the article, or its variant, has other offers | |
| Pack | conditionnement in a sentence; a form types it as "Format", its size and unit, and "Contenant", its name (2026-12-18) | What an offer is sold in: a pack size and an optional name, such as "plaque" or "sac" | Packaging |
| Pack size | (shown with the pack; typed as "Format") | The quantity an offer is sold in, above zero, in any unit, whether or not it converts to the unit of the article; an offer is moved to another article, by itself or with its article merged into that one, only when its pack converts to the unit of that article, or of its variant | Packaging |
| Purchase price | prix d'achat | The dated price of an offer: the amount of its pack from a day on, excluding tax at a venue subject to VAT, including tax at one that is not, which cannot recover it (decisions.md, "The exports of M4, every PDF made in the core, the labels of AL and the invoices of M5"). Its source is the invoice whose recording wrote or corrected it, when one did. An offer has one per day. Old prices are kept; a price typed by mistake is corrected or removed | |
| Current price | prix actuel | The purchase price of an offer with the latest date up to today, today being the day at the venue: a price counts from its date only, so a price dated tomorrow waits and becomes the current price at midnight of the venue | |
| Unit | unité | Gram, kilogram, millilitre, litre or piece | A dimension |
| Dimension | (not shown) | What a unit measures: mass, volume or piece | A unit |
| Quantity | quantité | An exact value in a unit | |
| Amount | montant | An exact amount in euros, rounded only when shown, to the cent | |
| Unit price | prix unitaire | An amount for a quantity, such as 9,40 € per kilogram. The unit price of an article is the current price of its preferred offer divided by its pack size, for the reference quantity of the article. An article has none when it has no offer, when its preferred offer has no price, or when the pack does not convert to its unit | The purchase price, which is the amount of the whole pack |
| Reference quantity | (shown with a unit price: "par kg") | The quantity a unit price is given for: one kilogram for a mass, one litre for a volume, one piece for pieces. It applies to an article and to the yield of a recipe | The unit the article is dosed in |
| Conversion | conversion | For one article, what a litre or a piece weighs: this much of one dimension for that much of another, used in both directions | |
| Invoice | facture | A supplier invoice, a PDF or a photo, read by AI into its supplier, its number, its date, its three totals (excluding VAT, the VAT, including VAT) and its lines. Any document of a supplier that gives prices of articles is read as an invoice, whatever its kind (a proforma, a quote, an order confirmation, a delivery note with its prices, a price list); only a file that gives no price to read is refused (decisions.md, "Any document that gives prices"). Its file is kept byte for byte with its name, as the proof of each price it gives. It is to read, to review once read, or recorded; until its recording it is kept outside the change journal and writes nothing of the purchases, and its recording writes the prices it gives as dated prices of their offers from its date (decisions.md, "The choices of the tickets of M5") | A credit note, which M5 leaves out; a delivery note without prices, which gives nothing to read |
| Invoice line | ligne de facture | A line of an invoice as it prints it: its label as printed, its quantity counted in packs, its pack, its unit price and its amount excluding VAT, and its VAT rate; a figure the reading cannot read is left empty, never guessed. The price it gives for its pack follows the venue: its unit price at a venue subject to VAT, that price times one plus its rate, rounded to the cent, at one that is not, where a line without a rate gives none until it is corrected. It is linked to an offer, marked to create its article, or left, such as a delivery charge. Its reading also proposes what to create of it, each value copied as printed: whether it is an article, a charge or a discount, and of an article its name without its packaging, its type, what it is dosed in, its pack, its container and the reference of the supplier, which the form of the line starts from (decisions.md, "The article a line proposes") | A component, which is a line of a recipe |
| Label as printed | libellé | The text of an invoice line as the supplier prints it, such as "BEURRE DX 82% PLQ 1KG" in the example data. Once an invoice is recorded, the label of each of its lines, confirmed for its supplier, links the same line of that supplier's next invoice | The name of an article |
| Real spending | dépenses | What was bought from each supplier over a period, read from the invoices recorded: their count, their amount and its share of the period, excluding VAT at a venue subject to VAT, including it at one that is not | The supplier report, which compares the offers and follows the prices |
| Supplier report | rapport fournisseur | Comparison of offers for one article, evolution of a supplier's prices, list of what is bought from each supplier | Real spending, which comes with invoice reading |

## Profitability

| Code | Interface | Definition | Is not |
|---|---|---|---|
| Venue | établissement | The business Comptoir is used for. There is one: its name, its time zone, its VAT, its logo, an icon of the catalogue, and its colour, one of a set of eight, which the PDF dossier carries | |
| Fixed charge | charge fixe | A monthly cost that does not depend on what is made: rent, insurance, subscriptions, the energy not computed per step. Typed per month or per year, dated (Q-1010) | |
| Name without an appliance | appareil inconnu | The name of an appliance a step holds that matches no appliance of the venue; it makes the recipe incomplete | |
| Appliance | appareil | A main machine with its power and its utilisation, whose energy is computed per step | |
| Utilisation | utilisation | The share of its rated power an appliance draws on average, 100 % by default (Q-1001) | |
| Target hourly rate | taux horaire cible | What an hour of the pastry chef's work is valued at | A salary |
| Production hours | heures de production | The hours of work planned per week, typed for the venue with the weeks worked per year; a month has the hours per week × the weeks worked / 12 (Q-1007) | |
| Workshop hourly cost | coût horaire de l'atelier | Fixed charges of the month divided by the production hours of the month, carried by working time (Q-1002) | |
| Channel | canal | A way of selling: tea room, order, market, event. It has its prices, a default VAT rate, its packaging, an optional flat amount per piece and its target margin rate (Q-1004) | |
| Product | produit | What is sold on a channel: a recipe whose yield is in pieces or an article resold as it is | |
| Selling price | prix de vente | The price of a product on a channel, typed including tax | |
| VAT rate | taux de TVA | Per product and per channel: the default of the channel, which a product can change (Q-1005). The venue can be without VAT | |
| Flat amount per piece | forfait par pièce | An optional amount a channel adds to the cost of each piece sold there, a payment commission for example | The fixed costs of a market |
| Costs of a channel | coûts du canal | The packaging of a product on a channel and the flat amount of the channel, per piece | |
| Material cost | coût matière | The cost of the components of a recipe at the latest price of their preferred offers | The full cost |
| Cost per unit | coût par unité, to confirm (shown "0,77 € par pièce") | The material cost of a batch divided by its yield, for the reference quantity of the yield | The cost of the batch |
| Incomplete cost | coût incomplet (shown "au moins") | A material cost that leaves out at least one missing item: its total is what the rest costs. In the forecast, the cost of a sale that leaves something out, computed with what the rest costs (CPT-27.9) | |
| Missing item | ce qui manque, to confirm ("à compléter") | An article a cost leaves out, with its reason (no offer, no price, a pack or a quantity that does not convert) and the path of nested recipes that leads to it. In the forecast, what the cost of a product leaves out, an article, a step's name without an appliance or a setting of the venue, with its reason and the recipe that holds it | |
| Labour cost | coût de main d'oeuvre | Working time at the target hourly rate. Optional in what is shown (Q-105) | |
| Energy cost | coût d'énergie | Power of the appliance × duration of the step × its utilisation × price of the kWh | |
| Share of the workshop | part de l'atelier | The working time of a recipe at the workshop hourly cost | |
| Counted parts | ce que comptent les coûts | Which of labour, energy and the share of the workshop the full cost, the margin and its rate count, each a switch of Réglages kept for the station; the material always counts, alone when none is (Q-1006, 2026-12-16) | "interrupteur de main d'oeuvre", the labour alone, until 0.2.0-rc.2 |
| Full cost | coût de revient complet | Material, labour, energy, share of the workshop hourly cost and costs of the channel, per piece | "prix de revient", not used |
| Margin | marge | Selling price excluding tax minus full cost, in euros | A percentage |
| Margin rate | taux de marque | Margin divided by the selling price excluding tax | "taux de marge", on cost, not shown (Q-312) |
| Target margin rate | objectif de taux de marque | The margin rate a channel aims at; under it the rate shows red, at it or above green (Q-1004, Q-1009) | |
| To look at | à regarder | The recipes under the target of the channel chosen or whose cost is incomplete, on top of the list of recipes | |
| Minimum price | prix minimum | The selling price that reaches the target margin rate | |

## Forecast

The words of the forecast of M4 (epic 27; decisions.md, "The forecast, redrawn from a spreadsheet" and "The choices of the tickets of M4"), entered with CPT-27.1.

| Code | Interface | Definition | Is not |
|---|---|---|---|
| Forecast | prévisionnel | The venue over three years, built on the costs of the recipes: its sales, its calendar, its charges, its staff, its investments and their financing, from its first month, chosen when it starts (January after today at the venue by default), the first year month by month and the next two by a change on the year before. A station keeps one | Real sales, which M4 does not follow |
| Forecast sale | vente | One way the venue expects to sell, chosen per sale: visitors and a basket, by market, a gathering or an amount over the year, on a channel, with its source and its note | A sale of Profitability, a product at its price on a channel |
| Assumption source | source | Where an assumption comes from: measured, contract, quote, survey, estimated or to estimate ("Mesuré", "Contrat", "Devis", "Sondage", "Estimé", "À estimer"), and from milestone IA workbook ("Classeur", with its sheet and cell, given only by a workbook read, CPT-28.29). Every assumption carries one | The source of an entry of the journal, which says who wrote it |
| Note | note | What a person writes of an assumption, where it comes from or what to look at again, of one or several lines up to the kernel's longest text, carried into the export. An empty note is no note | The note of a component, of an offer or of a supplier |
| Need of the forecast | ce qu'il faut ("prêt", "Les donner") | What the forecast reads of the station before it starts, each ready or to see: the recipes at their full cost, the channels and their prices, the fixed charges, the VAT and the person's contributions and pay (CPT-27.21) | A missing item; a setting the forecast lacks once started |
| Base scenario | scénario de base | The forecast as it is, without a scenario | "Base", a recipe sold on no channel |
| Scenario | scénario | A variant of the forecast, a name and its changes, computed beside the base scenario | A second forecast, which a station does not keep |
| Change of a scenario | changement | One change a scenario makes: every sale at a percentage, a value set on one sale, the amount kept of a charge or of an investment, the amount of a loan, or the net pay aimed for. The values set apply first and the percentage on top, whatever their order | A dated change of a charge |
| Sale value | valeur d'une vente | What a change of a scenario sets on one sale: its visitors, a line of its basket, its pieces or its markets, its participants or its dates, its amount | The value of a unit of a sale |
| Comparison with the base | comparé à la base | A scenario beside the base scenario on the first year: the turnover, the variable costs, the contributions, what is left a month and the lowest cash, each the base's, the scenario's and their difference | A sale compared with last year's figure |
| Bound | au moins, au plus | Whether a figure of the forecast is exact or a bound of what it would be were nothing missing: with an incomplete cost, the costs and the break-even at least, the margin, the result, the contributions on the result, what is left, the self-financing capacity and the cash at most; the turnover stays exact | A low or a high estimate |
| Missing in the forecast | ce qui manque ("Donner un prix") | What the costs of the sales leave out, each once with the sales it reaches: a missing item through the product whose cost misses it, a formula no longer a recipe, or no product on the channel of an amount over the year ("aucun produit sur ce canal") | A setting the forecast lacks, the contribution rate or the pay aimed for |
| Sensitivity | sensibilité ("si les ventes varient") | What the pay and the cash become when every sale is 20 and 10 % under and 10 and 20 % over the base scenario | A scenario, which the person names and keeps |
| Turnover | chiffre d'affaires | The sales of a period at their prices, excluding VAT at a venue subject to it | The margin |
| Variable costs | coûts variables | What the sales cost as they are made: the material, the packaging and the energy of the pieces, and the fees of the channels (flat amounts, placements, shares of sales) | The charges, paid whatever is sold |
| Margin on variable costs | marge sur coûts variables | The turnover minus the variable costs, and its share of the turnover | The margin of a product on a channel |
| Visitors | clients ("fréquentation") | The people who buy in a day, in winter and in summer, for a sale by visitors and a basket | The participants of a gathering |
| Basket | panier moyen | What one visitor takes: products of the channel, each with a quantity, so that its price, its cost and its time come from the recipes | |
| Market | marché | A sale held at markets: the pieces of each product of the channel a market sells, or one amount a market, and the markets of each month | The channel "Marché" alone |
| Placement | emplacement | What the venue pays each time it holds a market | A flat amount per piece |
| Gathering | rendez-vous | A sale held on dates, a brunch or a workshop: a price a person, the participants in winter and in summer, a formula, the dates of each month and the hours a date | An amount over the year |
| Formula | formule | The recipe of the station whose cost is what one person at a gathering costs | A category of recipes |
| Helper | extra | A person paid at each date of a gathering, a cost a date, counted in the staff | Staff paid by the hour; an aid |
| Amount over the year | montant sur l'année | A sale without a fixed product (private events), an amount over the year spread by month in shares, its cost the mean cost rate of the products of its channel | A gathering |
| Cost rate | coûts variables (en %) | What a piece or an amount costs over what it brings: for a product, its cost a piece in the forecast over its price; for an amount over the year, the mean of those of the products of its channel; for a market as one amount, that of its pieces, their flat amounts included, when it was switched | The target margin rate |
| Unit of a sale | unité ("par client", "par marché", "par personne", "pour 100 €") | One visitor, one market, one person at a gathering or 100 € of an amount over the year: what it brings, what it costs, the fees of its channel and its working time, from which the sale is computed | |
| Calendar | calendrier | The days open and the season of each month of the first year; a forecast started proposes Monday to Friday of each month | The share of a typical month, which it replaces |
| Day open | jour ouvert | A day the venue sells, half days counted; a month without one is closed ("fermé") | |
| Season | saison | Winter ("hiver") or summer ("été"), the season of a month, which sets the visitors and the participants a day | |
| Busiest month | le mois le plus chargé | The month of the first year whose sales take the most hours of work, the work of the steps of the recipes and of the gatherings without the service in the room; the first of them on equal hours | |
| Charge of each month | charge de chaque mois | A charge of the forecast paid each month, with a low and a high estimate, the amount kept, its source and its note; a forecast started proposes one for each fixed charge of the venue | A fixed charge of the venue |
| Charge of each year | charge de chaque année | A charge paid once a year in its month, a tax or not | A charge of each month |
| Dated change | changement | Another amount of a charge of each month from a month on, a rent that rises | A change of a scenario |
| Share of sales | part des ventes | A charge at a rate of some sales or of all, the card payment fee or hygiene and upkeep | A flat amount per piece |
| Start | démarrage | What the venue pays before it opens, the deposit, the starting stock and the setting up, in cash only or as a charge of the first year | An investment |
| Staff | personnel | The people paid besides the person: by the hour, an hourly cost with its contributions and the hours of each month, or a helper; a line of its own in the result and the cash plan | The person, paid from what is left |
| Investment | investissement | What the venue buys to start, by category, with a low and a high estimate, the amount kept, its source, its note and an optional depreciation period | A charge of the start |
| Depreciation | amortissement | An investment spread over its years, counted in the result each month and never in the cash plan | A loan's payment |
| Own contribution | apport | What the person puts into the venue at the start | A loan; an aid |
| Loan | prêt | An amount, a yearly rate, a duration and a deferral, its schedule computed, the interest in the result and the capital in the cash plan; a bank loan or an honour loan without interest | An aid |
| Deferral | différé | The months before the first payment of a loan | |
| Schedule | échéancier | The payments of a loan month by month, each rounded to the cent and the last taking what is left: the payment, the interest, the capital and what is left to pay | |
| Aid | aide | An amount the venue receives in its month, counted in the cash plan and the financing plan, not in the result | A loan; a helper |
| Financing | financement | A loan or an aid of the forecast, the money that pays for the start beside the own contribution, listed loans first then aids, its name unique among both | The financing plan |
| Needs at the start | besoins au départ | The investments kept and every charge of the start, what the own contribution and the loans pay before the venue opens | A need of the forecast, which it asks before it starts |
| Left at the start | reste sur le compte au départ | The own contribution and the loans minus the needs at the start, below zero when the needs are more; the aids come after, each in its month | The account at the end of a month |
| Contribution rate | cotisations | The rate of the person's social contributions, which the person gives, 0 % or more and below 100 %; the tool decides none | The contributions of the staff, in their hourly cost |
| Contribution base | assiette | What the contributions are worked out on, as the person's status says: the turnover of each month, or the result before contributions, worked out on the year and spread evenly over its months | "Base", a recipe sold on no channel |
| Result before contributions | résultat avant cotisations | The margin on variable costs minus the charges, the staff, the start that is a charge, the depreciation and the interest, of a month or a year; the capital of a loan and an aid are not in it | What is left |
| Contributions | cotisations | The person's social contributions of a month or a year: on the turnover, the turnover of each month at the rate; on the result, the year's result before contributions at the rate, spread evenly over its twelve months, nothing when it is under zero | The contribution rate; the contributions of the staff |
| Net pay aimed for | rémunération visée | The net pay a month the person aims for, read against what is left | The target hourly rate; a salary of the staff |
| Drawings | prélèvements | What the person takes from the account each month, the net pay aimed for, from the first month open | What is left |
| What is left | ce qui te reste | The result before contributions minus the contributions: what the person can be paid, by month, on average and per hour over their hours, beside the target hourly rate | The drawings |
| Break-even | seuil de rentabilité | The turnover of the first year at which what is left is nothing, without pay or with the pay aimed for, and the month the turnover added since the first month reaches it | |
| Summary of the forecast | synthèse | The first year of the base scenario on one screen: its statement from the turnover to what is left, its break-even, each sale, what is left against the net pay aimed for and the target hourly rate, the busiest month and what the forecast rests on (CPT-27.23) | The income statement, which an accountant reads |
| What the forecast rests on | sur quoi il repose | The share of the turnover of the first year on sales measured, and the share of the spending, the charges of each month and the investments spread over twelve months, whose source is a contract, a quote or measured (CPT-27.23) | The sources of each assumption |
| Self-financing capacity | capacité d'autofinancement | What is left plus the depreciation | The cash |
| Account | trésorerie ("fin du mois") | What the venue has at the beginning and the end of each month of the cash plan, from nothing before the start | The result |
| Cash plan | plan de trésorerie | The account month by month over three years, what comes in and what goes out, with its lowest point, its highest and each year end | The income statement |
| Financing plan | plan de financement | The needs and the resources of each year, and the change of the cash they give | The cash plan |
| VAT collected | TVA collectée | At a venue subject to VAT, the VAT the sales of a month hold: what a product's price holds at its rate on its channel, and on an amount, a gathering and a market as one amount, typed excluding VAT, the default rate of their channel | The turnover, which is without it |
| Deductible VAT | TVA déductible | At a venue subject to VAT, the VAT of what is paid in a month: the purchases of the recipes and the fees of the channels at the purchases VAT rate, each charge and each investment at its own rate, 20 % by default | The VAT rate of a product |
| Purchases VAT rate | taux de TVA des achats | The one rate of VAT of the forecast for the purchases of the recipes, 5,5 % by default | The VAT rate of a channel |
| VAT period | TVA chaque mois, chaque trimestre | How often the VAT due is paid: the month after each month, by default, or after each quarter of the calendar, in April, July, October and January | |
| VAT due | TVA reversée | The VAT collected less the deductible VAT of a period, and the credit carried from before, paid the month after the period; below zero it is a credit, carried to the next payment | The taxes |
| Income statement | compte de résultat | The result of each year as an accountant reads it, each line with its share of the turnover | The cash plan |
| Purchases consumed | achats consommés | In the income statement, the material, the packaging and the energy of the pieces sold | The purchases of Achats |
| Gross margin | marge brute | In the income statement, the turnover minus the purchases consumed | The margin on variable costs |
| External charges | charges externes | In the income statement, the charges that are not taxes, the fees of the channels and the start that is a charge | The charges of the venue |
| Taxes | impôts et taxes | In the income statement, the charges of each year marked a tax, the CFE | The VAT |
| Gross operating surplus | excédent brut d'exploitation | In the income statement, the gross margin minus the external charges, the taxes, the staff and the contributions | What is left |
| Operating result | résultat d'exploitation | In the income statement, the gross operating surplus minus the depreciation | |
| Financial charges | charges financières | In the income statement, the interest of the loans | The capital repaid |
| Result of the year | résultat de l'exercice | In the income statement, the operating result minus the financial charges: what is left of the year | The result before contributions |
| Workbook | classeur Excel | The export of the forecast for the accountant, written by the core, every figure of the dossier in it | The export of the data |
| Dossier | dossier PDF ("dossier prévisionnel") | The export of the forecast for any reader, a bank first, in A4 landscape and in the third person, made by the core | The technical sheet |
| Project of the dossier | le projet ("ta présentation", activité, lieu, ouverture, statut) | What the dossier says of the project beside its figures: the presentation the person writes and four facts, each one short line, kept with the forecast | The venue's settings |

## Labelling

The words of what a recipe's labels, screens and papers say of it, computed by `comptoir-labelling` ("Étiquetage") from its components at any depth and the facts of the articles they reach (epic 26), entered with CPT-26.5.

| Code | Interface | Definition | Is not |
|---|---|---|---|
| Recipe allergens | allergènes, "tirés des composants" | The allergens a recipe contains, drawn from the articles it reaches through its bases at any depth, in the order of Annex II, gluten with its cereals and fruits à coque with their nuts, each with what brings it; its traces, less what it contains; what it does not contain; each component's own; the articles to complete; and its day, "à jour du" | An article's allergens, typed |
| Brought by | "par" | What brings an allergen or a trace into a recipe: its own ingredient by its article alone ("Farine T55"), otherwise the components that reach it, one on demand said "sur demande", then after "par" the articles that carry it | |
| Recipe values | valeurs nutritionnelles, "tirées des composants, cuisson comprise" | A recipe's fat of which saturates, carbohydrate of which sugars, protein and salt, drawn from the components it reaches at any depth, each by the weight it puts into the bowl, a base by its share of its batch, a component on demand left out; its energy in kJ and kcal by Annex XIV; for a batch, per 100 g of what comes out of the oven and per piece, exact and written by table 4 of the guidance of the Commission ("< 0,5 g", "0 g" for zero alone). None for a recipe marked without them (CPT-26.6) | An article's nutrition values, typed |
| Counted for nothing | (said) "valeurs pas saisies", "sans poids", "sans valeurs nutritionnelles" | A component that brings nothing to its recipe's values and is named: its article without values, its quantity without a weight, or a base marked without values (CPT-26.6) | A component on demand, left out |
| Ingredients list | liste des ingrédients, "Ingrédients :" | A recipe's parts in decreasing weight into the bowl, equal weights in the order of the recipe, those without a weight last, a component on demand left out; each article by its name on the label, its name by default, its first letter lowered unless its second is a capital, its allergens added in brackets in bold when that name marks no word; each base followed by its own parts in brackets at any depth; written as runs, bold where a word is emphasised (CPT-26.8) | The components of a recipe in its order |
| Not contained | ne contient pas | The rest of the fourteen, less the traces, said on the screens alone, "sous réserve de" the articles to complete while the recipe is incomplete | A statement on paper |

## Station and journal

| Code | Interface | Definition | Is not |
|---|---|---|---|
| Assistant | assistant | An AI assistant acting on the station through the local MCP server, named in the change journal as it declared itself | A person |
| Client | (not shown) | The program of an assistant that starts the local MCP server on the station and declares the assistant's name | The assistant as a person sees it |
| Actor | auteur | Who made a change in the journal: the person at the station, an assistant (kept with the name it declared), or the system, named after the command or the task that acted | |
| Station | poste | One installation of Comptoir on a machine, named in each entry of the change journal by an identifier made at the first opening of its database and kept, so that a later synchronisation tells the entries of two stations apart | A person |
| Change journal | journal des modifications | Who changed what and when, with the value before and after. One entry per change of one object, written with the change or not at all. The product only adds entries, and their table refuses that one is changed or removed, which guards against a bug or a careless hand, not against whoever holds the database file | |
| Entry | modification | One line of the change journal: the actor, the station, the time, the kind and the identifier of the object, the action (created, changed, deleted), the fields changed and the recording number, the order in which the entries were recorded | |
| Write | écriture | What a person or an assistant did in one go: the entries of one write unit, kept under one identifier, said as one line of Activité and undone as a whole (CPT-16.6) | An entry, which is one change of one object |
| Undo | annulation | A write that brings back what another write changed: a creation deleted, the values before written back, a deletion restored with its identifiers. Refused once a later write changed one of its objects (CPT-16.1) | |
| Request to validate | demande à valider | A deletion, the prices of a supplier changed together, a recipe written whole or a merge of two articles, asked by an assistant and written only once a person accepts it on Activité; refused, it changes nothing and stays in the journal (Q-209, CPT-16.2) | A write of the assistant applied at once, such as a single price |
| Export | export | One file of the station's data, of its own extension, written where the person chooses: a copy of the whole database at its schema, plus a table naming its format, the version of the application that wrote it, the time and the station | A backup kept by the application; a report |
| Import | import | Taking an export into a station: refused with its reason unless the file is an export of a known format and schema whose every row the current schema accepts; then every row is taken in one unit. Into a station without data, the station takes the identifier the file names, if it names one; onto a station that has data, the person is asked first, a copy of the database is kept beside it, the station's rows are replaced by the file's, never merged, and the station keeps its own identifier. Either way each other station the file's journal brings is recorded with the day of the import, by which Activité names its person ("Import du 20 déc.", example; "Données importées" for one brought before that day was recorded, CPT-33 of 0.3.0-rc.2) | Opening the file as the station's database |
| Printer | imprimante | A printer the system of the station lists, the default one first; "Imprimer" sends a document to the one chosen, with its copies, without the system's print sheet (CPT-26.20) | A label printer, left out of AL |
| Document | (not shown) | A PDF the core wrote for the sheet "Imprimer" (a poster, labels, a sheet, a dossier), held by the core in memory until it is printed or saved, named by an identifier the core made | A file of the station: nothing is written until it is saved |
| Allergen poster | affiche des allergènes | One A4 page the core writes for a recipe (CPT-26.10): the venue, its category and its name, "Contient" with each allergen in a box with its icon, its name and the components that bring it, "Peut contenir" with its traces in dashed boxes, then the day it is up to date and the day it is printed; put up where the room sees it, R412-14 1° of the Code de la consommation | The product label; the window label |
| Window label | étiquette vitrine | A label of 105 × 74 mm the core writes for a recipe, eight to an A4 sheet (CPT-26.11): its badge and its name, "Contient" with each allergen by its icon and its name, gluten with its cereals and the nuts with their kinds, and "Peut contenir" with the traces; put next to the product as R412-11 and R412-13 1° of the Code de la consommation ask. Never what a recipe does not contain, no date line | A product label (the list of ingredients and the declaration, CPT-26.12) |
| Synchronisation server | serveur | The core of Comptoir in a server mode, deployed by whoever runs it and reached over HTTPS, that orders the writes of the linked stations, holds the venue's data in its own SQLite and serves the remote MCP endpoint of the assistant on the web (decisions.md, "The choices of the synchronisation (S)") | A station; a backup |
| Linked station | poste relié | A station that shares the venue's data through a synchronisation server, by a secret of its own kept in the Keychain, and named by the name typed when it was linked ("Mac de l'atelier", example); "Ce poste" is always this one | A station alone, which keeps its data to itself |
| Link key | clé du poste | What links a station to its server once: made by a command in the server's terminal for the first station, then on a linked station for the next, valid ten minutes and once, shown as text and as a QR code | The station's secret, which the key is exchanged for |
| Written over | écrit par-dessus | A change of a field kept in the journal but no longer the field's value, a later write of another station having changed the same field: the last write wins per field | A write not kept |
| Write not kept | écriture non gardée | A write of a station that a rule of the core refuses once it reaches the server (a place taken, a cycle, a change of something deleted since, a request already decided, an undo changed since): dropped on its station with the writes that depend on it, never journaled as an undo, and said in Activité with why | A request refused, which a person decided |
| Access of the assistant on the web | accès | The right an assistant on the web (ChatGPT, example) holds to the remote MCP endpoint, granted on the server's page of consent with a code of six digits made on a linked station, listed in Réglages and revoked there, ending after 90 days without a request | A link key; the local MCP server, which needs none |

## The application

The words of the Mac application around the domain, from milestone UI (the redesign on Prune A).

| Code | Interface | Definition | Is not |
|---|---|---|---|
| Settings | Réglages | The window of the station's settings, apart from the main window, opened by "Réglages" (⌘,), from "Aller à" or by "Modifier dans les Réglages", one at most: its panes Général, Établissement (the name, the time zone, the VAT, the target hourly rate, the production hours and the price of the kWh), Données, Assistant and Mises à jour | A page of the main window, as the Assistant settings of IA1 were |
| Appearance | apparence | Light or dark, chosen in Réglages as Automatique (following the system), Clair or Sombre; a preference of the station kept beside its data, never journaled nor exported. A Mac on High Sierra stays light, the setting not offered | A theme of the printed sheet, which stays light |
| Data folder | dossier des données | The folder of the station that holds its database and its preferences (the appearance, the check of updates), shown in Réglages with "Afficher dans le Finder" | An export |
| Go to | Aller à | The palette opened by ⌘K over the content: a search of the core over the recipes, the categories, the articles and the commands, which opens or runs the result chosen | Rechercher (⌘F), the search field of a list |
| Update | mise à jour | A newer version of Comptoir read from the feed, downloaded at start without a word, its signature verified, and installed when Comptoir quits or at once by "Redémarrer" | |
| Update card | (shown "Comptoir 0.2.0 est prêt", an example) | The card at the foot of the sidebar once an update is downloaded, with "Redémarrer" and "Nouveautés" | A status card, which the sidebar does not have |
| Update notes | Nouveautés | The window that says what a new version brings, opened by "Nouveautés" or by "Rechercher les mises à jour" | |
| Reading by AI | lecture | One message Anthropic answered for Comptoir, the reading of a photo of a sheet or of the file of an invoice, kept with its moment, its model, the tokens it took in and gave out and its cost at that model's price then, in dollars as Anthropic bills; a reading that failed after Anthropic answered is one, one that never reached Anthropic is not. Réglages, Assistant says those of the month and of the last twelve months ("Dépenses de lecture par IA") | The bill of Anthropic, which counts; a call of an assistant through the MCP server, which its own account pays |
| Automatic update check | Rechercher automatiquement | The setting of Mises à jour, on until it is turned off: the feed is read at start, once a day; a preference of the station like the appearance | Rechercher maintenant, which reads the feed when asked |

## Not used yet

Words noted in the competitor analysis of 2026-11-30 and left out for now: "food cost", "coefficient", "carte", "mercuriale". "Formule", "coûts variables" (noted "charges variables") and "seuil de rentabilité" entered with the forecast (CPT-27.1).
