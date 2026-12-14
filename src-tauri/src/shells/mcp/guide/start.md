# Where to start

{product} is the management tool of a tea room, running on this station. Its tools read and write
what the person keeps in it: the articles it buys, their suppliers, offers and purchase prices; its
recipes, their components and steps; the settings of the venue, its fixed charges and appliances;
the channels it sells on, with a selling price for each product; and from all of it the full cost
of each recipe and its margin on each channel. `about` gives the version and this station.

## The topics of this guide

Call `guide` with `topic` set to one of them:

- `conventions`: the rules every tool follows (numbers, dates and ages, pages, identifiers,
  refusals, the change journal). Read it before your first write.
- `purchasing`: articles, suppliers, offers, variants and purchase prices.
- `recipes`: recipes, categories, components, steps, and the material cost.
- `profitability`: the venue and its settings, fixed charges, appliances, channels, selling prices,
  the full cost and the margins.

## The order of what a full cost needs

A figure is only as complete as what it is made of, and the tools say what is missing rather than
guess. To bring a recipe to its full cost and its margins, fill in, in this order:

1. The articles it uses, each with an offer from a supplier and a purchase price
   (`create_article`, `create_supplier`, `add_offer`, `add_purchase_price`).
2. The recipe, its yield, its components and its steps with their times (`create_recipe`,
   `add_component`, `add_step`). `read_recipe` then gives its material cost.
3. The venue: the target hourly rate, the production hours and the price of the kWh, each from a
   day (`set_target_hourly_rate`, `set_production_hours`, `set_kwh_price`).
4. The fixed charges (`create_fixed_charge`), which give the hourly cost of the workshop, and the
   appliances its steps use (`create_appliance`, `link_name_to_appliance`).
5. The channels and the price of the recipe on each (`create_channel`, `sell_product`).
6. `read_full_cost` for the recipe, or `read_products_of_channel` for a channel.

Read before you write: list what exists and reuse it rather than create a second article, supplier
or channel of the same name.

## What the tools do not do yet

No tool deletes a category, a fixed charge, a channel or an appliance, removes a dated value or a
packaging, or takes a product off a channel. A dated value is set again from a new day rather than
corrected. When the person needs one of those, say they make it in the application.

A deletion or a removal of Purchasing or Recipes, and a merge of two articles (`merge_articles`),
is not applied by a tool: it waits in Activité for a person to validate it (see `conventions`).
