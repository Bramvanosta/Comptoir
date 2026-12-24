# Reference cases of the material cost

Example data, fictional from end to end: the pastry shop of the mockups (`mockups/m1.html` and the Prune A mockups of M2). No name, price or recipe here is real.

The file has five parts: the material cost of each recipe, then the full cost and the margin of the products of M2, then the costs and the margins a price that changes changes, then the forecast, then the allergens, the values and the label of each recipe, below. Each case of this first part is the material cost of one recipe of the example data set (`src/recipes.rs` and `src/purchases.rs` of this crate), computed by hand from the figures of the set, on the day of the set, 30 November 2026. A program reads this file too: the cost computation is proven against it (docs/decisions.md, Q-501 and Q-509).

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

## Cookie chocolat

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

## Financier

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

## Entremets framboise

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
| Financier | 2 pieces |  | 2 pieces |  | 0,28 € / piece | 0,56 € |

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

## Entremets framboise

What is missing: the purée de framboise has no offer, so its line counts for nothing in the material, and the third step names "Four à sole", a name without an appliance, so its 35 minutes of energy are left out. The cost is what the entremets costs at least.

Product: recipe

Yield: 2 pieces

| Recipe | Through | Taken | Of its batch | Working time | Brought |
| --- | --- | --- | --- | --- | --- |
| Entremets framboise |  |  |  | 30 min | 30 min |

| Part | Basis | Rate | Batch | Per unit |
| --- | --- | --- | --- | --- |
| Material |  |  | at least 18,80 € | at least 9,40 € |
| Labour | 30 min | 20,00 € / h | 10 € | 5,00 € |
| Energy | 0 kWh | 0,25 € / kWh | at least 0 € | at least 0,00 € |
| Workshop | 30 min | 9,00 € / h | 4,50 € | 2,25 € |

| Missing | Recipe | Through | Step | Reason |
| --- | --- | --- | --- | --- |
| Purée de framboise | Entremets framboise |  |  | no offer |
| Four à sole | Entremets framboise |  | 3 | a name without an appliance |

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
- Cookie chocolat: 9,84 € of material, 27 min of work, so 9 € of labour and 4,05 € of workshop, and the four ventilé 0,72 kWh, 0,18 €: 23,07 €.
- Financier: 8,40 € of material, 26 min of work, so 26/3 € of labour and 3,90 € of workshop, and the four ventilé 0,9 kWh, 0,225 €: 2543/120 €.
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
| Cookie chocolat | 24 pieces | 330 g | -0,165 € | 23,07 € | 22,905 € | 0,96 € per piece | 0,95 € per piece |
| Financier | 30 pieces | 500 g | -0,25 € | 2543/120 € | 2513/120 € | 0,71 € per piece | 0,70 € per piece |
| Paris-brest individuel | 10 pieces | 450 g | -0,225 € | 863/30 € | 685/24 € | 2,88 € per piece | 2,85 € per piece |
| Formule brunch | 1 piece | 739/12 g | -739/24000 € | 5018831/720000 € | 4996661/720000 € | 6,97 € per piece | 6,94 € per piece |

| Product | Channel | Price including tax | VAT rate | Channel costs | Target | Full cost before | Full cost after | Rate before | Rate after | State before | State after |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Tartelette citron meringuée | Salon de thé | 6,90 € | 10 % | 0 € | 40 % | 3,74 € | 3,73 € | 40,3 % | 40,5 % | reached | reached |
| Tartelette citron meringuée | Commande | 5,50 € | 5,5 % | 0,28 € | 35 % | 4,02 € | 4,01 € | 22,8 % | 23,1 % | under it | under it |
| Tartelette citron meringuée | Marché | 5,00 € | 5,5 % | 0,43 € | 35 % | 4,17 € | 4,16 € | 11,9 % | 12,2 % | under it | under it |
| Cookie chocolat | Marché | 2,20 € | 5,5 % | 0,20 € | 35 % | 1,16 € | 1,15 € | 44,3 % | 44,6 % | reached | reached |
| Financier | Marché | 1,60 € | 5,5 % | 0,15 € | 35 % | 0,86 € | 0,85 € | 43,5 % | 44,1 % | reached | reached |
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
| Cookie chocolat | 24 pieces | 330 g | 0,099 € | 22,971 € | 23,07 € | 0,96 € per piece | 0,96 € per piece |
| Financier | 30 pieces | 500 g | 0,15 € | 505/24 € | 2543/120 € | 0,70 € per piece | 0,71 € per piece |
| Paris-brest individuel | 10 pieces | 450 g | 0,135 € | 17179/600 € | 863/30 € | 2,86 € per piece | 2,88 € per piece |
| Formule brunch | 1 piece | 739/12 g | 0,018475 € | 5005529/720000 € | 5018831/720000 € | 6,95 € per piece | 6,97 € per piece |

| Product | Channel | Price including tax | VAT rate | Channel costs | Target | Full cost before | Full cost after | Rate before | Rate after | State before | State after |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Tartelette citron meringuée | Salon de thé | 6,90 € | 10 % | 0 € | 40 % | 3,74 € | 3,74 € | 40,4 % | 40,3 % | reached | reached |
| Tartelette citron meringuée | Commande | 5,50 € | 5,5 % | 0,28 € | 35 % | 4,02 € | 4,02 € | 23,0 % | 22,8 % | under it | under it |
| Tartelette citron meringuée | Marché | 5,00 € | 5,5 % | 0,43 € | 35 % | 4,17 € | 4,17 € | 12,1 % | 11,9 % | under it | under it |
| Cookie chocolat | Marché | 2,20 € | 5,5 % | 0,20 € | 35 % | 1,16 € | 1,16 € | 44,5 % | 44,3 % | reached | reached |
| Financier | Marché | 1,60 € | 5,5 % | 0,15 € | 35 % | 0,85 € | 0,86 € | 43,9 % | 43,5 % | reached | reached |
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
| Cookie chocolat | 24 pieces | 330 g | 0,066 € | 23,07 € | 23,136 € | 0,96 € per piece | 0,96 € per piece |
| Financier | 30 pieces | 500 g | 0,10 € | 2543/120 € | 511/24 € | 0,71 € per piece | 0,71 € per piece |
| Paris-brest individuel | 10 pieces | 450 g | 0,09 € | 863/30 € | 8657/300 € | 2,88 € per piece | 2,89 € per piece |
| Formule brunch | 1 piece | 739/12 g | 739/60000 € | 5018831/720000 € | 5027699/720000 € | 6,97 € per piece | 6,98 € per piece |

| Product | Channel | Price including tax | VAT rate | Channel costs | Target | Full cost before | Full cost after | Rate before | Rate after | State before | State after |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Tartelette citron meringuée | Salon de thé | 6,90 € | 10 % | 0 € | 40 % | 3,74 € | 3,75 € | 40,3 % | 40,2 % | reached | reached |
| Tartelette citron meringuée | Commande | 5,50 € | 5,5 % | 0,28 € | 35 % | 4,02 € | 4,03 € | 22,8 % | 22,7 % | under it | under it |
| Tartelette citron meringuée | Marché | 5,00 € | 5,5 % | 0,43 € | 35 % | 4,17 € | 4,18 € | 11,9 % | 11,8 % | under it | under it |
| Cookie chocolat | Marché | 2,20 € | 5,5 % | 0,20 € | 35 % | 1,16 € | 1,16 € | 44,3 % | 44,2 % | reached | reached |
| Financier | Marché | 1,60 € | 5,5 % | 0,15 € | 35 % | 0,86 € | 0,86 € | 43,5 % | 43,3 % | reached | reached |
| Paris-brest individuel | Salon de thé | 4,60 € | 10 % | 0 € | 40 % | 2,88 € | 2,89 € | 31,2 % | 31,0 % | under it | under it |
| Paris-brest individuel | Commande | 4,80 € | 5,5 % | 0,28 € | 35 % | 3,16 € | 3,17 € | 30,6 % | 30,4 % | under it | under it |

# Reference cases of the forecast

Each case of this fourth part is a part of the forecast of the example data set over three years from January 2027 (`src/forecast.rs` of this crate), computed by hand from the figures of the set: its products, their recipes and their prices on their channels on the day of the set, 30 November 2026, and the forecast's own settings, calendar, sales, charges, staff, investments, financing and scenarios. The forecast in the core is proven against it (docs/decisions.md, "The forecast, redrawn from a spreadsheet" and "The choices of the tickets of M4").

The cases are computed at the set's venue made not subject to VAT, as the mockups are drawn: a price is the price typed, and a cost the purchase prices as typed.

The forecast of the set, every figure an example:

- Settings: from January 2027; contributions of 13 % on the turnover; 1 800 € net a month aimed for; 115 h a month; the sales of year 2 at + 8 % on year 1, those of year 3 at + 5 % on year 2.
- Calendar: 0, 20, 22, 21, 24, 25, 26, 26, 24, 22, 20 and 21 days open from January to December, 251 over eleven months; January closed, winter from February to April and from October to December, summer from May to September.
- Sales: "Salon de thé", visitors and basket on Salon de thé, 12 visitors a day in winter and 18 in summer, a basket of 1 Thé vert sencha and 0,5 Tartelette citron meringuée; "Marché du samedi", by market on Marché, 24 Tartelette citron meringuée, 40 Financier, 30 Thé vert sencha and 20 Limonade 33 cl a market, 30 € of placement, 4 markets each month from February; "Brunch du dimanche", a gathering on Salon de thé, 25 € a person, 14 people in winter and 26 in summer, the formula "Formule brunch", one date each month open, 6 h a date, the helper "Extra du brunch" at 70 € a date; "Goûters d'entreprise", an amount over the year on Salon de thé, 4 000 €, 0, 4, 4, 6, 8, 10, 14, 14, 12, 8, 8 and 12 % from January to December, 1 h for each 100 €.
- Charges of each month, 1 080 € kept: Loyer 400 € (450 € from January 2029), Électricité et eau 180 €, Assurances 170 €, Comptable, caisse, banque 190 €, Autres charges 140 €. Of each year: CFE 600 € in December, a tax; Contrôle des extincteurs 60 € in March. In a share of sales: Carte bancaire 1,75 % of the salon, the brunch and the goûters; Hygiène et entretien 1 % of every sale. Of the start: Dépôt de garantie 800 € and Stock de départ 600 €, in cash only; Frais de création 250 €, a charge of the first year.
- Staff: Renfort d'été at 17,50 € an hour, 65 h in July and in August.
- Investments: nine, 12 500 € kept, depreciated over 10 years (Peinture et électricité 1 800 €, Comptoir et rangements 1 400 €), 5 years (Machine à café, d'occasion 2 400 €, Vitrine réfrigérée, d'occasion 1 800 €, Lave-vaisselle 1 900 €, Vitrine sèche 400 €) and 3 years (Vaisselle et service 1 600 €, Caisse et imprimante 700 €, Ordinateur portable 500 €).
- Financing: an own contribution of 8 000 €; Emprunt bancaire 10 000 € at 4 % a year over 60 months; Prêt d'honneur 4 000 € without interest over 48 months after 6 months of deferral; Aide à la création 1 500 € in April 2027.
- Scenarios: "Prudent", every sale at 80 % then the goûters at 3 000 €; "Ambitieux", every sale at 115 %.

How a case is computed:

- The cost of a piece on its channel is its material, the total of its recipe's case in the first part over its yield, its energy, that of its case in the second part over its yield, its bases pro rata, and the costs of its channel, the packaging a piece takes and the flat amount of the channel for each piece. An article resold as it is costs its purchase price for one piece. The working time of a piece counts in hours, never in its cost: the labour and the workshop stay out, the forecast's charges being its own.
- The visitors of a month are its days open times the visitors a day of its season, none in a month closed; a visitor buys the basket, its value, its cost and its working time those of its products times their quantities.
- A market sells its pieces at their prices on Marché; its cost is the material, the packaging and the energy of its pieces, and its channel fees are the flat amount of each piece and its placement.
- A gathering sells its people of the season on each date at its price; the cost of a person is that of one piece of its formula, a recipe of the station, its material and its energy, no channel cost; its hours are its hours a date alone, and its helper is paid at each date, counted in the staff.
- An amount over the year sells its share of each month; its cost is its turnover at the mean of the cost rates of the products of its channel, each counted once, a cost rate being a product's cost over its price; it takes 1 h for each 100 €.
- A share of sales is taken on the sales of each month it is on. The variable costs are the material, packaging and energy, then the channel fees: the flat amounts, the placement and the shares of sales.
- A charge of each month counts its amount kept each month, a dated change from its month; a charge of each year is spread over the twelve months in the result and paid in its month in the cash plan. The start in cash only counts in the cash plan alone; the start that is a charge counts in the result of January of the first year and is paid at the start.
- The staff is the hours of each month at the hourly cost, and the helper of a gathering at each of its dates. The depreciation of an investment is its amount kept over its years, a twelfth of its year each month from the first month.
- A loan pays, from the month after the first month or after its deferral, the amount × r ÷ (1 - (1 + r) to the power of minus its months), r being the yearly rate ÷ 12, rounded to the cent, or the amount over its months without interest; the interest of a month is what is left to pay × r, rounded to the cent, the capital the payment less the interest, and the last payment takes what is left. The interest counts in the result, the capital in the cash plan.
- The result is the turnover less the variable costs, the charges, the staff, the start that is a charge, the depreciation and the interest. The contributions of a month are its turnover at the rate. What is left is the result less the contributions; a month, the year's over 12; an hour, the year's over the person's hours of the year.
- The break-even is the charges, the staff, the start, the depreciation and the interest of the year, plus twelve times the pay aimed for with the pay, over the margin rate on variable costs less the contribution rate; it is reached in the month the turnover added since January reaches it, or none.
- The cash plan starts in January with the own contribution and the loans less the investments and the whole start; the aid comes in its month; then each month the sales come in, and go out the variable costs, the staff, the charges paid in their month, the contributions, the loan payments and the drawings, the pay aimed for each month from the first month open, February. The depreciation is not in it. On equal figures, the first month is the lowest or the highest.
- The financing plan of a year sets its needs, the investments, the deposit and the stock, the capital repaid and the drawings, against its resources, the own contribution, the loans, the aids and the self-financing capacity, what is left and the depreciation; its change is the change of the cash plan over the year.
- Years 2 and 3 apply each year's change to every sale's units on the year before, keeping the prices, the charges as dated, the staff and the helper's dates.
- A scenario changes the base with the values its changes set first, a percentage of every sale applying on top of them whatever the order of the changes, as the mockup computes it: "Prudent" sells 2 400 € of goûters, 3 000 € at 80 %. The sensitivity sets every sale at 80, 90, 110 and 120 %.

Every figure is computed exact. The tables of the products and of the units of a sale write them exact, a figure that no decimal writes as a fraction of whole numbers; every other figure is rounded half away from zero to the decimals it writes, an amount to the cent, hours to the hundredth, a rate to the tenth or to the hundredth. A bound of an incomplete cost is `at least` or `at most`.

## The sales of the first year

The four sales of the forecast, month by month over the first year, 2027, then over the year. First the products the sales sell, each with the cost of a piece on its channel, its material, its energy and the costs of its channel, exact, its cost rate on Salon de thé, and its working time; then the unit of each sale, a visitor, a market, a person or 100 € of an amount; then each sale's months, the months together and the year. The salon's basket is worth 4,50 € of tea and half of 6,90 € of tart, 7,95 €, and costs the tea's 421/2400 € and half the tart's 202577/240000 €.

| Product | Channel | Price | Material | Energy | Channel costs | Cost | Cost rate | Working time |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Tartelette citron meringuée | Salon de thé | 6,90 € | 0,7998 € | 17/384 € | 0,00 € | 202577/240000 € | 202577/16560 % | 6 min |
| Paris-brest individuel | Salon de thé | 4,60 € | 0,98 € | 0,06 € | 0,00 € | 1,04 € | 520/23 % | 3,8 min |
| Thé vert sencha | Salon de thé | 4,50 € | 0,15875 € | 1/60 € | 0,00 € | 421/2400 € | 421/108 % | 1 min |
| Café crème | Salon de thé | 3,50 € | 0,32 € | 0,04375 € | 0,00 € | 0,36375 € | 291/28 % | 1 min |
| Chocolat chaud | Salon de thé | 4,20 € | 0,606 € | 7/120 € | 0,00 € | 1993/3000 € | 1993/126 % | 2 min |
| Matcha latte | Salon de thé | 5,00 € | 0,59 € | 0,04375 € | 0,00 € | 0,63375 € | 12,675 % | 2 min |
| Tartelette citron meringuée | Marché | 5,00 € | 0,7998 € | 17/384 € | 0,43 € | 305777/240000 € |  | 6 min |
| Financier | Marché | 1,60 € | 0,28 € | 0,0075 € | 0,15 € | 0,4375 € |  | 13/15 min |
| Thé vert sencha | Marché | 3,50 € | 0,15875 € | 1/60 € | 0,27 € | 1069/2400 € |  | 1 min |
| Limonade 33 cl | Marché | 3,00 € | 1,10 € | 0,00 € | 0,15 € | 1,25 € |  | 0 min |
| Formule brunch |  |  | 1,6798 € | 989/9600 € | 0 € | 427877/240000 € |  |  |

Cost rate of an amount on Salon de thé: 5398979/417312 %

That is the mean of the cost rates of the six products of Salon de thé, each counted once, 12,94 % rounded to the hundredth.

| Sale unit | Way | Channel | Unit | Value | Cost | Flat amounts | Placement | Working time |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Salon de thé | visitors and basket | Salon de thé | visitor | 7,95 € | 286777/480000 € | 0 € | 0 € | 4 min |
| Marché du samedi | by market | Marché | market | 349,00 € | 69,3402 € | 17,10 € | 30,00 € | 626/3 min |
| Brunch du dimanche | gathering | Salon de thé | person | 25,00 € | 427877/240000 € | 0 € | 0 € |  |
| Goûters d'entreprise | amount over the year | Salon de thé | 100 € | 100 € | 5398979/417312 € | 0 € | 0 € | 60 min |

Hours of a date of the brunch: 6 h

Helper of a date of the brunch: 70 €

| Sale | Month | Days | Units | Turnover | Cost | Flat amounts | Placement | Helper | Hours |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Salon de thé | January 2027 | 0 | 0 | 0,00 € | 0,00 € | 0,00 € | 0,00 € | 0,00 € | 0,00 h |
| Salon de thé | February 2027 | 20 | 240 | 1 908,00 € | 143,39 € | 0,00 € | 0,00 € | 0,00 € | 16,00 h |
| Salon de thé | March 2027 | 22 | 264 | 2 098,80 € | 157,73 € | 0,00 € | 0,00 € | 0,00 € | 17,60 h |
| Salon de thé | April 2027 | 21 | 252 | 2 003,40 € | 150,56 € | 0,00 € | 0,00 € | 0,00 € | 16,80 h |
| Salon de thé | May 2027 | 24 | 432 | 3 434,40 € | 258,10 € | 0,00 € | 0,00 € | 0,00 € | 28,80 h |
| Salon de thé | June 2027 | 25 | 450 | 3 577,50 € | 268,85 € | 0,00 € | 0,00 € | 0,00 € | 30,00 h |
| Salon de thé | July 2027 | 26 | 468 | 3 720,60 € | 279,61 € | 0,00 € | 0,00 € | 0,00 € | 31,20 h |
| Salon de thé | August 2027 | 26 | 468 | 3 720,60 € | 279,61 € | 0,00 € | 0,00 € | 0,00 € | 31,20 h |
| Salon de thé | September 2027 | 24 | 432 | 3 434,40 € | 258,10 € | 0,00 € | 0,00 € | 0,00 € | 28,80 h |
| Salon de thé | October 2027 | 22 | 264 | 2 098,80 € | 157,73 € | 0,00 € | 0,00 € | 0,00 € | 17,60 h |
| Salon de thé | November 2027 | 20 | 240 | 1 908,00 € | 143,39 € | 0,00 € | 0,00 € | 0,00 € | 16,00 h |
| Salon de thé | December 2027 | 21 | 252 | 2 003,40 € | 150,56 € | 0,00 € | 0,00 € | 0,00 € | 16,80 h |
| Marché du samedi | January 2027 | 0 | 0 | 0,00 € | 0,00 € | 0,00 € | 0,00 € | 0,00 € | 0,00 h |
| Marché du samedi | February 2027 | 20 | 4 | 1 396,00 € | 277,36 € | 68,40 € | 120,00 € | 0,00 € | 13,91 h |
| Marché du samedi | March 2027 | 22 | 4 | 1 396,00 € | 277,36 € | 68,40 € | 120,00 € | 0,00 € | 13,91 h |
| Marché du samedi | April 2027 | 21 | 4 | 1 396,00 € | 277,36 € | 68,40 € | 120,00 € | 0,00 € | 13,91 h |
| Marché du samedi | May 2027 | 24 | 4 | 1 396,00 € | 277,36 € | 68,40 € | 120,00 € | 0,00 € | 13,91 h |
| Marché du samedi | June 2027 | 25 | 4 | 1 396,00 € | 277,36 € | 68,40 € | 120,00 € | 0,00 € | 13,91 h |
| Marché du samedi | July 2027 | 26 | 4 | 1 396,00 € | 277,36 € | 68,40 € | 120,00 € | 0,00 € | 13,91 h |
| Marché du samedi | August 2027 | 26 | 4 | 1 396,00 € | 277,36 € | 68,40 € | 120,00 € | 0,00 € | 13,91 h |
| Marché du samedi | September 2027 | 24 | 4 | 1 396,00 € | 277,36 € | 68,40 € | 120,00 € | 0,00 € | 13,91 h |
| Marché du samedi | October 2027 | 22 | 4 | 1 396,00 € | 277,36 € | 68,40 € | 120,00 € | 0,00 € | 13,91 h |
| Marché du samedi | November 2027 | 20 | 4 | 1 396,00 € | 277,36 € | 68,40 € | 120,00 € | 0,00 € | 13,91 h |
| Marché du samedi | December 2027 | 21 | 4 | 1 396,00 € | 277,36 € | 68,40 € | 120,00 € | 0,00 € | 13,91 h |
| Brunch du dimanche | January 2027 | 0 | 0 | 0,00 € | 0,00 € | 0,00 € | 0,00 € | 0,00 € | 0,00 h |
| Brunch du dimanche | February 2027 | 20 | 14 | 350,00 € | 24,96 € | 0,00 € | 0,00 € | 70,00 € | 6,00 h |
| Brunch du dimanche | March 2027 | 22 | 14 | 350,00 € | 24,96 € | 0,00 € | 0,00 € | 70,00 € | 6,00 h |
| Brunch du dimanche | April 2027 | 21 | 14 | 350,00 € | 24,96 € | 0,00 € | 0,00 € | 70,00 € | 6,00 h |
| Brunch du dimanche | May 2027 | 24 | 26 | 650,00 € | 46,35 € | 0,00 € | 0,00 € | 70,00 € | 6,00 h |
| Brunch du dimanche | June 2027 | 25 | 26 | 650,00 € | 46,35 € | 0,00 € | 0,00 € | 70,00 € | 6,00 h |
| Brunch du dimanche | July 2027 | 26 | 26 | 650,00 € | 46,35 € | 0,00 € | 0,00 € | 70,00 € | 6,00 h |
| Brunch du dimanche | August 2027 | 26 | 26 | 650,00 € | 46,35 € | 0,00 € | 0,00 € | 70,00 € | 6,00 h |
| Brunch du dimanche | September 2027 | 24 | 26 | 650,00 € | 46,35 € | 0,00 € | 0,00 € | 70,00 € | 6,00 h |
| Brunch du dimanche | October 2027 | 22 | 14 | 350,00 € | 24,96 € | 0,00 € | 0,00 € | 70,00 € | 6,00 h |
| Brunch du dimanche | November 2027 | 20 | 14 | 350,00 € | 24,96 € | 0,00 € | 0,00 € | 70,00 € | 6,00 h |
| Brunch du dimanche | December 2027 | 21 | 14 | 350,00 € | 24,96 € | 0,00 € | 0,00 € | 70,00 € | 6,00 h |
| Goûters d'entreprise | January 2027 | 0 |  | 0,00 € | 0,00 € | 0,00 € | 0,00 € | 0,00 € | 0,00 h |
| Goûters d'entreprise | February 2027 | 20 |  | 160,00 € | 20,70 € | 0,00 € | 0,00 € | 0,00 € | 1,60 h |
| Goûters d'entreprise | March 2027 | 22 |  | 160,00 € | 20,70 € | 0,00 € | 0,00 € | 0,00 € | 1,60 h |
| Goûters d'entreprise | April 2027 | 21 |  | 240,00 € | 31,05 € | 0,00 € | 0,00 € | 0,00 € | 2,40 h |
| Goûters d'entreprise | May 2027 | 24 |  | 320,00 € | 41,40 € | 0,00 € | 0,00 € | 0,00 € | 3,20 h |
| Goûters d'entreprise | June 2027 | 25 |  | 400,00 € | 51,75 € | 0,00 € | 0,00 € | 0,00 € | 4,00 h |
| Goûters d'entreprise | July 2027 | 26 |  | 560,00 € | 72,45 € | 0,00 € | 0,00 € | 0,00 € | 5,60 h |
| Goûters d'entreprise | August 2027 | 26 |  | 560,00 € | 72,45 € | 0,00 € | 0,00 € | 0,00 € | 5,60 h |
| Goûters d'entreprise | September 2027 | 24 |  | 480,00 € | 62,10 € | 0,00 € | 0,00 € | 0,00 € | 4,80 h |
| Goûters d'entreprise | October 2027 | 22 |  | 320,00 € | 41,40 € | 0,00 € | 0,00 € | 0,00 € | 3,20 h |
| Goûters d'entreprise | November 2027 | 20 |  | 320,00 € | 41,40 € | 0,00 € | 0,00 € | 0,00 € | 3,20 h |
| Goûters d'entreprise | December 2027 | 21 |  | 480,00 € | 62,10 € | 0,00 € | 0,00 € | 0,00 € | 4,80 h |

| Month | Days | Season | Turnover | Hours |
| --- | --- | --- | --- | --- |
| January 2027 | 0 | closed | 0,00 € | 0,00 h |
| February 2027 | 20 | winter | 3 814,00 € | 37,51 h |
| March 2027 | 22 | winter | 4 004,80 € | 39,11 h |
| April 2027 | 21 | winter | 3 989,40 € | 39,11 h |
| May 2027 | 24 | summer | 5 800,40 € | 51,91 h |
| June 2027 | 25 | summer | 6 023,50 € | 53,91 h |
| July 2027 | 26 | summer | 6 326,60 € | 56,71 h |
| August 2027 | 26 | summer | 6 326,60 € | 56,71 h |
| September 2027 | 24 | summer | 5 960,40 € | 53,51 h |
| October 2027 | 22 | winter | 4 164,80 € | 40,71 h |
| November 2027 | 20 | winter | 3 974,00 € | 39,11 h |
| December 2027 | 21 | winter | 4 229,40 € | 41,51 h |

| Sale over the year | Units | Dates | Turnover | Cost | Flat amounts | Placement | Helper | Hours |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Salon de thé | 3 762 |  | 29 907,90 € | 2 247,61 € | 0,00 € | 0,00 € | 0,00 € | 250,80 h |
| Marché du samedi | 44 |  | 15 356,00 € | 3 050,97 € | 752,40 € | 1 320,00 € | 0,00 € | 153,02 h |
| Brunch du dimanche | 214 | 11 | 5 350,00 € | 381,52 € | 0,00 € | 0,00 € | 770,00 € | 66,00 h |
| Goûters d'entreprise |  |  | 4 000,00 € | 517,50 € | 0,00 € | 0,00 € | 0,00 € | 40,00 h |

Days open: 251

Months open: 11

Turnover: 54 613,90 €

Hours: 509,82 h

Busiest month: July 2027

Hours of the busiest month: 56,71 h

## The result of the first year

The result of each month of the first year and of the year, from the sales of the first case: the variable costs, the charges of each month and those of each year spread over its months (1 080 € and 55 € each month), the staff, the start that is a charge, the depreciation (2 553,33 € a year), the interest of the loans of the third case, the contributions at 13 % of the turnover, and what is left against the 1 800 € aimed for, over 115 h a month; then the break-even without pay and with it.

| Month | Turnover | Material | Channel fees | Margin | Charges | Staff | Start | Depreciation | Interest | Result | Contributions | Left |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| January 2027 | 0,00 € | 0,00 € | 0,00 € | 0,00 € | 1 135,00 € | 0,00 € | 250,00 € | 212,78 € | 0,00 € | -1 597,78 € | 0,00 € | -1 597,78 € |
| February 2027 | 3 814,00 € | 466,41 € | 268,86 € | 3 078,74 € | 1 135,00 € | 70,00 € | 0,00 € | 212,78 € | 33,33 € | 1 627,63 € | 495,82 € | 1 131,81 € |
| March 2027 | 4 004,80 € | 480,75 € | 274,10 € | 3 249,95 € | 1 135,00 € | 70,00 € | 0,00 € | 212,78 € | 32,83 € | 1 799,34 € | 520,62 € | 1 278,72 € |
| April 2027 | 3 989,40 € | 483,93 € | 273,68 € | 3 231,79 € | 1 135,00 € | 70,00 € | 0,00 € | 212,78 € | 32,33 € | 1 781,69 € | 518,62 € | 1 263,06 € |
| May 2027 | 5 800,40 € | 623,21 € | 323,48 € | 4 853,71 € | 1 135,00 € | 70,00 € | 0,00 € | 212,78 € | 31,82 € | 3 404,11 € | 754,05 € | 2 650,06 € |
| June 2027 | 6 023,50 € | 644,32 € | 329,62 € | 5 049,57 € | 1 135,00 € | 70,00 € | 0,00 € | 212,78 € | 31,31 € | 3 600,48 € | 783,06 € | 2 817,42 € |
| July 2027 | 6 326,60 € | 675,77 € | 337,95 € | 5 312,88 € | 1 135,00 € | 1 207,50 € | 0,00 € | 212,78 € | 30,80 € | 2 726,80 € | 822,46 € | 1 904,34 € |
| August 2027 | 6 326,60 € | 675,77 € | 337,95 € | 5 312,88 € | 1 135,00 € | 1 207,50 € | 0,00 € | 212,78 € | 30,29 € | 2 727,31 € | 822,46 € | 1 904,85 € |
| September 2027 | 5 960,40 € | 643,91 € | 327,88 € | 4 988,61 € | 1 135,00 € | 70,00 € | 0,00 € | 212,78 € | 29,78 € | 3 541,05 € | 774,85 € | 2 766,20 € |
| October 2027 | 4 164,80 € | 501,45 € | 278,50 € | 3 384,85 € | 1 135,00 € | 70,00 € | 0,00 € | 212,78 € | 29,26 € | 1 937,81 € | 541,42 € | 1 396,39 € |
| November 2027 | 3 974,00 € | 487,11 € | 273,26 € | 3 213,64 € | 1 135,00 € | 70,00 € | 0,00 € | 212,78 € | 28,75 € | 1 767,11 € | 516,62 € | 1 250,49 € |
| December 2027 | 4 229,40 € | 514,98 € | 280,28 € | 3 434,14 € | 1 135,00 € | 70,00 € | 0,00 € | 212,78 € | 28,23 € | 1 988,14 € | 549,82 € | 1 438,31 € |

| Share | Rate | On | Year |
| --- | --- | --- | --- |
| Carte bancaire | 1,75 % | Salon de thé, Brunch du dimanche, Goûters d'entreprise | 687,01 € |
| Hygiène et entretien | 1 % | every sale | 546,14 € |

Turnover: 54 613,90 €

Material, packaging and energy: 6 197,61 €

Flat amounts: 752,40 €

Placement: 1 320,00 €

Shares of sales: 1 233,15 €

Channel fees: 3 305,55 €

Variable costs: 9 503,16 €

Margin on variable costs: 45 110,74 €

Margin rate: 82,6 %

Charges of each month and each year: 13 620,00 €

Staff: 3 045,00 €

Start: 250,00 €

Depreciation: 2 553,33 €

Interest: 338,73 €

Result: 25 303,68 €

Contributions: 7 099,81 €

Left: 18 203,87 €

Left a month: 1 516,99 €

Under the pay aimed for: 283,01 €

Left an hour: 13,19 €

Break-even without pay: 28 458,68 €

Reached without pay: July 2027

Break-even with pay: 59 493,44 €

Reached with pay: none

Missing to the break-even with pay: 4 879,54 €

## The loans and the cash plan of the first year

The two loans, each payment of their schedules, then the cash plan of the first year month by month and its financing plan, with those of years 2 and 3 from the fourth case. The bank loan pays 10 000 € × 1/300 ÷ (1 - (301/300) to the power of minus 60), 184,17 € rounded to the cent, its first interest 10 000 € × 1/300, 33,33 € rounded; the honour loan pays 4 000 € over 48 months, 83,33 €, the last payment taking the 83,49 € left.

| Loan | Amount | Yearly rate | Months | Deferral | Payment | First payment | Last payment | Interest |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Emprunt bancaire | 10 000 € | 4 % | 60 | 0 | 184,17 € | February 2027 | January 2032 | 1 049,88 € |
| Prêt d'honneur | 4 000 € | 0 % | 48 | 6 | 83,33 € | August 2027 | July 2031 | 0,00 € |

| Schedule | Month | Payment | Interest | Capital | Left |
| --- | --- | --- | --- | --- | --- |
| Emprunt bancaire | February 2027 | 184,17 € | 33,33 € | 150,84 € | 9 849,16 € |
| Emprunt bancaire | March 2027 | 184,17 € | 32,83 € | 151,34 € | 9 697,82 € |
| Emprunt bancaire | April 2027 | 184,17 € | 32,33 € | 151,84 € | 9 545,98 € |
| Emprunt bancaire | May 2027 | 184,17 € | 31,82 € | 152,35 € | 9 393,63 € |
| Emprunt bancaire | June 2027 | 184,17 € | 31,31 € | 152,86 € | 9 240,77 € |
| Emprunt bancaire | July 2027 | 184,17 € | 30,80 € | 153,37 € | 9 087,40 € |
| Emprunt bancaire | August 2027 | 184,17 € | 30,29 € | 153,88 € | 8 933,52 € |
| Emprunt bancaire | September 2027 | 184,17 € | 29,78 € | 154,39 € | 8 779,13 € |
| Emprunt bancaire | October 2027 | 184,17 € | 29,26 € | 154,91 € | 8 624,22 € |
| Emprunt bancaire | November 2027 | 184,17 € | 28,75 € | 155,42 € | 8 468,80 € |
| Emprunt bancaire | December 2027 | 184,17 € | 28,23 € | 155,94 € | 8 312,86 € |
| Emprunt bancaire | January 2028 | 184,17 € | 27,71 € | 156,46 € | 8 156,40 € |
| Emprunt bancaire | February 2028 | 184,17 € | 27,19 € | 156,98 € | 7 999,42 € |
| Emprunt bancaire | March 2028 | 184,17 € | 26,66 € | 157,51 € | 7 841,91 € |
| Emprunt bancaire | April 2028 | 184,17 € | 26,14 € | 158,03 € | 7 683,88 € |
| Emprunt bancaire | May 2028 | 184,17 € | 25,61 € | 158,56 € | 7 525,32 € |
| Emprunt bancaire | June 2028 | 184,17 € | 25,08 € | 159,09 € | 7 366,23 € |
| Emprunt bancaire | July 2028 | 184,17 € | 24,55 € | 159,62 € | 7 206,61 € |
| Emprunt bancaire | August 2028 | 184,17 € | 24,02 € | 160,15 € | 7 046,46 € |
| Emprunt bancaire | September 2028 | 184,17 € | 23,49 € | 160,68 € | 6 885,78 € |
| Emprunt bancaire | October 2028 | 184,17 € | 22,95 € | 161,22 € | 6 724,56 € |
| Emprunt bancaire | November 2028 | 184,17 € | 22,42 € | 161,75 € | 6 562,81 € |
| Emprunt bancaire | December 2028 | 184,17 € | 21,88 € | 162,29 € | 6 400,52 € |
| Emprunt bancaire | January 2029 | 184,17 € | 21,34 € | 162,83 € | 6 237,69 € |
| Emprunt bancaire | February 2029 | 184,17 € | 20,79 € | 163,38 € | 6 074,31 € |
| Emprunt bancaire | March 2029 | 184,17 € | 20,25 € | 163,92 € | 5 910,39 € |
| Emprunt bancaire | April 2029 | 184,17 € | 19,70 € | 164,47 € | 5 745,92 € |
| Emprunt bancaire | May 2029 | 184,17 € | 19,15 € | 165,02 € | 5 580,90 € |
| Emprunt bancaire | June 2029 | 184,17 € | 18,60 € | 165,57 € | 5 415,33 € |
| Emprunt bancaire | July 2029 | 184,17 € | 18,05 € | 166,12 € | 5 249,21 € |
| Emprunt bancaire | August 2029 | 184,17 € | 17,50 € | 166,67 € | 5 082,54 € |
| Emprunt bancaire | September 2029 | 184,17 € | 16,94 € | 167,23 € | 4 915,31 € |
| Emprunt bancaire | October 2029 | 184,17 € | 16,38 € | 167,79 € | 4 747,52 € |
| Emprunt bancaire | November 2029 | 184,17 € | 15,83 € | 168,34 € | 4 579,18 € |
| Emprunt bancaire | December 2029 | 184,17 € | 15,26 € | 168,91 € | 4 410,27 € |
| Emprunt bancaire | January 2030 | 184,17 € | 14,70 € | 169,47 € | 4 240,80 € |
| Emprunt bancaire | February 2030 | 184,17 € | 14,14 € | 170,03 € | 4 070,77 € |
| Emprunt bancaire | March 2030 | 184,17 € | 13,57 € | 170,60 € | 3 900,17 € |
| Emprunt bancaire | April 2030 | 184,17 € | 13,00 € | 171,17 € | 3 729,00 € |
| Emprunt bancaire | May 2030 | 184,17 € | 12,43 € | 171,74 € | 3 557,26 € |
| Emprunt bancaire | June 2030 | 184,17 € | 11,86 € | 172,31 € | 3 384,95 € |
| Emprunt bancaire | July 2030 | 184,17 € | 11,28 € | 172,89 € | 3 212,06 € |
| Emprunt bancaire | August 2030 | 184,17 € | 10,71 € | 173,46 € | 3 038,60 € |
| Emprunt bancaire | September 2030 | 184,17 € | 10,13 € | 174,04 € | 2 864,56 € |
| Emprunt bancaire | October 2030 | 184,17 € | 9,55 € | 174,62 € | 2 689,94 € |
| Emprunt bancaire | November 2030 | 184,17 € | 8,97 € | 175,20 € | 2 514,74 € |
| Emprunt bancaire | December 2030 | 184,17 € | 8,38 € | 175,79 € | 2 338,95 € |
| Emprunt bancaire | January 2031 | 184,17 € | 7,80 € | 176,37 € | 2 162,58 € |
| Emprunt bancaire | February 2031 | 184,17 € | 7,21 € | 176,96 € | 1 985,62 € |
| Emprunt bancaire | March 2031 | 184,17 € | 6,62 € | 177,55 € | 1 808,07 € |
| Emprunt bancaire | April 2031 | 184,17 € | 6,03 € | 178,14 € | 1 629,93 € |
| Emprunt bancaire | May 2031 | 184,17 € | 5,43 € | 178,74 € | 1 451,19 € |
| Emprunt bancaire | June 2031 | 184,17 € | 4,84 € | 179,33 € | 1 271,86 € |
| Emprunt bancaire | July 2031 | 184,17 € | 4,24 € | 179,93 € | 1 091,93 € |
| Emprunt bancaire | August 2031 | 184,17 € | 3,64 € | 180,53 € | 911,40 € |
| Emprunt bancaire | September 2031 | 184,17 € | 3,04 € | 181,13 € | 730,27 € |
| Emprunt bancaire | October 2031 | 184,17 € | 2,43 € | 181,74 € | 548,53 € |
| Emprunt bancaire | November 2031 | 184,17 € | 1,83 € | 182,34 € | 366,19 € |
| Emprunt bancaire | December 2031 | 184,17 € | 1,22 € | 182,95 € | 183,24 € |
| Emprunt bancaire | January 2032 | 183,85 € | 0,61 € | 183,24 € | 0,00 € |
| Prêt d'honneur | August 2027 | 83,33 € | 0,00 € | 83,33 € | 3 916,67 € |
| Prêt d'honneur | September 2027 | 83,33 € | 0,00 € | 83,33 € | 3 833,34 € |
| Prêt d'honneur | October 2027 | 83,33 € | 0,00 € | 83,33 € | 3 750,01 € |
| Prêt d'honneur | November 2027 | 83,33 € | 0,00 € | 83,33 € | 3 666,68 € |
| Prêt d'honneur | December 2027 | 83,33 € | 0,00 € | 83,33 € | 3 583,35 € |
| Prêt d'honneur | January 2028 | 83,33 € | 0,00 € | 83,33 € | 3 500,02 € |
| Prêt d'honneur | February 2028 | 83,33 € | 0,00 € | 83,33 € | 3 416,69 € |
| Prêt d'honneur | March 2028 | 83,33 € | 0,00 € | 83,33 € | 3 333,36 € |
| Prêt d'honneur | April 2028 | 83,33 € | 0,00 € | 83,33 € | 3 250,03 € |
| Prêt d'honneur | May 2028 | 83,33 € | 0,00 € | 83,33 € | 3 166,70 € |
| Prêt d'honneur | June 2028 | 83,33 € | 0,00 € | 83,33 € | 3 083,37 € |
| Prêt d'honneur | July 2028 | 83,33 € | 0,00 € | 83,33 € | 3 000,04 € |
| Prêt d'honneur | August 2028 | 83,33 € | 0,00 € | 83,33 € | 2 916,71 € |
| Prêt d'honneur | September 2028 | 83,33 € | 0,00 € | 83,33 € | 2 833,38 € |
| Prêt d'honneur | October 2028 | 83,33 € | 0,00 € | 83,33 € | 2 750,05 € |
| Prêt d'honneur | November 2028 | 83,33 € | 0,00 € | 83,33 € | 2 666,72 € |
| Prêt d'honneur | December 2028 | 83,33 € | 0,00 € | 83,33 € | 2 583,39 € |
| Prêt d'honneur | January 2029 | 83,33 € | 0,00 € | 83,33 € | 2 500,06 € |
| Prêt d'honneur | February 2029 | 83,33 € | 0,00 € | 83,33 € | 2 416,73 € |
| Prêt d'honneur | March 2029 | 83,33 € | 0,00 € | 83,33 € | 2 333,40 € |
| Prêt d'honneur | April 2029 | 83,33 € | 0,00 € | 83,33 € | 2 250,07 € |
| Prêt d'honneur | May 2029 | 83,33 € | 0,00 € | 83,33 € | 2 166,74 € |
| Prêt d'honneur | June 2029 | 83,33 € | 0,00 € | 83,33 € | 2 083,41 € |
| Prêt d'honneur | July 2029 | 83,33 € | 0,00 € | 83,33 € | 2 000,08 € |
| Prêt d'honneur | August 2029 | 83,33 € | 0,00 € | 83,33 € | 1 916,75 € |
| Prêt d'honneur | September 2029 | 83,33 € | 0,00 € | 83,33 € | 1 833,42 € |
| Prêt d'honneur | October 2029 | 83,33 € | 0,00 € | 83,33 € | 1 750,09 € |
| Prêt d'honneur | November 2029 | 83,33 € | 0,00 € | 83,33 € | 1 666,76 € |
| Prêt d'honneur | December 2029 | 83,33 € | 0,00 € | 83,33 € | 1 583,43 € |
| Prêt d'honneur | January 2030 | 83,33 € | 0,00 € | 83,33 € | 1 500,10 € |
| Prêt d'honneur | February 2030 | 83,33 € | 0,00 € | 83,33 € | 1 416,77 € |
| Prêt d'honneur | March 2030 | 83,33 € | 0,00 € | 83,33 € | 1 333,44 € |
| Prêt d'honneur | April 2030 | 83,33 € | 0,00 € | 83,33 € | 1 250,11 € |
| Prêt d'honneur | May 2030 | 83,33 € | 0,00 € | 83,33 € | 1 166,78 € |
| Prêt d'honneur | June 2030 | 83,33 € | 0,00 € | 83,33 € | 1 083,45 € |
| Prêt d'honneur | July 2030 | 83,33 € | 0,00 € | 83,33 € | 1 000,12 € |
| Prêt d'honneur | August 2030 | 83,33 € | 0,00 € | 83,33 € | 916,79 € |
| Prêt d'honneur | September 2030 | 83,33 € | 0,00 € | 83,33 € | 833,46 € |
| Prêt d'honneur | October 2030 | 83,33 € | 0,00 € | 83,33 € | 750,13 € |
| Prêt d'honneur | November 2030 | 83,33 € | 0,00 € | 83,33 € | 666,80 € |
| Prêt d'honneur | December 2030 | 83,33 € | 0,00 € | 83,33 € | 583,47 € |
| Prêt d'honneur | January 2031 | 83,33 € | 0,00 € | 83,33 € | 500,14 € |
| Prêt d'honneur | February 2031 | 83,33 € | 0,00 € | 83,33 € | 416,81 € |
| Prêt d'honneur | March 2031 | 83,33 € | 0,00 € | 83,33 € | 333,48 € |
| Prêt d'honneur | April 2031 | 83,33 € | 0,00 € | 83,33 € | 250,15 € |
| Prêt d'honneur | May 2031 | 83,33 € | 0,00 € | 83,33 € | 166,82 € |
| Prêt d'honneur | June 2031 | 83,33 € | 0,00 € | 83,33 € | 83,49 € |
| Prêt d'honneur | July 2031 | 83,49 € | 0,00 € | 83,49 € | 0,00 € |

| Month | Start | Aid | Sales | Variable costs | Staff | Charges | Contributions | Interest | Capital | Drawings | Flow | End |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| January 2027 | 7 850,00 € | 0,00 € | 0,00 € | 0,00 € | 0,00 € | 1 080,00 € | 0,00 € | 0,00 € | 0,00 € | 0,00 € | 6 770,00 € | 6 770,00 € |
| February 2027 | 0,00 € | 0,00 € | 3 814,00 € | 735,26 € | 70,00 € | 1 080,00 € | 495,82 € | 33,33 € | 150,84 € | 1 800,00 € | -551,25 € | 6 218,75 € |
| March 2027 | 0,00 € | 0,00 € | 4 004,80 € | 754,85 € | 70,00 € | 1 140,00 € | 520,62 € | 32,83 € | 151,34 € | 1 800,00 € | -464,84 € | 5 753,90 € |
| April 2027 | 0,00 € | 1 500,00 € | 3 989,40 € | 757,61 € | 70,00 € | 1 080,00 € | 518,62 € | 32,33 € | 151,84 € | 1 800,00 € | 1 079,00 € | 6 832,90 € |
| May 2027 | 0,00 € | 0,00 € | 5 800,40 € | 946,69 € | 70,00 € | 1 080,00 € | 754,05 € | 31,82 € | 152,35 € | 1 800,00 € | 965,48 € | 7 798,39 € |
| June 2027 | 0,00 € | 0,00 € | 6 023,50 € | 973,93 € | 70,00 € | 1 080,00 € | 783,06 € | 31,31 € | 152,86 € | 1 800,00 € | 1 132,34 € | 8 930,73 € |
| July 2027 | 0,00 € | 0,00 € | 6 326,60 € | 1 013,72 € | 1 207,50 € | 1 080,00 € | 822,46 € | 30,80 € | 153,37 € | 1 800,00 € | 218,75 € | 9 149,48 € |
| August 2027 | 0,00 € | 0,00 € | 6 326,60 € | 1 013,72 € | 1 207,50 € | 1 080,00 € | 822,46 € | 30,29 € | 237,21 € | 1 800,00 € | 135,42 € | 9 284,90 € |
| September 2027 | 0,00 € | 0,00 € | 5 960,40 € | 971,79 € | 70,00 € | 1 080,00 € | 774,85 € | 29,78 € | 237,72 € | 1 800,00 € | 996,25 € | 10 281,15 € |
| October 2027 | 0,00 € | 0,00 € | 4 164,80 € | 779,95 € | 70,00 € | 1 080,00 € | 541,42 € | 29,26 € | 238,24 € | 1 800,00 € | -374,07 € | 9 907,08 € |
| November 2027 | 0,00 € | 0,00 € | 3 974,00 € | 760,36 € | 70,00 € | 1 080,00 € | 516,62 € | 28,75 € | 238,75 € | 1 800,00 € | -520,48 € | 9 386,59 € |
| December 2027 | 0,00 € | 0,00 € | 4 229,40 € | 795,26 € | 70,00 € | 1 680,00 € | 549,82 € | 28,23 € | 239,27 € | 1 800,00 € | -933,18 € | 8 453,41 € |

Start: 7 850,00 €

Lowest: 5 753,90 €

Lowest month: March 2027

Highest: 10 281,15 €

Highest month: September 2027

End of the year: 8 453,41 €

| Financing plan | Year 1 | Year 2 | Year 3 |
| --- | --- | --- | --- |
| Investments | 12 500,00 € | 0,00 € | 0,00 € |
| Deposit and stock | 1 400,00 € | 0,00 € | 0,00 € |
| Capital repaid | 2 103,79 € | 2 912,30 € | 2 990,21 € |
| Drawings | 19 800,00 € | 21 600,00 € | 21 600,00 € |
| Needs | 35 803,79 € | 24 512,30 € | 24 590,21 € |
| Own contribution | 8 000,00 € | 0,00 € | 0,00 € |
| Loans | 14 000,00 € | 0,00 € | 0,00 € |
| Aids | 1 500,00 € | 0,00 € | 0,00 € |
| Self-financing capacity | 20 757,20 € | 24 089,11 € | 25 619,61 € |
| Resources | 44 257,20 € | 24 089,11 € | 25 619,61 € |
| Change of the cash | 8 453,41 € | -423,19 € | 1 029,40 € |

## Years 2 and 3

The three years side by side: year 2 sells every unit of year 1 at 108 %, year 3 at 108 % × 105 %, each with the charges as dated, the rent at 450 € from January 2029. The cash plan of each year starts from the end of the year before, the CFE paid each December.

| Year | Turnover | Variable costs | Margin | Charges | Staff | Depreciation | Interest | Result | Contributions | Left | Lowest | Lowest month | End |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2027 | 54 613,90 € | 9 503,16 € | 45 110,74 € | 13 620,00 € | 3 045,00 € | 2 553,33 € | 338,73 € | 25 303,68 € | 7 099,81 € | 18 203,87 € | 5 753,90 € | March 2027 | 8 453,41 € |
| 2028 | 58 983,01 € | 10 263,41 € | 48 719,60 € | 13 620,00 € | 3 045,00 € | 2 553,33 € | 297,70 € | 29 203,57 € | 7 667,79 € | 21 535,77 € | 4 260,86 € | April 2028 | 8 030,22 € |
| 2029 | 61 932,16 € | 10 776,58 € | 51 155,58 € | 14 220,00 € | 3 045,00 € | 2 553,33 € | 219,79 € | 31 117,46 € | 8 051,18 € | 23 066,27 € | 4 071,04 € | April 2029 | 9 059,62 € |

## Scenarios, the sensitivity and an incomplete cost

The first year of the base, of each scenario of the set and of the sensitivity, then of the base with one sale added, "Commandes de fêtes", 3 600 € over the year on Commande, among the sales the card is taken on, 1 h for each 100 €. Its cost follows the five products of Commande, among them the entremets, whose cost misses the purée de framboise without an offer and the step of an oven the venue does not have: its cost is what it costs at least, so are the variable costs and the break-even, and what is left and the cash are at most.

| Product | Channel | Price | Material | Energy | Channel costs | Cost | Cost rate | Working time |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Tartelette citron meringuée | Commande | 5,50 € | 0,7998 € | 17/384 € | 0,28 € | 269777/240000 € | 269777/13200 % | 6 min |
| Paris-brest individuel | Commande | 4,80 € | 0,98 € | 0,06 € | 0,28 € | 1,32 € | 27,5 % | 3,8 min |
| Entremets framboise | Commande | 48,00 € | at least 9,40 € | at least 0,00 € | 0,00 € | at least 9,40 € | at least 235/12 % | 15 min |
| Flan vanille | Commande | 3,80 € | 0,621625 € | 0,09375 € | 0,00 € | 0,715375 € | 5723/304 % | 2,5 min |
| Limonade 33 cl | Commande | 3,50 € | 1,10 € | 0,00 € | 0,00 € | 1,10 € | 220/7 % | 0 min |

Cost rate of an amount on Commande: at least 103383083/4389000 %

| Month | Share | Turnover | Cost | Hours |
| --- | --- | --- | --- | --- |
| January 2027 | 0 % | 0,00 € | at least 0,00 € | 0,00 h |
| February 2027 | 4 % | 144,00 € | at least 33,92 € | 1,44 h |
| March 2027 | 6 % | 216,00 € | at least 50,88 € | 2,16 h |
| April 2027 | 14 % | 504,00 € | at least 118,72 € | 5,04 h |
| May 2027 | 14 % | 504,00 € | at least 118,72 € | 5,04 h |
| June 2027 | 8 % | 288,00 € | at least 67,84 € | 2,88 h |
| July 2027 | 4 % | 144,00 € | at least 33,92 € | 1,44 h |
| August 2027 | 2 % | 72,00 € | at least 16,96 € | 0,72 h |
| September 2027 | 4 % | 144,00 € | at least 33,92 € | 1,44 h |
| October 2027 | 6 % | 216,00 € | at least 50,88 € | 2,16 h |
| November 2027 | 8 % | 288,00 € | at least 67,84 € | 2,88 h |
| December 2027 | 30 % | 1 080,00 € | at least 254,39 € | 10,80 h |

| Scenario | Turnover | Variable costs | Contributions | Left | Left a month | Lowest | Lowest month | Break-even without pay | Break-even with pay |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Base | 54 613,90 € | 9 503,16 € | 7 099,81 € | 18 203,87 € | 1 516,99 € | 5 753,90 € | March 2027 | 28 458,68 € | 59 493,44 € |
| Prudent | 42 891,12 € | 7 477,03 € | 5 575,85 € | 10 031,18 € | 835,93 € | 280,73 € | December 2027 | 28 471,75 € | 59 520,77 € |
| Ambitieux | 62 805,99 € | 10 928,63 € | 8 164,78 € | 23 905,51 € | 1 992,13 € | 6 550,74 € | March 2027 | 28 458,68 € | 59 493,44 € |
| Sales at 80 % | 43 691,12 € | 7 602,53 € | 5 679,85 € | 10 601,68 € | 883,47 € | 851,23 € | December 2027 | 28 458,68 € | 59 493,44 € |
| Sales at 90 % | 49 152,51 € | 8 552,84 € | 6 389,83 € | 14 402,78 € | 1 200,23 € | 4 652,32 € | December 2027 | 28 458,68 € | 59 493,44 € |
| Sales at 110 % | 60 075,29 € | 10 453,48 € | 7 809,79 € | 22 004,96 € | 1 833,75 € | 6 285,13 € | March 2027 | 28 458,68 € | 59 493,44 € |
| Sales at 120 % | 65 536,68 € | 11 403,79 € | 8 519,77 € | 25 806,06 € | 2 150,50 € | 6 735,33 € | February 2027 | 28 458,68 € | 59 493,44 € |
| With Commandes de fêtes | 58 213,90 € | at least 10 450,14 € | 7 567,81 € | at most 20 388,89 € | at most 1 699,07 € | at most 5 972,40 € | March 2027 | at least 28 685,64 € | at least 59 967,90 € |

# Reference cases of the allergens, the values and the labels

Each case of this fifth part is a recipe of the example data set (`src/recipes.rs` and `src/purchases.rs` of this crate): its allergens with what brings each, its traces, what is still to complete, its values for a batch component by component, its energy by Annex XIV, its values per 100 g and per piece as the screens and the labels write them, and its list of ingredients, computed by hand from the facts of its articles, typed on 30 November 2026 from their supplier's label. The allergens, the values and the list of ingredients of a recipe are proven against it (docs/decisions.md, "A recipe's allergens and nutrition values, in milestone AL", "One product label" and "The choices of the tickets of AL"; CPT-26.5, CPT-26.6 and CPT-26.8). The articles of the set and their facts, per 100 g in the order energy typed (kcal), fat, saturates, carbohydrate, sugars, protein, salt (g):

- Beurre doux 82 %: lait; "\*beurre\*"; 745, 82, 52, 0,7, 0,7, 0,7, 0,02.
- Farine T55: gluten, from blé; "farine de \*blé\*"; 349, 1,2, 0,2, 72, 1,5, 10, 0.
- Sucre semoule: none; "sucre"; 400, 0, 0, 100, 100, 0, 0.
- Oeufs entiers liquides: œufs; "\*œufs\*"; 140, 9,8, 2,8, 0,8, 0,8, 12,5, 0,35.
- Citron jaune: none; "jus de citron"; 29, 0,3, 0, 3, 2,5, 1,1, 0.
- Chocolat noir 64 %: soja, lait, traces of fruits à coque, its label naming no nut; "chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de \*soja\*, \*lait\* entier en poudre)"; 565, 41, 25, 38, 34, 8,1, 0,02.
- Purée de framboise: none; "framboise"; 50, 0,3, 0, 10, 10, 1, 0.
- Lait entier: lait; "\*lait\* entier"; 65, 3,6, 2,3, 4,8, 4,8, 3,2, 0,1.
- Thé vert en vrac, Café en grains, Thé matcha: none; their names; 290, 2, 0,3, 40, 0, 25, 0,01; 350, 15, 6, 30, 7, 13, 0,01; 320, 5, 1, 40, 0, 30, 0,01.
- Chocolat en poudre: none, traces of lait; its name; 400, 6, 3,5, 75, 70, 6, 0,1.
- Limonade 33 cl, resold as it is: none; its name; 40, 0, 0, 10, 10, 0, 0.
- Citron vert: neither allergens nor values typed, no name on the label.
- The packagings hold none.

The cereal that brings a gluten and the nut a fruit à coque names are recorded on the article (decided by Bram on 2026-12-24): the farine T55 records blé, and no article of the set contains nuts. The tables of the cases below name the allergen alone; the poster and the window labels, proven by their own tickets, print it with its kind, "Gluten (blé)".

How a case is computed:

- The allergens of a recipe are those of the articles it reaches, through its bases at any depth, in the order of Annex II of Regulation (EU) 1169/2011. Each is brought by the components of the recipe that reach it, in its order, each named as the recipe holds it, with its note, a component on demand said "sur demande", then, after "par", the articles that carry it, in the order they are reached. A name is written with its first letter lowered, unless its second is a capital too, and the line with a capital (choice 23).
- Its traces are those of the articles it reaches, less what it contains (choice 10). What is to complete is each article it reaches whose allergens are not typed.
- The weight a component puts into the bowl is its quantity in a mass, its loss not applied; in pieces, converted with the weight of a piece of the article (125 g for a citron jaune, 80 g for a citron vert); in millilitres, none, the set giving no weight of a litre. A base in a mass weighs its quantity; a base in pieces weighs the weight of its own ingredients for its yield times the pieces taken, none when one of its own has none ("The total weight of the ingredients of a recipe").
- What a component brings to a batch: an article, its weight times its values per 100 g, divided by 100; a base, its values for a batch times the share of its batch the recipe takes, its quantity divided by its yield. A component counts for nothing when its article has no values typed, when its weight is unknown, or when it is a recipe marked without nutrition values; a component on demand is left out (choice 9).
- The energy is calculated from the fat, the carbohydrate and the protein by the factors of Annex XIV, article 31(1): 9 kcal or 37 kJ a gram of fat, 4 kcal or 17 kJ a gram of carbohydrate or of protein. What each component brings is written in kcal; the batch in kJ and in kcal.
- Per piece divides the batch by the pieces of the yield. Per 100 g divides it by the pieces times the weight of a piece after baking, then multiplies by 100, or by the yield when it is a weight; without a weight after baking, per 100 g waits (choice 14). A recipe marked without nutrition values has none (choice 16).
- The values written are rounded by table 4 of the guidance of the Commission of December 2012, a half up: the energy to the unit; the fat, the carbohydrate, the sugars and the protein to the gram from 10 g, to 0,1 g under it and above 0,5 g, "< 0,5 g" at or under 0,5 g; the saturates the same with 0,1 g as the threshold; the salt to 0,1 g from 1 g, to 0,01 g under it and above 0,0125 g, "< 0,01 g" at or under 0,0125 g; "0 g" only for zero (choice 17).
- The list of ingredients gives the parts of the recipe in decreasing weight, equal weights in the order of the recipe, those whose weight is unknown last, a component on demand left out (article 18(1)). Each article is named by its name on the label, its name by default, the words it marks set in bold, here between double asterisks (article 21(1)); a base is followed by its own list in brackets, at any depth (Annex VII, part E; choice 24). The table of the parts gives each part, the base it is inside, and the weight it puts into the bowl of that base.

Every figure of a batch is exact, none rounded: a figure without a finite decimal writing is written as a fraction of whole numbers. Only the values per 100 g and per piece are rounded, as a screen and a label write them.

## Crème pâtissière vanille

A base whose yield is a weight: its values are per 100 g of its 1,8 kg, and it has no piece (choice 15). Its 2 160 g into the bowl give 1,8 kg once cooked.

Yield: 1,8 kg

Weight after baking: none

Nutrition values: drawn from the components

Allergens: 2 of 14

| Allergen | Brought by |
| --- | --- |
| Gluten | Farine T55, par farine T55 |
| Œufs | Oeufs entiers liquides, par oeufs entiers liquides |

Traces: none

To complete: none

| Component | Weight | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt | Energy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Oeufs entiers liquides | 1 400 g | 137,2 g | 39,2 g | 11,2 g | 11,2 g | 175 g | 4,9 g | 1 979,6 kcal |
| Sucre semoule | 560 g | 0 g | 0 g | 560 g | 560 g | 0 g | 0 g | 2 240 kcal |
| Farine T55 | 200 g | 2,4 g | 0,4 g | 144 g | 3 g | 20 g | 0 g | 677,6 kcal |
| Batch | 2 160 g | 139,6 g | 39,6 g | 715,2 g | 574,2 g | 195 g | 4,9 g | 4 897,2 kcal |

Energy of a batch: 20 638,6 kJ, 4 897,2 kcal

| Per | Energy | Energy | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 100 g | 1 147 kJ | 272 kcal | 7,8 g | 2,2 g | 40 g | 32 g | 11 g | 0,27 g |

List: **œufs**, sucre, farine de **blé**

| Part | Within | Weight |
| --- | --- | --- |
| œufs |  | 1 400 g |
| sucre |  | 560 g |
| farine de blé |  | 200 g |

## Pâte sucrée

A base whose yield is a weight, its values per 100 g of its 1,2 kg.

Yield: 1,2 kg

Weight after baking: none

Nutrition values: drawn from the components

Allergens: 3 of 14

| Allergen | Brought by |
| --- | --- |
| Gluten | Farine T55, par farine T55 |
| Œufs | Oeufs entiers liquides, par oeufs entiers liquides |
| Lait | Beurre doux 82 %, par beurre doux 82 % |

Traces: none

To complete: none

| Component | Weight | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt | Energy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Beurre doux 82 % | 450 g | 369 g | 234 g | 3,15 g | 3,15 g | 3,15 g | 0,09 g | 3 346,2 kcal |
| Sucre semoule | 300 g | 0 g | 0 g | 300 g | 300 g | 0 g | 0 g | 1 200 kcal |
| Oeufs entiers liquides | 100 g | 9,8 g | 2,8 g | 0,8 g | 0,8 g | 12,5 g | 0,35 g | 141,4 kcal |
| Farine T55 | 475 g | 5,7 g | 0,95 g | 342 g | 7,125 g | 47,5 g | 0 g | 1 609,3 kcal |
| Batch | 1 325 g | 384,5 g | 237,75 g | 645,95 g | 311,075 g | 63,15 g | 0,44 g | 6 296,9 kcal |

Energy of a batch: 26 281,2 kJ, 6 296,9 kcal

| Per | Energy | Energy | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 100 g | 2 190 kJ | 525 kcal | 32 g | 20 g | 54 g | 26 g | 5,3 g | 0,04 g |

List: farine de **blé**, **beurre**, sucre, **œufs**

| Part | Within | Weight |
| --- | --- | --- |
| farine de blé |  | 475 g |
| beurre |  | 450 g |
| sucre |  | 300 g |
| œufs |  | 100 g |

## Crème citron

A base holding a base: its 360 g of crème pâtissière vanille are a fifth of that cream's batch of 1,8 kg, and bring a fifth of its values; its list holds the cream's own in brackets. The 10 citrons jaunes weigh 10 × 125 g = 1 250 g into the bowl, their loss of 50 % not applied. 6 556,9 kcal for 1,5 kg are 437 kcal per 100 g, which the mockup `AL-M9-base` draws.

Yield: 1,5 kg

Weight after baking: none

Nutrition values: drawn from the components

Allergens: 3 of 14

| Allergen | Brought by |
| --- | --- |
| Gluten | Crème pâtissière vanille, par farine T55 |
| Œufs | Crème pâtissière vanille, oeufs entiers liquides, par oeufs entiers liquides |
| Lait | Beurre doux 82 %, par beurre doux 82 % |

Traces: none

To complete: none

| Component | Weight | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt | Energy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Citron jaune | 1 250 g | 3,75 g | 0 g | 37,5 g | 31,25 g | 13,75 g | 0 g | 238,75 kcal |
| Crème pâtissière vanille | 360 g | 27,92 g | 7,92 g | 143,04 g | 114,84 g | 39 g | 0,98 g | 979,44 kcal |
| Beurre doux 82 % | 460 g | 377,2 g | 239,2 g | 3,22 g | 3,22 g | 3,22 g | 0,092 g | 3 420,56 kcal |
| Sucre semoule | 400 g | 0 g | 0 g | 400 g | 400 g | 0 g | 0 g | 1 600 kcal |
| Oeufs entiers liquides | 225 g | 22,05 g | 6,3 g | 1,8 g | 1,8 g | 28,125 g | 0,7875 g | 318,15 kcal |
| Batch | 2 695 g | 430,92 g | 253,42 g | 585,56 g | 551,11 g | 84,095 g | 1,8595 g | 6 556,9 kcal |

Energy of a batch: 27 328,175 kJ, 6 556,9 kcal

| Per | Energy | Energy | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 100 g | 1 822 kJ | 437 kcal | 29 g | 17 g | 39 g | 37 g | 5,6 g | 0,12 g |

List: jus de citron, **beurre**, sucre, crème pâtissière vanille (**œufs**, sucre, farine de **blé**), **œufs**

| Part | Within | Weight |
| --- | --- | --- |
| jus de citron |  | 1 250 g |
| beurre |  | 460 g |
| sucre |  | 400 g |
| crème pâtissière vanille |  | 360 g |
| œufs | crème pâtissière vanille | 1 400 g |
| sucre | crème pâtissière vanille | 560 g |
| farine de blé | crème pâtissière vanille | 200 g |
| œufs |  | 225 g |

## Meringue italienne

A base whose yield is a weight, its values per 100 g of its 600 g.

Yield: 600 g

Weight after baking: none

Nutrition values: drawn from the components

Allergens: 1 of 14

| Allergen | Brought by |
| --- | --- |
| Œufs | Oeufs entiers liquides, par oeufs entiers liquides |

Traces: none

To complete: none

| Component | Weight | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt | Energy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Sucre semoule | 500 g | 0 g | 0 g | 500 g | 500 g | 0 g | 0 g | 2 000 kcal |
| Oeufs entiers liquides | 375 g | 36,75 g | 10,5 g | 3 g | 3 g | 46,875 g | 1,3125 g | 530,25 kcal |
| Batch | 875 g | 36,75 g | 10,5 g | 503 g | 503 g | 46,875 g | 1,3125 g | 2 530,25 kcal |

Energy of a batch: 10 707,625 kJ, 2 530,25 kcal

| Per | Energy | Energy | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 100 g | 1 785 kJ | 422 kcal | 6,1 g | 1,8 g | 84 g | 84 g | 7,8 g | 0,22 g |

List: sucre, **œufs**

| Part | Within | Weight |
| --- | --- | --- |
| sucre |  | 500 g |
| œufs |  | 375 g |

## Tartelette citron meringuée

The case of every screen of AL. Three allergens of the fourteen, the gluten of the crème citron reached through the crème pâtissière vanille two levels down; each component named as its recipe holds it, the butter with its note (gap G-26.5-1). The citron vert has no allergens typed: the recipe is to complete, and its eleven others are said "sous réserve de Citron vert" on the screens (choice 11). Its values count it for nothing, and its 80 g weigh in the list, though only its zest is used.

Each base brings its share of its batch: 600 g of the 1,5 kg of crème citron are 2/5 of it, 2/5 × 6 556,9 kcal = 2 622,76 kcal; 360 g of the 1,2 kg of pâte sucrée are 3/10 of it, 3/10 × 6 296,9 kcal = 1 889,07 kcal; 300 g of the 600 g of meringue italienne are half of it, 1 265,125 kcal; the butter's 20 g are 20 × 82 ÷ 100 = 16,4 g of fat and 0,14 g of carbohydrate and of protein, 9 × 16,4 + 4 × (0,14 + 0,14) = 148,72 kcal.

The batch holds 322,493 g of fat, 679,649 g of carbohydrate and 76,1605 g of protein: by Annex XIV, 9 × 322,493 + 4 × (679,649 + 76,1605) = 2 902,437 + 3 023,238 = 5 925,675 kcal, and 37 × 322,493 + 17 × (679,649 + 76,1605) = 11 932,241 + 12 848,7615 = 24 781,0025 kJ. Its 12 pieces of 100 g after baking weigh 1 200 g: per 100 g and per piece are the same, the batch divided by 12, 493,80625 kcal written 494 kcal and 2 065,0835 kJ written 2 065 kJ; 26,874 g of fat written 27 g, 15,695 g of saturates written 16 g, 56,637 g of carbohydrate written 57 g, 47,117 g of sugars written 47 g, 6,3467 g of protein written 6,3 g, 0,128 g of salt written 0,13 g.

The list puts each part by the weight it puts into the bowl: 600, 360, 300, 80 and 20 g; in the crème citron 1 250, 460, 400, 360 and 225 g; in the crème pâtissière vanille 1 400, 560 and 200 g.

Yield: 12 pieces

Weight after baking: 100 g

Nutrition values: drawn from the components

Allergens: 3 of 14

| Allergen | Brought by |
| --- | --- |
| Gluten | Crème citron, pâte sucrée, par farine T55 |
| Œufs | Crème citron, pâte sucrée, meringue italienne, par oeufs entiers liquides |
| Lait | Crème citron, pâte sucrée, beurre doux 82 % pour les moules, par beurre doux 82 % |

Traces: none

To complete: Citron vert

| Component | Weight | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt | Energy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Crème citron | 600 g | 172,368 g | 101,368 g | 234,224 g | 220,444 g | 33,638 g | 0,7438 g | 2 622,76 kcal |
| Pâte sucrée | 360 g | 115,35 g | 71,325 g | 193,785 g | 93,3225 g | 18,945 g | 0,132 g | 1 889,07 kcal |
| Meringue italienne | 300 g | 18,375 g | 5,25 g | 251,5 g | 251,5 g | 23,4375 g | 0,65625 g | 1 265,125 kcal |
| Beurre doux 82 % | 20 g | 16,4 g | 10,4 g | 0,14 g | 0,14 g | 0,14 g | 0,004 g | 148,72 kcal |
| Citron vert | 80 g | not typed | not typed | not typed | not typed | not typed | not typed | not typed |
| Batch | 1 360 g | 322,493 g | 188,343 g | 679,649 g | 565,4065 g | 76,1605 g | 1,53605 g | 5 925,675 kcal |

Energy of a batch: 24 781,0025 kJ, 5 925,675 kcal

| Per | Energy | Energy | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 100 g | 2 065 kJ | 494 kcal | 27 g | 16 g | 57 g | 47 g | 6,3 g | 0,13 g |
| piece | 2 065 kJ | 494 kcal | 27 g | 16 g | 57 g | 47 g | 6,3 g | 0,13 g |

List: crème citron (jus de citron, **beurre**, sucre, crème pâtissière vanille (**œufs**, sucre, farine de **blé**), **œufs**), pâte sucrée (farine de **blé**, **beurre**, sucre, **œufs**), meringue italienne (sucre, **œufs**), citron vert, **beurre**

| Part | Within | Weight |
| --- | --- | --- |
| crème citron |  | 600 g |
| jus de citron | crème citron | 1 250 g |
| beurre | crème citron | 460 g |
| sucre | crème citron | 400 g |
| crème pâtissière vanille | crème citron | 360 g |
| œufs | crème pâtissière vanille | 1 400 g |
| sucre | crème pâtissière vanille | 560 g |
| farine de blé | crème pâtissière vanille | 200 g |
| œufs | crème citron | 225 g |
| pâte sucrée |  | 360 g |
| farine de blé | pâte sucrée | 475 g |
| beurre | pâte sucrée | 450 g |
| sucre | pâte sucrée | 300 g |
| œufs | pâte sucrée | 100 g |
| meringue italienne |  | 300 g |
| sucre | meringue italienne | 500 g |
| œufs | meringue italienne | 375 g |
| citron vert |  | 80 g |
| beurre |  | 20 g |

## Flan vanille

Its 720 g of crème pâtissière vanille are 2/5 of that cream's batch. Its 8 parts of 140 g after baking weigh 1 120 g: per 100 g divides the batch by 11,2, per piece by 8, 367,3275 kcal written 367 kcal and 0,424375 g of salt written 0,42 g.

Yield: 8 pieces

Weight after baking: 140 g

Nutrition values: drawn from the components

Allergens: 2 of 14

| Allergen | Brought by |
| --- | --- |
| Gluten | Crème pâtissière vanille, par farine T55 |
| Œufs | Crème pâtissière vanille, oeufs entiers liquides, par oeufs entiers liquides |

Traces: none

To complete: none

| Component | Weight | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt | Energy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Crème pâtissière vanille | 720 g | 55,84 g | 15,84 g | 286,08 g | 229,68 g | 78 g | 1,96 g | 1 958,88 kcal |
| Oeufs entiers liquides | 410 g | 40,18 g | 11,48 g | 3,28 g | 3,28 g | 51,25 g | 1,435 g | 579,74 kcal |
| Sucre semoule | 100 g | 0 g | 0 g | 100 g | 100 g | 0 g | 0 g | 400 kcal |
| Batch | 1 230 g | 96,02 g | 27,32 g | 389,36 g | 332,96 g | 129,25 g | 3,395 g | 2 938,62 kcal |

Energy of a batch: 12 369,11 kJ, 2 938,62 kcal

| Per | Energy | Energy | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 100 g | 1 104 kJ | 262 kcal | 8,6 g | 2,4 g | 35 g | 30 g | 12 g | 0,30 g |
| piece | 1 546 kJ | 367 kcal | 12 g | 3,4 g | 49 g | 42 g | 16 g | 0,42 g |

List: crème pâtissière vanille (**œufs**, sucre, farine de **blé**), **œufs**, sucre

| Part | Within | Weight |
| --- | --- | --- |
| crème pâtissière vanille |  | 720 g |
| œufs | crème pâtissière vanille | 1 400 g |
| sucre | crème pâtissière vanille | 560 g |
| farine de blé | crème pâtissière vanille | 200 g |
| œufs |  | 410 g |
| sucre |  | 100 g |

## Cookie chocolat

The chocolat noir 64 % brings soja and lait, which its name on the label marks, and the trace of fruits à coque, which the cookie does not contain: "Peut contenir" (choice 10). The lait is brought by the butter too. The sucre and the oeufs weigh 200 g each and keep the order of the recipe in the list. The chocolate is 350 g of the 1 480 g, 23,6 % of the cookie, a compound ingredient above 2 % listed with its own ingredients.

Its 24 pieces of 55 g after baking weigh 1 320 g: per 100 g divides the batch by 13,2, per piece by 24, 284,5325 kcal written 285 kcal, rounded up from the half, and 3,98583 g of protein written 4,0 g.

Yield: 24 pieces

Weight after baking: 55 g

Nutrition values: drawn from the components

Allergens: 4 of 14

| Allergen | Brought by |
| --- | --- |
| Gluten | Farine T55, par farine T55 |
| Œufs | Oeufs entiers liquides, par oeufs entiers liquides |
| Soja | Chocolat noir 64 %, par chocolat noir 64 % |
| Lait | Beurre doux 82 %, chocolat noir 64 %, par beurre doux 82 %, chocolat noir 64 % |

| Trace | Brought by |
| --- | --- |
| Fruits à coque | Chocolat noir 64 %, par chocolat noir 64 % |

To complete: none

| Component | Weight | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt | Energy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Beurre doux 82 % | 330 g | 270,6 g | 171,6 g | 2,31 g | 2,31 g | 2,31 g | 0,066 g | 2 453,88 kcal |
| Sucre semoule | 200 g | 0 g | 0 g | 200 g | 200 g | 0 g | 0 g | 800 kcal |
| Farine T55 | 400 g | 4,8 g | 0,8 g | 288 g | 6 g | 40 g | 0 g | 1 355,2 kcal |
| Oeufs entiers liquides | 200 g | 19,6 g | 5,6 g | 1,6 g | 1,6 g | 25 g | 0,7 g | 282,8 kcal |
| Chocolat noir 64 % | 350 g | 143,5 g | 87,5 g | 133 g | 119 g | 28,35 g | 0,07 g | 1 936,9 kcal |
| Batch | 1 480 g | 438,5 g | 265,5 g | 624,91 g | 328,91 g | 95,66 g | 0,836 g | 6 828,78 kcal |

Energy of a batch: 28 474,19 kJ, 6 828,78 kcal

| Per | Energy | Energy | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 100 g | 2 157 kJ | 517 kcal | 33 g | 20 g | 47 g | 25 g | 7,2 g | 0,06 g |
| piece | 1 186 kJ | 285 kcal | 18 g | 11 g | 26 g | 14 g | 4,0 g | 0,03 g |

List: farine de **blé**, chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de **soja**, **lait** entier en poudre), **beurre**, sucre, **œufs**

| Part | Within | Weight |
| --- | --- | --- |
| farine de blé |  | 400 g |
| chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de soja, lait entier en poudre) |  | 350 g |
| beurre |  | 330 g |
| sucre |  | 200 g |
| œufs |  | 200 g |

## Financier

Its 30 pieces of 55 g after baking weigh 1 650 g: per 100 g divides the batch by 16,5, per piece by 30. The formula of the brunch holds two of them.

Yield: 30 pieces

Weight after baking: 55 g

Nutrition values: drawn from the components

Allergens: 3 of 14

| Allergen | Brought by |
| --- | --- |
| Gluten | Farine T55, par farine T55 |
| Œufs | Oeufs entiers liquides, par oeufs entiers liquides |
| Lait | Beurre doux 82 %, par beurre doux 82 % |

Traces: none

To complete: none

| Component | Weight | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt | Energy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Beurre doux 82 % | 500 g | 410 g | 260 g | 3,5 g | 3,5 g | 3,5 g | 0,1 g | 3 718 kcal |
| Sucre semoule | 560 g | 0 g | 0 g | 560 g | 560 g | 0 g | 0 g | 2 240 kcal |
| Farine T55 | 200 g | 2,4 g | 0,4 g | 144 g | 3 g | 20 g | 0 g | 677,6 kcal |
| Oeufs entiers liquides | 600 g | 58,8 g | 16,8 g | 4,8 g | 4,8 g | 75 g | 2,1 g | 848,4 kcal |
| Batch | 1 860 g | 471,2 g | 277,2 g | 712,3 g | 571,3 g | 98,5 g | 2,2 g | 7 484 kcal |

Energy of a batch: 31 218 kJ, 7 484 kcal

| Per | Energy | Energy | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 100 g | 1 892 kJ | 454 kcal | 29 g | 17 g | 43 g | 35 g | 6,0 g | 0,13 g |
| piece | 1 041 kJ | 249 kcal | 16 g | 9,2 g | 24 g | 19 g | 3,3 g | 0,07 g |

List: **œufs**, sucre, **beurre**, farine de **blé**

| Part | Within | Weight |
| --- | --- | --- |
| œufs |  | 600 g |
| sucre |  | 560 g |
| beurre |  | 500 g |
| farine de blé |  | 200 g |

## Paris-brest individuel

Its weight after baking is still to type: its values per piece are given, its batch divided by its 10 pieces, 620,514 kcal written 621 kcal and 2 576,857 kJ written 2 577 kJ, and per 100 g waits for "Poids après cuisson" (choice 14).

Yield: 10 pieces

Weight after baking: none

Nutrition values: drawn from the components

Allergens: 3 of 14

| Allergen | Brought by |
| --- | --- |
| Gluten | Crème pâtissière vanille, farine T55, par farine T55 |
| Œufs | Crème pâtissière vanille, oeufs entiers liquides, par oeufs entiers liquides |
| Lait | Beurre doux 82 %, par beurre doux 82 % |

Traces: none

To complete: none

| Component | Weight | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt | Energy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Crème pâtissière vanille | 360 g | 27,92 g | 7,92 g | 143,04 g | 114,84 g | 39 g | 0,98 g | 979,44 kcal |
| Beurre doux 82 % | 450 g | 369 g | 234 g | 3,15 g | 3,15 g | 3,15 g | 0,09 g | 3 346,2 kcal |
| Farine T55 | 200 g | 2,4 g | 0,4 g | 144 g | 3 g | 20 g | 0 g | 677,6 kcal |
| Oeufs entiers liquides | 850 g | 83,3 g | 23,8 g | 6,8 g | 6,8 g | 106,25 g | 2,975 g | 1 201,9 kcal |
| Batch | 1 860 g | 482,62 g | 266,12 g | 296,99 g | 127,79 g | 168,4 g | 4,045 g | 6 205,14 kcal |

Energy of a batch: 25 768,57 kJ, 6 205,14 kcal

| Per | Energy | Energy | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| piece | 2 577 kJ | 621 kcal | 48 g | 27 g | 30 g | 13 g | 17 g | 0,40 g |

List: **œufs**, **beurre**, crème pâtissière vanille (**œufs**, sucre, farine de **blé**), farine de **blé**

| Part | Within | Weight |
| --- | --- | --- |
| œufs |  | 850 g |
| beurre |  | 450 g |
| crème pâtissière vanille |  | 360 g |
| œufs | crème pâtissière vanille | 1 400 g |
| sucre | crème pâtissière vanille | 560 g |
| farine de blé | crème pâtissière vanille | 200 g |
| farine de blé |  | 200 g |

## Entremets framboise

The purée de framboise has values though no offer: its cost is incomplete, its values are not. The chocolat noir 64 % brings soja, lait and the trace of fruits à coque. Its 2 cakes of 1 300 g after baking weigh 2 600 g: per 100 g divides the batch by 26, per piece by 2, a cake of 1 300 g giving 18 182,83 kJ written 18 183 kJ and 4 349,46 kcal written 4 349 kcal.

Yield: 2 pieces

Weight after baking: 1 300 g

Nutrition values: drawn from the components

Allergens: 4 of 14

| Allergen | Brought by |
| --- | --- |
| Gluten | Farine T55, par farine T55 |
| Œufs | Oeufs entiers liquides, par oeufs entiers liquides |
| Soja | Chocolat noir 64 %, par chocolat noir 64 % |
| Lait | Chocolat noir 64 %, par chocolat noir 64 % |

| Trace | Brought by |
| --- | --- |
| Fruits à coque | Chocolat noir 64 %, par chocolat noir 64 % |

To complete: none

| Component | Weight | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt | Energy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Chocolat noir 64 % | 980 g | 401,8 g | 245 g | 372,4 g | 333,2 g | 79,38 g | 0,196 g | 5 423,32 kcal |
| Sucre semoule | 320 g | 0 g | 0 g | 320 g | 320 g | 0 g | 0 g | 1 280 kcal |
| Farine T55 | 200 g | 2,4 g | 0,4 g | 144 g | 3 g | 20 g | 0 g | 677,6 kcal |
| Oeufs entiers liquides | 800 g | 78,4 g | 22,4 g | 6,4 g | 6,4 g | 100 g | 2,8 g | 1 131,2 kcal |
| Purée de framboise | 400 g | 1,2 g | 0 g | 40 g | 40 g | 4 g | 0 g | 186,8 kcal |
| Batch | 2 700 g | 483,8 g | 267,8 g | 882,8 g | 702,6 g | 203,38 g | 2,996 g | 8 698,92 kcal |

Energy of a batch: 36 365,66 kJ, 8 698,92 kcal

| Per | Energy | Energy | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 100 g | 1 399 kJ | 335 kcal | 19 g | 10 g | 34 g | 27 g | 7,8 g | 0,12 g |
| piece | 18 183 kJ | 4 349 kcal | 242 g | 134 g | 441 g | 351 g | 102 g | 1,5 g |

List: chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de **soja**, **lait** entier en poudre), **œufs**, framboise, sucre, farine de **blé**

| Part | Within | Weight |
| --- | --- | --- |
| chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de soja, lait entier en poudre) |  | 980 g |
| œufs |  | 800 g |
| framboise |  | 400 g |
| sucre |  | 320 g |
| farine de blé |  | 200 g |

## Thé vert sencha

Marked without nutrition values (choice 16): its allergens alone. Its lait entier is offered on demand: it brings its lait, said "sur demande" (choice 9), and is left out of the list, the sucre's 5 g before the tea's 4 g.

Yield: 1 piece

Weight after baking: none

Nutrition values: none, marked without them

Allergens: 1 of 14

| Allergen | Brought by |
| --- | --- |
| Lait | Sur demande, par lait entier |

Traces: none

To complete: none

List: sucre, thé vert en vrac

| Part | Within | Weight |
| --- | --- | --- |
| sucre |  | 5 g |
| thé vert en vrac |  | 4 g |

## Café crème

Marked without nutrition values. Its lait entier is in millilitres and the set gives no weight of a litre: it comes last in the list, its weight unknown, and would count for nothing in values.

Yield: 1 piece

Weight after baking: none

Nutrition values: none, marked without them

Allergens: 1 of 14

| Allergen | Brought by |
| --- | --- |
| Lait | Lait entier, par lait entier |

Traces: none

To complete: none

List: café en grains, **lait** entier

| Part | Within | Weight |
| --- | --- | --- |
| café en grains |  | 8 g |
| lait entier |  | no weight |

## Chocolat chaud

Marked without nutrition values. The chocolat en poudre may contain lait, which the lait entier brings: the lait is contained, and no trace (choice 10).

Yield: 1 piece

Weight after baking: none

Nutrition values: none, marked without them

Allergens: 1 of 14

| Allergen | Brought by |
| --- | --- |
| Lait | Lait entier, par lait entier |

Traces: none

To complete: none

List: chocolat en poudre, **lait** entier

| Part | Within | Weight |
| --- | --- | --- |
| chocolat en poudre |  | 25 g |
| lait entier |  | no weight |

## Matcha latte

Marked without nutrition values, its lait entier without a weight, last in the list.

Yield: 1 piece

Weight after baking: none

Nutrition values: none, marked without them

Allergens: 1 of 14

| Allergen | Brought by |
| --- | --- |
| Lait | Lait entier, par lait entier |

Traces: none

To complete: none

List: thé matcha, **lait** entier

| Part | Within | Weight |
| --- | --- | --- |
| thé matcha |  | 3 g |
| lait entier |  | no weight |

## Formule brunch

Three recipes in pieces at the first level, the tart's bases three levels down. A recipe in pieces counts its share of its batch: one tart of 12 is a twelfth of its batch and weighs 1 360 g ÷ 12 = 340/3 g; two financiers of 30 are a fifteenth of theirs and weigh 2 × 1 860 g ÷ 30 = 124 g. The café crème weighs nothing known, its lait having no weight: it comes last in the list. Marked without nutrition values, it counts for nothing in the values (Claude's call, docs/decisions.md, "The example data of AL"), nor does the citron vert of the tart, not typed, which leaves the formula to complete. It has no weight after baking: its values per piece are given, per 100 g waits.

Yield: 1 piece

Weight after baking: none

Nutrition values: drawn from the components

Allergens: 3 of 14

| Allergen | Brought by |
| --- | --- |
| Gluten | Tartelette citron meringuée, financier, par farine T55 |
| Œufs | Tartelette citron meringuée, financier, par oeufs entiers liquides |
| Lait | Tartelette citron meringuée, café crème, financier, par beurre doux 82 %, lait entier |

Traces: none

To complete: Citron vert

| Component | Weight | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt | Energy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Tartelette citron meringuée | 340/3 g | 322493/12000 g | 15,69525 g | 679649/12000 g | 1130813/24000 g | 152321/24000 g | 30721/240000 g | 493,80625 kcal |
| Café crème | no weight | without values | without values | without values | without values | without values | without values | without values |
| Financier | 124 g | 2356/75 g | 18,48 g | 7123/150 g | 5713/150 g | 197/30 g | 11/75 g | 7484/15 kcal |
| Batch | 712/3 g | 58,28775 g | 34,17525 g | 1249489/12000 g | 85,203875 g | 12,913375 g | 65921/240000 g | 95303/96 kcal |

Energy of a batch: 19902161/4800 kJ, 95303/96 kcal

| Per | Energy | Energy | Fat | Saturates | Carbohydrate | Sugars | Protein | Salt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| piece | 4 146 kJ | 993 kcal | 58 g | 34 g | 104 g | 85 g | 13 g | 0,27 g |

List: financier (**œufs**, sucre, **beurre**, farine de **blé**), tartelette citron meringuée (crème citron (jus de citron, **beurre**, sucre, crème pâtissière vanille (**œufs**, sucre, farine de **blé**), **œufs**), pâte sucrée (farine de **blé**, **beurre**, sucre, **œufs**), meringue italienne (sucre, **œufs**), citron vert, **beurre**), café crème (café en grains, **lait** entier)

| Part | Within | Weight |
| --- | --- | --- |
| financier |  | 124 g |
| œufs | financier | 600 g |
| sucre | financier | 560 g |
| beurre | financier | 500 g |
| farine de blé | financier | 200 g |
| tartelette citron meringuée |  | 340/3 g |
| crème citron | tartelette citron meringuée | 600 g |
| jus de citron | crème citron | 1 250 g |
| beurre | crème citron | 460 g |
| sucre | crème citron | 400 g |
| crème pâtissière vanille | crème citron | 360 g |
| œufs | crème pâtissière vanille | 1 400 g |
| sucre | crème pâtissière vanille | 560 g |
| farine de blé | crème pâtissière vanille | 200 g |
| œufs | crème citron | 225 g |
| pâte sucrée | tartelette citron meringuée | 360 g |
| farine de blé | pâte sucrée | 475 g |
| beurre | pâte sucrée | 450 g |
| sucre | pâte sucrée | 300 g |
| œufs | pâte sucrée | 100 g |
| meringue italienne | tartelette citron meringuée | 300 g |
| sucre | meringue italienne | 500 g |
| œufs | meringue italienne | 375 g |
| citron vert | tartelette citron meringuée | 80 g |
| beurre | tartelette citron meringuée | 20 g |
| café crème |  | no weight |
| café en grains | café crème | 8 g |
| lait entier | café crème | no weight |
