# Reference cases of the material cost

Example data, fictional from end to end: the pastry shop of the mockups (`mockups/m1.html` and the Prune A mockups of M2). No name, price or recipe here is real.

The file has three parts: the material cost of each recipe, then the full cost and the margin of the products of M2, then the costs and the margins a price that changes changes, below. Each case of this first part is the material cost of one recipe of the example data set (`src/recipes.rs` and `src/purchases.rs` of this crate), computed by hand from the figures of the set, on the day of the set, 30 November 2026. A program reads this file too: the cost computation is proven against it (docs/decisions.md, Q-501 and Q-509).

How a line is computed:

- The quantity is what goes into the recipe. The quantity bought adds the loss on top: quantity ÷ (1 - loss). Without a loss, it is the quantity.
- When the quantity is in pieces and the price is by weight, the quantity bought is converted with the weight of a piece of the article (125 g for a citron jaune, 80 g for a citron vert).
- The unit price of an article is the current price of its preferred offer, the latest dated on or before 30 November 2026, divided by the pack size: 9,40 € for a plaque of 1 kg of beurre is 9,40 € / kg. A price dated later waits.
- The unit price of a nested recipe is its own material cost divided by its yield, from its own case below.
- The cost of a line is the quantity bought, in the unit of the price, times the unit price.
- A component on demand, out of the cost (the milk offered with a tea), has the cost of its line, written with `, on demand` after it, which counts in no total.

Every figure is exact, none rounded, except the cost per unit of the yield, rounded to the cent as a screen shows it. A line of an article without a price counts for nothing: the total is then what the recipe costs at least, and the cost is incomplete.

The bases come first, since the other recipes use them.

## Crème pâtissière vanille

Yield: 1,8 kg

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Oeufs entiers liquides | 1 400 g |  | 1 400 g |  | 4,60 € / kg | 6,44 € |
| Sucre semoule | 560 g |  | 560 g |  | 1,35 € / kg | 0,756 € |
| Farine T55 | 200 g |  | 200 g |  | 0,92 € / kg | 0,184 € |

Total: 7,38 €

Per unit: 4,10 € per kg, rounded to the cent

## Pâte sucrée

Yield: 1,2 kg

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Beurre doux 82 % | 450 g |  | 450 g |  | 9,40 € / kg | 4,23 € |
| Sucre semoule | 300 g |  | 300 g |  | 1,35 € / kg | 0,405 € |
| Oeufs entiers liquides | 100 g |  | 100 g |  | 4,60 € / kg | 0,46 € |
| Farine T55 | 475 g |  | 475 g |  | 0,92 € / kg | 0,437 € |

Total: 5,532 €

Per unit: 4,61 € per kg, rounded to the cent

## Crème citron

A loss, a conversion from pieces to grams, and a nested recipe: 10 citrons jaunes with a loss of 50 % are 20 bought, which weigh 20 × 125 g = 2 500 g.

Yield: 1,5 kg

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Citron jaune | 10 pieces | 50 % | 20 pieces | 2 500 g | 3,20 € / kg | 8 € |
| Crème pâtissière vanille | 360 g |  | 360 g |  | 4,10 € / kg | 1,476 € |
| Beurre doux 82 % | 460 g |  | 460 g |  | 9,40 € / kg | 4,324 € |
| Sucre semoule | 400 g |  | 400 g |  | 1,35 € / kg | 0,54 € |
| Oeufs entiers liquides | 225 g |  | 225 g |  | 4,60 € / kg | 1,035 € |

Total: 15,375 €

Per unit: 10,25 € per kg, rounded to the cent

## Meringue italienne

Yield: 600 g

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Sucre semoule | 500 g |  | 500 g |  | 1,35 € / kg | 0,675 € |
| Oeufs entiers liquides | 375 g |  | 375 g |  | 4,60 € / kg | 1,725 € |

Total: 2,40 €

Per unit: 4,00 € per kg, rounded to the cent

## Tartelette citron meringuée

Three recipes and two ingredients as components, recipes nested three deep (the tart holds the crème citron, which holds the crème pâtissière vanille), and a loss and a conversion on the citron vert: 1 citron vert with a loss of 60 % is 2,5 bought, which weigh 2,5 × 80 g = 200 g.

Yield: 12 pieces

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Crème citron | 600 g |  | 600 g |  | 10,25 € / kg | 6,15 € |
| Pâte sucrée | 360 g |  | 360 g |  | 4,61 € / kg | 1,6596 € |
| Meringue italienne | 300 g |  | 300 g |  | 4,00 € / kg | 1,20 € |
| Beurre doux 82 % | 20 g |  | 20 g |  | 9,40 € / kg | 0,188 € |
| Citron vert | 1 piece | 60 % | 2,5 pieces | 200 g | 2,00 € / kg | 0,40 € |

Total: 9,5976 €

Per unit: 0,80 € per piece, rounded to the cent

## Flan vanille

Yield: 8 pieces

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Crème pâtissière vanille | 720 g |  | 720 g |  | 4,10 € / kg | 2,952 € |
| Oeufs entiers liquides | 410 g |  | 410 g |  | 4,60 € / kg | 1,886 € |
| Sucre semoule | 100 g |  | 100 g |  | 1,35 € / kg | 0,135 € |

Total: 4,973 €

Per unit: 0,62 € per piece, rounded to the cent

## Cookie chocolat noisette

Yield: 24 pieces

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Beurre doux 82 % | 330 g |  | 330 g |  | 9,40 € / kg | 3,102 € |
| Sucre semoule | 200 g |  | 200 g |  | 1,35 € / kg | 0,27 € |
| Farine T55 | 400 g |  | 400 g |  | 0,92 € / kg | 0,368 € |
| Oeufs entiers liquides | 200 g |  | 200 g |  | 4,60 € / kg | 0,92 € |
| Chocolat noir 64 % | 350 g |  | 350 g |  | 14,80 € / kg | 5,18 € |

Total: 9,84 €

Per unit: 0,41 € per piece, rounded to the cent

## Financier noisette

Yield: 30 pieces

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Beurre doux 82 % | 500 g |  | 500 g |  | 9,40 € / kg | 4,70 € |
| Sucre semoule | 560 g |  | 560 g |  | 1,35 € / kg | 0,756 € |
| Farine T55 | 200 g |  | 200 g |  | 0,92 € / kg | 0,184 € |
| Oeufs entiers liquides | 600 g |  | 600 g |  | 4,60 € / kg | 2,76 € |

Total: 8,40 €

Per unit: 0,28 € per piece, rounded to the cent

## Paris-brest individuel

Yield: 10 pieces

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Crème pâtissière vanille | 360 g |  | 360 g |  | 4,10 € / kg | 1,476 € |
| Beurre doux 82 % | 450 g |  | 450 g |  | 9,40 € / kg | 4,23 € |
| Farine T55 | 200 g |  | 200 g |  | 0,92 € / kg | 0,184 € |
| Oeufs entiers liquides | 850 g |  | 850 g |  | 4,60 € / kg | 3,91 € |

Total: 9,80 €

Per unit: 0,98 € per piece, rounded to the cent

## Entremets framboise pistache

A missing price: the purée de framboise has no offer, so its line counts for nothing and the cost is incomplete.

Yield: 2 pieces

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Chocolat noir 64 % | 980 g |  | 980 g |  | 14,80 € / kg | 14,504 € |
| Sucre semoule | 320 g |  | 320 g |  | 1,35 € / kg | 0,432 € |
| Farine T55 | 200 g |  | 200 g |  | 0,92 € / kg | 0,184 € |
| Oeufs entiers liquides | 800 g |  | 800 g |  | 4,60 € / kg | 3,68 € |
| Purée de framboise | 400 g |  | 400 g |  | no price | no price |

Total: 18,80 €

Per unit: 9,40 € per piece, rounded to the cent

## Thé vert sencha

A drink, a recipe of one cup, its leaves an article resold as it is, and a component on demand: the milk offered with the tea has its cost on its line, which counts in no total.

Yield: 1 piece

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Thé vert en vrac | 4 g |  | 4 g |  | 38,00 € / kg | 0,152 € |
| Sucre semoule | 5 g |  | 5 g |  | 1,35 € / kg | 0,00675 € |
| Lait entier | 20 ml |  | 20 ml |  | 1,00 € / l | 0,02 €, on demand |

Total: 0,15875 €

Per unit: 0,16 € per piece, rounded to the cent

## Café crème

Yield: 1 piece

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Café en grains | 8 g |  | 8 g |  | 25,00 € / kg | 0,20 € |
| Lait entier | 120 ml |  | 120 ml |  | 1,00 € / l | 0,12 € |

Total: 0,32 €

Per unit: 0,32 € per piece, rounded to the cent

## Chocolat chaud

Yield: 1 piece

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Chocolat en poudre | 25 g |  | 25 g |  | 16,24 € / kg | 0,406 € |
| Lait entier | 200 ml |  | 200 ml |  | 1,00 € / l | 0,20 € |

Total: 0,606 €

Per unit: 0,61 € per piece, rounded to the cent

## Matcha latte

Yield: 1 piece

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Thé matcha | 3 g |  | 3 g |  | 130,00 € / kg | 0,39 € |
| Lait entier | 200 ml |  | 200 ml |  | 1,00 € / l | 0,20 € |

Total: 0,59 €

Per unit: 0,59 € per piece, rounded to the cent

## Formule brunch

The formula of the brunch of the forecast (the fourth part), what a person is served: three recipes in pieces, each at its own material cost per piece, a tart of 12 pieces at 9,5976 € the batch giving 0,7998 € a piece.

Yield: 1 piece

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Tartelette citron meringuée | 1 piece |  | 1 piece |  | 0,7998 € / piece | 0,7998 € |
| Café crème | 1 piece |  | 1 piece |  | 0,32 € / piece | 0,32 € |
| Financier noisette | 2 pieces |  | 2 pieces |  | 0,28 € / piece | 0,56 € |

Total: 1,6798 €

Per unit: 1,68 € per piece, rounded to the cent

# Reference cases of the full cost and the margin

Each case of this second part is a product of the example data set sold on a channel (`src/profitability.rs` of this crate): its full cost before the costs of a channel, part by part, then its margin on each channel it is sold on, computed by hand from the figures of the set on the day of the set, 30 November 2026. The full cost of a recipe is proven against it (docs/decisions.md, Q-105, Q-405, Q-1002, Q-1003), as its margin is (Q-311, Q-312).

The settings of the venue on 30 November 2026, as the mockup Établissement shows them:

- The target hourly rate is 20,00 € an hour since 1 November 2026; it was 18,00 € from 1 September.
- The production hours are 30 h a week over 46 weeks worked a year since 1 September 2026: 30 × 46 ÷ 12 = 115 h a month.
- The fixed charges are 1 035 € a month: Loyer du laboratoire 680 €, Assurance 576 € a year so 48 € a month, Expert-comptable 1 140 € a year so 95 € a month, Électricité 55 €, Eau 22 €, Abonnements 35 €, Banque et terminal 100 € since 1 November 2026 (90 € before).
- The hourly cost of the workshop is the fixed charges of the month divided by the production hours of the month: 1 035 € ÷ 115 h = 9,00 € an hour.
- The kWh costs 0,25 € since 1 August 2026, excluding tax.
- The appliances are Four ventilé, 6 kW at 60 % of utilisation; Plaque à induction, 3,5 kW at 100 %; Batteur mélangeur, 0,8 kW at 100 %; Cellule de refroidissement, 1,2 kW at 100 %; Bouilloire, 2 kW at 100 %.
- The channels are Salon de thé, 10 % of VAT by default, no flat amount, a target of 40 %; Commande, 5,5 %, no flat amount, 35 %; Marché, 5,5 %, 0,15 € per piece, 35 %; Événement, 10 %, no flat amount, 40 %. Every product here takes the default VAT rate of its channel, but the drinks, sold at 10 % on Marché too.

How a case is computed:

- The working time of a recipe is the working time of its own steps, plus what each recipe it contains brings: that recipe's own working time times the share of its batch the product takes, through every level. The tart takes 600 g of the 1,5 kg of crème citron, 2/5 of its batch; the crème citron takes 360 g of the 1,8 kg of crème pâtissière vanille, so the tart takes 600 g × 360 g ÷ 1,5 kg = 144 g of it, 2/25 of its batch.
- The labour is the working time at the target hourly rate. The share of the workshop is the same working time at the hourly cost of the workshop.
- The energy of a step is the power of its appliance × the time of the appliance × its utilisation, times the share of its recipe's batch the product takes; its cost is that energy at the price of the kWh. A step whose appliance is a name without an appliance is left out, and the cost is incomplete.
- The material is the total of the recipe's case in the first part, a component on demand left out. An article resold as it is costs its purchase price for one piece, with no labour, energy or share of the workshop.
- The full cost of the batch is the sum of its parts; without labour, the same without its labour. The full cost per unit is the batch divided by the yield.
- On a channel, the full cost per piece adds the costs of the channel: the packaging a piece takes at the unit price of its article, and the flat amount per piece of the channel.
- The price excluding tax is the price including tax ÷ (1 + the VAT rate). The margin is the price excluding tax minus the full cost on the channel; the margin rate is the margin ÷ the price excluding tax. The rate reaches the target at the target or above, and is under it below.
- The minimum price is the price including tax that reaches the target: the full cost on the channel ÷ (1 - the target) × (1 + the VAT rate), rounded up to the cent.
- When the cost is incomplete, it is what the product costs at least: the margin and the rate are at most, the state is incomplete, and no minimum price is given.

Every figure of the batch is exact, none rounded: a figure without a finite decimal writing is written as a fraction of whole numbers, such as 7/30 kWh. A figure per piece and every figure on a channel is rounded as a screen shows it, from the exact values: to the cent, a rate to the tenth of a percent, the minimum price up to the cent.

## Tartelette citron meringuée

The case every screen of M2 shows: three bases bringing their working time and their energy pro rata, the crème pâtissière vanille through the crème citron, and the tart sold on three channels.

Product: recipe

Yield: 12 pieces

| Recipe | Through | Taken | Of its batch | Working time | Brought |
| --- | --- | --- | --- | --- | --- |
| Tartelette citron meringuée |  |  |  | 40 min | 40 min |
| Crème citron |  | 600 g | 1,5 kg | 25 min | 10 min |
| Crème pâtissière vanille | Crème citron | 144 g | 1,8 kg | 25 min | 2 min |
| Pâte sucrée |  | 360 g | 1,2 kg | 20 min | 6 min |
| Meringue italienne |  | 300 g | 600 g | 28 min | 14 min |

| Appliance | Recipe | Through | Step | Power | Time | Utilisation | Taken | Of its batch | Energy | Cost |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Four ventilé | Tartelette citron meringuée |  | 2 | 6 kW | 25 min | 60 % |  |  | 1,5 kWh | 0,375 € |
| Plaque à induction | Crème citron |  | 2 | 3,5 kW | 10 min | 100 % | 600 g | 1,5 kg | 7/30 kWh | 7/120 € |
| Plaque à induction | Meringue italienne |  | 1 | 3,5 kW | 10 min | 100 % | 300 g | 600 g | 7/24 kWh | 7/96 € |
| Batteur mélangeur | Meringue italienne |  | 2 | 0,8 kW | 15 min | 100 % | 300 g | 600 g | 0,1 kWh | 0,025 € |

| Part | Basis | Rate | Batch | Per unit |
| --- | --- | --- | --- | --- |
| Material |  |  | 9,5976 € | 0,80 € |
| Labour | 72 min | 20,00 € / h | 24 € | 2,00 € |
| Energy | 2,125 kWh | 0,25 € / kWh | 0,53125 € | 0,04 € |
| Workshop | 72 min | 9,00 € / h | 10,80 € | 0,90 € |

Batch: 44,92885 €

Per unit: 3,74 € per piece, rounded to the cent

Batch without labour: 20,92885 €

Per unit without labour: 1,74 € per piece, rounded to the cent

### On Salon de thé

No packaging, no flat amount: the full cost on the channel is the full cost per piece.

Price including tax: 6,90 €

VAT rate: 10 %

Price excluding tax: 6,27 €, rounded to the cent

Full cost on the channel: 3,74 €, rounded to the cent

Margin: 2,53 €, rounded to the cent

Margin rate: 40,3 %, rounded to the tenth

Target: 40 %, reached

Minimum price: 6,87 €, rounded up to the cent

### On Commande

Price including tax: 5,50 €

VAT rate: 5,5 %

Price excluding tax: 5,21 €, rounded to the cent

| Channel cost | Quantity | Unit price | Cost |
| --- | --- | --- | --- |
| Boîte à tartelette | 1 piece | 0,28 € / piece | 0,28 € |

Full cost on the channel: 4,02 €, rounded to the cent

Margin: 1,19 €, rounded to the cent

Margin rate: 22,8 %, rounded to the tenth

Target: 35 %, under it

Minimum price: 6,54 €, rounded up to the cent

### On Marché

Price including tax: 5,00 €

VAT rate: 5,5 %

Price excluding tax: 4,74 €, rounded to the cent

| Channel cost | Quantity | Unit price | Cost |
| --- | --- | --- | --- |
| Boîte à tartelette | 1 piece | 0,28 € / piece | 0,28 € |
| Flat amount per piece |  |  | 0,15 € |

Full cost on the channel: 4,17 €, rounded to the cent

Margin: 0,57 €, rounded to the cent

Margin rate: 11,9 %, rounded to the tenth

Target: 35 %, under it

Minimum price: 6,78 €, rounded up to the cent

## Entremets framboise pistache

What is missing: the purée de framboise has no offer, so its line counts for nothing in the material, and the third step names "Four à sole", a name without an appliance, so its 35 minutes of energy are left out. The cost is what the entremets costs at least.

Product: recipe

Yield: 2 pieces

| Recipe | Through | Taken | Of its batch | Working time | Brought |
| --- | --- | --- | --- | --- | --- |
| Entremets framboise pistache |  |  |  | 30 min | 30 min |

| Part | Basis | Rate | Batch | Per unit |
| --- | --- | --- | --- | --- |
| Material |  |  | at least 18,80 € | at least 9,40 € |
| Labour | 30 min | 20,00 € / h | 10 € | 5,00 € |
| Energy | 0 kWh | 0,25 € / kWh | at least 0 € | at least 0,00 € |
| Workshop | 30 min | 9,00 € / h | 4,50 € | 2,25 € |

| Missing | Recipe | Through | Step | Reason |
| --- | --- | --- | --- | --- |
| Purée de framboise | Entremets framboise pistache |  |  | no offer |
| Four à sole | Entremets framboise pistache |  | 3 | a name without an appliance |

Batch: at least 33,30 €

Per unit: at least 16,65 € per piece, rounded to the cent

Batch without labour: at least 23,30 €

Per unit without labour: at least 11,65 € per piece, rounded to the cent

### On Commande

Price including tax: 48,00 €

VAT rate: 5,5 %

Price excluding tax: 45,50 €, rounded to the cent

Full cost on the channel: at least 16,65 €, rounded to the cent

Margin: at most 28,85 €, rounded to the cent

Margin rate: at most 63,4 %, rounded to the tenth

Target: 35 %, incomplete

Minimum price: none, the cost being incomplete

## Limonade 33 cl

An article resold as it is: a pack of 24 bottles at 26,40 € from Grossiste exemple, 1,10 € a bottle, with no labour, energy or share of the workshop.

Product: article

Yield: 1 piece

| Part | Basis | Rate | Batch | Per unit |
| --- | --- | --- | --- | --- |
| Purchase price | 1 piece | 1,10 € / piece | 1,10 € | 1,10 € |

Batch: 1,10 €

Per unit: 1,10 € per piece, rounded to the cent

Batch without labour: 1,10 €

Per unit without labour: 1,10 € per piece, rounded to the cent

### On Commande

Price including tax: 3,50 €

VAT rate: 5,5 %

Price excluding tax: 3,32 €, rounded to the cent

Full cost on the channel: 1,10 €, rounded to the cent

Margin: 2,22 €, rounded to the cent

Margin rate: 66,8 %, rounded to the tenth

Target: 35 %, reached

Minimum price: 1,79 €, rounded up to the cent

### On Marché

Price including tax: 3,00 €

VAT rate: 5,5 %

Price excluding tax: 2,84 €, rounded to the cent

| Channel cost | Quantity | Unit price | Cost |
| --- | --- | --- | --- |
| Flat amount per piece |  |  | 0,15 € |

Full cost on the channel: 1,25 €, rounded to the cent

Margin: 1,59 €, rounded to the cent

Margin rate: 56,0 %, rounded to the tenth

Target: 35 %, reached

Minimum price: 2,03 €, rounded up to the cent

## Thé vert sencha

The reference case of a drink, as the mockup `Boisson-tasse` draws it: a recipe of one cup, its milk on demand left out of the material, the kettle for its energy and a minute of work, sold at the tea room and in a cup to take away at the market, at 10 % of VAT on both.

Product: recipe

Yield: 1 piece

| Recipe | Through | Taken | Of its batch | Working time | Brought |
| --- | --- | --- | --- | --- | --- |
| Thé vert sencha |  |  |  | 1 min | 1 min |

| Appliance | Recipe | Through | Step | Power | Time | Utilisation | Taken | Of its batch | Energy | Cost |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Bouilloire | Thé vert sencha |  | 1 | 2 kW | 2 min | 100 % |  |  | 1/15 kWh | 1/60 € |

| Part | Basis | Rate | Batch | Per unit |
| --- | --- | --- | --- | --- |
| Material |  |  | 0,15875 € | 0,16 € |
| Labour | 1 min | 20,00 € / h | 1/3 € | 0,33 € |
| Energy | 1/15 kWh | 0,25 € / kWh | 1/60 € | 0,02 € |
| Workshop | 1 min | 9,00 € / h | 0,15 € | 0,15 € |

Batch: 0,65875 €

Per unit: 0,66 € per piece, rounded to the cent

Batch without labour: 781/2400 €

Per unit without labour: 0,33 € per piece, rounded to the cent

### On Salon de thé

No packaging, no flat amount: the full cost on the channel is the full cost per piece.

Price including tax: 4,50 €

VAT rate: 10 %

Price excluding tax: 4,09 €, rounded to the cent

Full cost on the channel: 0,66 €, rounded to the cent

Margin: 3,43 €, rounded to the cent

Margin rate: 83,9 %, rounded to the tenth

Target: 40 %, reached

Minimum price: 1,21 €, rounded up to the cent

### On Marché

Price including tax: 3,50 €

VAT rate: 10 %

Price excluding tax: 3,18 €, rounded to the cent

| Channel cost | Quantity | Unit price | Cost |
| --- | --- | --- | --- |
| Gobelet à emporter | 1 piece | 0,12 € / piece | 0,12 € |
| Flat amount per piece |  |  | 0,15 € |

Full cost on the channel: 0,93 €, rounded to the cent

Margin: 2,25 €, rounded to the cent

Margin rate: 70,8 %, rounded to the tenth

Target: 35 %, reached

Minimum price: 1,58 €, rounded up to the cent

# Reference cases of a price that changes

Each case of this third part is a unit price of the butter, Beurre doux 82 %, that goes from one price to another, everything else as on the day of the set, 30 November 2026: the recipes that hold the butter at any depth, the full cost of each before and after, and the margin rate of each of their products on each channel it is sold on, before and after (`src/purchases.rs` and `src/profitability.rs` of this crate). The comparison of offers says what making another offer preferred would change, and the evolution of prices what a price's last change did (docs/decisions.md, Q-316; the mockups `Article-comparer-offres` and `Article-hausse`): both are proven against it. The reading of an invoice says what the price it gives changes (Q-109; the mockup `M5-hausse`), proven against the third case, the price of the invoice to read, EX-2041 (`src/invoices.rs`).

How a case is computed:

- The unit price of each side is the amount of the pack divided by its size. One side is the unit price of the butter on the day of the set, the price of its preferred offer.
- A recipe holds the butter when one of its components is the butter or a recipe that holds it. What its batch takes of the butter is what its own components take, plus, for each recipe it contains, what that recipe's batch takes times the share of its batch the recipe takes: the tart takes 20 g itself, 460 g × 600 g ÷ 1,5 kg = 184 g through the crème citron and 450 g × 360 g ÷ 1,2 kg = 135 g through the pâte sucrée, 339 g. No component of the set is pinned on an offer, so every line of the butter takes the unit price of the side.
- The change of a batch is what it takes times the unit price after minus the unit price before; everything else stays, so the full cost of the batch after is the one before plus the change. The full cost is that of the second part, labour included.
- The full cost per unit is the batch divided by the yield, rounded to the cent.
- On a channel, the costs of the channel are the packaging a piece takes and the flat amount of the channel, for one piece. The full cost on the channel adds them to the full cost per unit, exact, then is rounded to the cent; the margin rate is computed from the exact values as in the second part and rounded to the tenth, and it reaches its target at the target or above.
- A margin the change lowers and that is under its target after it is told, whether it was under it before or fell below it.

The full cost of each batch on the day of the set, which one side of each case is:

- Pâte sucrée: 5,532 € of material, 20 min of work, so 20/3 € of labour and 3 € of workshop, and no appliance: 11399/750 €.
- Crème citron: 15,375 € of material, 30 min of work, 25 of its own and 5 of the crème pâtissière vanille (360 g of its 1,8 kg), so 10 € of labour and 4,50 € of workshop, and the plaque à induction 7/12 kWh, 7/48 €: 1441/48 €.
- Tartelette citron meringuée: its case in the second part, 44,92885 €.
- Cookie chocolat noisette: 9,84 € of material, 27 min of work, so 9 € of labour and 4,05 € of workshop, and the four ventilé 0,72 kWh, 0,18 €: 23,07 €.
- Financier noisette: 8,40 € of material, 26 min of work, so 26/3 € of labour and 3,90 € of workshop, and the four ventilé 0,9 kWh, 0,225 €: 2543/120 €.
- Paris-brest individuel: 9,80 € of material, 38 min of work, 33 of its own and 5 of the crème pâtissière vanille (360 g of its 1,8 kg), so 38/3 € of labour and 5,70 € of workshop, and the four ventilé 2,4 kWh, 0,60 €: 863/30 €.
- Formule brunch: 1,6798 € of material, 161/15 min of work, 2 of its own, 6 of the tart (a twelfth of its 72), 1 of the café crème and 26/15 of the two financiers (two thirtieths of their 26), so 161/45 € of labour and 1,61 € of workshop, and the energy of its three products, 989/9600 €: 5018831/720000 €. It takes 739/12 g of the butter, 339/12 g through the tart and 2 × 500/30 g through the two financiers, and is sold on no channel.

## The butter at the unit price of Grossiste exemple's carton

Grossiste exemple's carton of 10 kg made the butter's preferred offer, as the mockup `Article-comparer-offres` asks: 89,00 € from 20 October 2026, 8,90 € the kg against 9,40 € at Laiterie exemple. Its price of 1 December 2026 waits. Each of the seven recipes gets cheaper, the tart by 0,1695 € the batch, and no margin passes below its target: the four under it before stay under it, higher.

Article: Beurre doux 82 %

| Price | Supplier | Pack | From | Amount | Unit price |
| --- | --- | --- | --- | --- | --- |
| Before | Laiterie exemple | plaque of 1 kg | 2026-11-12 | 9,40 € | 9,40 € / kg |
| After | Grossiste exemple | carton of 10 kg | 2026-10-20 | 89,00 € | 8,90 € / kg |

| Recipe | Yield | Takes | Change | Batch before | Batch after | Per unit before | Per unit after |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Pâte sucrée | 1,2 kg | 450 g | -0,225 € | 11399/750 € | 44921/3000 € | 12,67 € per kg | 12,48 € per kg |
| Crème citron | 1,5 kg | 460 g | -0,23 € | 1441/48 € | 35749/1200 € | 20,01 € per kg | 19,86 € per kg |
| Tartelette citron meringuée | 12 pieces | 339 g | -0,1695 € | 44,92885 € | 44,75935 € | 3,74 € per piece | 3,73 € per piece |
| Cookie chocolat noisette | 24 pieces | 330 g | -0,165 € | 23,07 € | 22,905 € | 0,96 € per piece | 0,95 € per piece |
| Financier noisette | 30 pieces | 500 g | -0,25 € | 2543/120 € | 2513/120 € | 0,71 € per piece | 0,70 € per piece |
| Paris-brest individuel | 10 pieces | 450 g | -0,225 € | 863/30 € | 685/24 € | 2,88 € per piece | 2,85 € per piece |
| Formule brunch | 1 piece | 739/12 g | -739/24000 € | 5018831/720000 € | 4996661/720000 € | 6,97 € per piece | 6,94 € per piece |

| Product | Channel | Price including tax | VAT rate | Channel costs | Target | Full cost before | Full cost after | Rate before | Rate after | State before | State after |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Tartelette citron meringuée | Salon de thé | 6,90 € | 10 % | 0 € | 40 % | 3,74 € | 3,73 € | 40,3 % | 40,5 % | reached | reached |
| Tartelette citron meringuée | Commande | 5,50 € | 5,5 % | 0,28 € | 35 % | 4,02 € | 4,01 € | 22,8 % | 23,1 % | under it | under it |
| Tartelette citron meringuée | Marché | 5,00 € | 5,5 % | 0,43 € | 35 % | 4,17 € | 4,16 € | 11,9 % | 12,2 % | under it | under it |
| Cookie chocolat noisette | Marché | 2,20 € | 5,5 % | 0,20 € | 35 % | 1,16 € | 1,15 € | 44,3 % | 44,6 % | reached | reached |
| Financier noisette | Marché | 1,60 € | 5,5 % | 0,15 € | 35 % | 0,86 € | 0,85 € | 43,5 % | 44,1 % | reached | reached |
| Paris-brest individuel | Salon de thé | 4,60 € | 10 % | 0 € | 40 % | 2,88 € | 2,85 € | 31,2 % | 31,7 % | under it | under it |
| Paris-brest individuel | Commande | 4,80 € | 5,5 % | 0,28 € | 35 % | 3,16 € | 3,13 € | 30,6 % | 31,1 % | under it | under it |

## The butter's last change at Laiterie exemple

The last change of the butter's price at Laiterie exemple, as the mockup `Article-hausse` draws it: the plaque of 1 kg from 9,10 € on 2 October 2026 to 9,40 € on 12 November 2026, its current price. Each of the seven recipes gets dearer, the tart by 0,1017 € the batch, which its price per piece, 3,74 €, hides. No margin falls below its target; the four already under it go lower, and the tart on Salon de thé goes from 40,4 % to 40,3 %, still at its target.

Article: Beurre doux 82 %

| Price | Supplier | Pack | From | Amount | Unit price |
| --- | --- | --- | --- | --- | --- |
| Before | Laiterie exemple | plaque of 1 kg | 2026-10-02 | 9,10 € | 9,10 € / kg |
| After | Laiterie exemple | plaque of 1 kg | 2026-11-12 | 9,40 € | 9,40 € / kg |

| Recipe | Yield | Takes | Change | Batch before | Batch after | Per unit before | Per unit after |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Pâte sucrée | 1,2 kg | 450 g | 0,135 € | 45191/3000 € | 11399/750 € | 12,55 € per kg | 12,67 € per kg |
| Crème citron | 1,5 kg | 460 g | 0,138 € | 179297/6000 € | 1441/48 € | 19,92 € per kg | 20,01 € per kg |
| Tartelette citron meringuée | 12 pieces | 339 g | 0,1017 € | 44,82715 € | 44,92885 € | 3,74 € per piece | 3,74 € per piece |
| Cookie chocolat noisette | 24 pieces | 330 g | 0,099 € | 22,971 € | 23,07 € | 0,96 € per piece | 0,96 € per piece |
| Financier noisette | 30 pieces | 500 g | 0,15 € | 505/24 € | 2543/120 € | 0,70 € per piece | 0,71 € per piece |
| Paris-brest individuel | 10 pieces | 450 g | 0,135 € | 17179/600 € | 863/30 € | 2,86 € per piece | 2,88 € per piece |
| Formule brunch | 1 piece | 739/12 g | 0,018475 € | 5005529/720000 € | 5018831/720000 € | 6,95 € per piece | 6,97 € per piece |

| Product | Channel | Price including tax | VAT rate | Channel costs | Target | Full cost before | Full cost after | Rate before | Rate after | State before | State after |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Tartelette citron meringuée | Salon de thé | 6,90 € | 10 % | 0 € | 40 % | 3,74 € | 3,74 € | 40,4 % | 40,3 % | reached | reached |
| Tartelette citron meringuée | Commande | 5,50 € | 5,5 % | 0,28 € | 35 % | 4,02 € | 4,02 € | 23,0 % | 22,8 % | under it | under it |
| Tartelette citron meringuée | Marché | 5,00 € | 5,5 % | 0,43 € | 35 % | 4,17 € | 4,17 € | 12,1 % | 11,9 % | under it | under it |
| Cookie chocolat noisette | Marché | 2,20 € | 5,5 % | 0,20 € | 35 % | 1,16 € | 1,16 € | 44,5 % | 44,3 % | reached | reached |
| Financier noisette | Marché | 1,60 € | 5,5 % | 0,15 € | 35 % | 0,85 € | 0,86 € | 43,9 % | 43,5 % | reached | reached |
| Paris-brest individuel | Salon de thé | 4,60 € | 10 % | 0 € | 40 % | 2,86 € | 2,88 € | 31,5 % | 31,2 % | under it | under it |
| Paris-brest individuel | Commande | 4,80 € | 5,5 % | 0,28 € | 35 % | 3,14 € | 3,16 € | 30,9 % | 30,6 % | under it | under it |

## The butter at 9,60 € read on EX-2041

The price of the butter the invoice to read gives, EX-2041 of Laiterie exemple, 28 November 2026: the plaque of 1 kg from 9,40 € on 12 November 2026, its current price, to 9,60 € on the invoice's day, read on its line "BEURRE DX 82% PLQ 1KG", 10 at 9,60 €. Each of the seven recipes gets dearer by 0,20 € a kilogram of the butter it takes, the tart by 0,0678 € the batch, which takes its price per piece from 3,74 € to 3,75 €. No margin falls below its target; the four already under it go lower, and the tart on Salon de thé goes from 40,3 % to 40,2 %, still at its target.

Article: Beurre doux 82 %

| Price | Supplier | Pack | From | Amount | Unit price |
| --- | --- | --- | --- | --- | --- |
| Before | Laiterie exemple | plaque of 1 kg | 2026-11-12 | 9,40 € | 9,40 € / kg |
| After | Laiterie exemple | plaque of 1 kg | 2026-11-28 | 9,60 € | 9,60 € / kg |

| Recipe | Yield | Takes | Change | Batch before | Batch after | Per unit before | Per unit after |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Pâte sucrée | 1,2 kg | 450 g | 0,09 € | 11399/750 € | 22933/1500 € | 12,67 € per kg | 12,74 € per kg |
| Crème citron | 1,5 kg | 460 g | 0,092 € | 1441/48 € | 180677/6000 € | 20,01 € per kg | 20,08 € per kg |
| Tartelette citron meringuée | 12 pieces | 339 g | 0,0678 € | 44,92885 € | 44,99665 € | 3,74 € per piece | 3,75 € per piece |
| Cookie chocolat noisette | 24 pieces | 330 g | 0,066 € | 23,07 € | 23,136 € | 0,96 € per piece | 0,96 € per piece |
| Financier noisette | 30 pieces | 500 g | 0,10 € | 2543/120 € | 511/24 € | 0,71 € per piece | 0,71 € per piece |
| Paris-brest individuel | 10 pieces | 450 g | 0,09 € | 863/30 € | 8657/300 € | 2,88 € per piece | 2,89 € per piece |
| Formule brunch | 1 piece | 739/12 g | 739/60000 € | 5018831/720000 € | 5027699/720000 € | 6,97 € per piece | 6,98 € per piece |

| Product | Channel | Price including tax | VAT rate | Channel costs | Target | Full cost before | Full cost after | Rate before | Rate after | State before | State after |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Tartelette citron meringuée | Salon de thé | 6,90 € | 10 % | 0 € | 40 % | 3,74 € | 3,75 € | 40,3 % | 40,2 % | reached | reached |
| Tartelette citron meringuée | Commande | 5,50 € | 5,5 % | 0,28 € | 35 % | 4,02 € | 4,03 € | 22,8 % | 22,7 % | under it | under it |
| Tartelette citron meringuée | Marché | 5,00 € | 5,5 % | 0,43 € | 35 % | 4,17 € | 4,18 € | 11,9 % | 11,8 % | under it | under it |
| Cookie chocolat noisette | Marché | 2,20 € | 5,5 % | 0,20 € | 35 % | 1,16 € | 1,16 € | 44,3 % | 44,2 % | reached | reached |
| Financier noisette | Marché | 1,60 € | 5,5 % | 0,15 € | 35 % | 0,86 € | 0,86 € | 43,5 % | 43,3 % | reached | reached |
| Paris-brest individuel | Salon de thé | 4,60 € | 10 % | 0 € | 40 % | 2,88 € | 2,89 € | 31,2 % | 31,0 % | under it | under it |
| Paris-brest individuel | Commande | 4,80 € | 5,5 % | 0,28 € | 35 % | 3,16 € | 3,17 € | 30,6 % | 30,4 % | under it | under it |
