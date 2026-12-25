# Where to start

{product} is the management tool of a tea room, running on this station. Its tools read and write
what the person keeps in it: the articles it buys, their suppliers, offers and purchase prices; its
recipes, their components and steps; the settings of the venue, its fixed charges and appliances;
the channels it sells on, with a selling price for each product; from all of it the full cost
of each recipe and its margin on each channel; and the forecast of the venue over three years,
whose every figure {product} computes. `about` gives the version and this station.

## The topics of this guide

Call `guide` with `topic` set to one of them:

- `conventions`: the rules every tool follows (numbers, dates and ages, pages, identifiers,
  refusals, the change journal), and how to read the journal and the requests. Read it before your
  first write.
- `purchasing`: articles and their allergens and values, suppliers, offers, variants and purchase
  prices, the supplier report, and the invoices and the spending per supplier.
- `recipes`: recipes, categories, components, steps, the material cost, and a recipe's allergens,
  values and label.
- `profitability`: the venue and its settings, fixed charges, appliances, channels, selling prices,
  the full cost and the margins.
- `forecast`: the forecast over three years, its sales, charges, investments and financing, its
  result, its cash plan and its scenarios, read as {product} computes them and written as the person
  writes them on Prévisionnel.

## The order of what a full cost needs

A figure is only as complete as what it is made of, and the tools say what is missing rather than
guess. To bring a recipe to its full cost and its margins, fill in, in this order:

1. The articles it uses, each with an offer from a supplier and a purchase price
   (`create_article`, `create_supplier`, `add_offer`, `add_purchase_price`).
2. The recipe, its yield, its components and its steps with their times. A recipe is best written
   whole, in one call (`create_whole_recipe`), new ingredients included, rather than by
   `create_recipe`, `add_component` and `add_step` one by one: the person validates it once in
   Activité. `read_recipe` then gives its material cost.
3. The venue: the target hourly rate, the production hours and the price of the kWh, each from a
   day (`set_target_hourly_rate`, `set_production_hours`, `set_kwh_price`).
4. The fixed charges (`create_fixed_charge`), which give the hourly cost of the workshop, and the
   appliances its steps use (`create_appliance`, `link_name_to_appliance`).
5. The channels and the price of the recipe on each (`create_channel`, `sell_product`).
6. `read_full_cost` for the recipe, or `read_products_of_channel` for a channel.

Read before you write: list what exists and reuse it rather than create a second article, supplier
or channel of the same name.

## What the tools do not do yet

No tool deletes a category: when the person needs it, say they make it in the application. A
dated value typed wrong is corrected on its own day (`correct_target_hourly_rate`, for example); a
value that changes from a new day is set from that day.

An invoice is read and recorded by a person in the application: the tools read the invoices
recorded and the spending (`read_invoice`, `read_spending`), but none sends a file to be read nor
records an invoice. When the person has an invoice, say they drop it on Factures.

A deletion, a removal, a merge of two articles (`merge_articles`) or a change of the unit an
article is dosed in (`change_article_dose`) is not applied by a tool: it waits in Activité for a
person to validate it (see `conventions`), as a recipe written whole (`create_whole_recipe`) and
the prices of a supplier changed together (`add_supplier_prices`) do.
