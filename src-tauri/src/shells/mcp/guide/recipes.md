# Recipes

## What it holds

- A **recipe** has a name, a yield (`{"value", "unit"}`, with `yieldNoun` for pieces, an example:
  12 tartelettes) and an optional category.
- A **category** groups recipes, with a colour and an icon, in an order the person sets.
- A **component** is an article (an ingredient) or another recipe (a nested recipe), with a
  quantity, an optional note and, for an ingredient, a loss in percent. An ingredient can be pinned
  on one offer of its article (`offerId`), costed at that offer alone, or ask for one variant
  (`variantId`), costed at that variant's preferred offer. A component `onDemand` (an example: the
  milk offered with a tea) is shown with its cost but left out of the recipe's cost.
- A **step** has a text, and in whole minutes a working time, a time on an appliance, and a resting
  time. The appliance is named, or given by the identifier of an appliance of the venue. Working
  time carries labour and the workshop; appliance time carries energy (see `profitability`).

## The material cost

`read_recipe` answers the recipe with its components and steps, and its material cost at today's
unit prices: each line, the total, the cost per unit of its yield, and what it misses (a component
without a price, a quantity that does not convert) with every path to it through nested recipes.
It lists each purchase price the cost uses with its `daysOld`.

## The allergens, the values and the label

{product} draws a recipe's allergens from its articles, at any depth through its nested recipes,
and its values per 100 g and per piece from their values and the weights of its components; it
computes every figure and writes every word, and the assistant computes none. `read_recipe_label`
answers them as the tab Étiquette shows them: each allergen with what brings it, the traces, the
values, the list of ingredients, and what is to complete (`toType`): an article whose allergens or
values are not typed, typed through `change_article`, or the weight of a piece after baking, typed
through `change_recipe` (`pieceWeightAfterBaking`). A recipe marked without nutrition values
(`withoutNutritionValues`) gives its allergens alone.

## Reading

- `list_recipes`: the recipes with their yield and category.
- `list_categories`: the categories in their order.
- `read_recipe`: one recipe and its material cost.
- `read_recipe_label`: one recipe's allergens, values and label.

## Writing

- `create_recipe`, `change_recipe`, `duplicate_recipe` (a copy named after it with `(copie)`,
  or `(copie 2)` and so on when taken, with its components, its steps and its sales, the original
  unchanged).
- `create_category`, `change_category`, `move_category`.
- `add_component` (an `articleId` or a `nestedRecipeId`), `change_component`.
- `add_step`, `change_step`, `move_step` (to a place of the method, from 1).

## A recipe written whole

- `create_whole_recipe` writes a whole recipe in one call: its name, its yield, its category or a
  new one, its lines (an article, a nested recipe, or a new ingredient, created as an article
  without an offer) and its steps. Prefer it to `create_recipe`, `add_component` and `add_step`
  one by one. It does not create at once: it leaves one request to validate in Activité, which
  creates the recipe whole once a person accepts it. A recipe the rules refuse is refused at once
  on the path of its field (`lines.2.quantity.value`), and nothing is asked. Tell the person it
  waits for them.

## Deleting

- `delete_recipe`, `remove_component` and `remove_step` do not delete: each leaves a request to
  validate in Activité and changes nothing until a person accepts it there. A recipe another
  recipe holds or a channel sells is refused at once, naming them, and nothing is asked. Tell the
  person it waits for them.

Before `add_component`, find the article with `list_articles` or the recipe with `list_recipes`;
create the article first if it does not exist.
