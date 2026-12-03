# Reference cases of the material cost

Example data, fictional from end to end: the pastry shop of the mockups (`mockups/m1.html`). No name, price or recipe here is real.

Each case is the material cost of one recipe of the example data set (`src/recipes.rs` and `src/purchases.rs` of this crate), computed by hand from the figures of the set, on the day of the set, 30 November 2026. A program reads this file too: the cost computation is proven against it (docs/decisions.md, Q-501 and Q-509).

How a line is computed:

- The quantity is what goes into the recipe. The quantity bought adds the loss on top: quantity ÷ (1 - loss). Without a loss, it is the quantity.
- When the quantity is in pieces and the price is by weight, the quantity bought is converted with the weight of a piece of the article (125 g for a citron jaune, 80 g for a citron vert).
- The unit price of an article is the current price of its preferred offer, the latest dated on or before 30 November 2026, divided by the pack size: 9,40 € for a plaque of 1 kg of beurre is 9,40 € / kg. A price dated later waits.
- The unit price of a nested recipe is its own material cost divided by its yield, from its own case below.
- The cost of a line is the quantity bought, in the unit of the price, times the unit price.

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

Three recipes and two ingredients as components, recipes nested three deep (the tart holds the crème citron, which holds the crème pâtissière vanille), a loss and a conversion on the citron vert, and a missing price: the citron vert has no offer, so its line counts for nothing and the cost is incomplete. 1 citron vert with a loss of 60 % is 2,5 bought, which weigh 2,5 × 80 g = 200 g.

Yield: 12 pieces

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Crème citron | 600 g |  | 600 g |  | 10,25 € / kg | 6,15 € |
| Pâte sucrée | 360 g |  | 360 g |  | 4,61 € / kg | 1,6596 € |
| Meringue italienne | 300 g |  | 300 g |  | 4,00 € / kg | 1,20 € |
| Beurre doux 82 % | 20 g |  | 20 g |  | 9,40 € / kg | 0,188 € |
| Citron vert | 1 piece | 60 % | 2,5 pieces | 200 g | no price | no price |

Total: 9,1976 €

Per unit: 0,77 € per piece, rounded to the cent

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

Yield: 2 pieces

| Component | Quantity | Loss | Quantity bought | Converted | Unit price | Cost |
| --- | --- | --- | --- | --- | --- | --- |
| Chocolat noir 64 % | 980 g |  | 980 g |  | 14,80 € / kg | 14,504 € |
| Sucre semoule | 320 g |  | 320 g |  | 1,35 € / kg | 0,432 € |
| Farine T55 | 200 g |  | 200 g |  | 0,92 € / kg | 0,184 € |
| Oeufs entiers liquides | 800 g |  | 800 g |  | 4,60 € / kg | 3,68 € |

Total: 18,80 €

Per unit: 9,40 € per piece, rounded to the cent
