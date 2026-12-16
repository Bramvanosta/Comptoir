# Profitability

## The full cost

The full cost of a recipe, per piece (or per kilogram or litre of its yield), has four parts:

- **material**: the material cost of `read_recipe`;
- **labour**: the working time of its steps at the target hourly rate;
- **energy**: for each step on an appliance, its power times its utilisation times the appliance
  time, at the price of the kWh;
- **workshop**: the working time at the hourly cost of the workshop, the fixed charges of a month
  divided by the production hours of a month.

On a channel, the costs of the channel are added: the packaging of the product there and the flat
amount per piece of the channel. The margin of one piece is its price excluding tax minus that
cost; its rate is the margin over the price excluding tax. The **minimum price** is the price
including tax that reaches the channel's target margin rate. A cost that misses something is said
`au moins`, and a margin then `au plus`, with what is missing.

The material is always counted; labour, energy and the workshop are counted or not as the call
asks (`countedParts`: `{"labour": true, "energy": true, "workshop": true}`, each part left out of
the object counted), as the switches of Réglages do in the application. A part not counted is
still computed and shown `hors du coût`; the full cost, the margin and its rate leave it out, and
the cost says what it leaves out (`sans main d'oeuvre ni énergie`, `matière seule`). The costs of
a channel always count.

## Settings from a day

The target hourly rate, the production hours (hours a week and weeks a year), the price of the kWh
and each amount of a fixed charge hold from a day until a newer one. Setting one adds a value to
its history: it never rewrites the past.

## Reading

- `read_venue`: the venue, the target hourly rate, the production hours and the price of the kWh,
  with their history.
- `read_fixed_charges`: the charges, their total for a month and the hourly cost of the workshop.
- `read_appliances`: the appliances, and the names steps hold without an appliance, whose energy is
  not counted until one is created or linked.
- `list_channels`: the channels with their default VAT rate, flat amount and target margin rate.
- `read_products_of_channel`: what a channel sells, those to look at first (under target,
  incomplete, or without a VAT rate), each with its margin and its minimum price.
- `read_full_cost`: one recipe's full cost in four parts, and its margin on every channel.

## Writing

- `change_venue`: its name, its time zone, whether it is subject to VAT.
- `set_target_hourly_rate`, `set_production_hours`, `set_kwh_price`.
- `correct_target_hourly_rate`, `correct_production_hours`, `correct_kwh_price`: a value of the
  history typed wrong, by the identifier `read_venue` gives it, corrected on its own day. A value
  that changes from a new day is set, not corrected.
- `create_fixed_charge`, `rename_fixed_charge`, `add_fixed_charge_amount` (for a month or a year,
  from a day), `correct_fixed_charge_amount` (an amount typed wrong, its day kept).
- `create_appliance`, `rename_appliance`, `change_appliance` (power in kilowatts, utilisation in
  percent),
  `link_name_to_appliance` (every step holding that name without an appliance uses it).
- `create_channel`, `change_channel` (default VAT rate, flat amount per piece, target margin rate).
- `sell_product` (a recipe or an article resold as it is, its price including tax, its own VAT rate
  and its packaging), `change_selling_price`, `change_product_vat_rate`, `add_packaging`,
  `change_packaging_quantity`.

## Deleting

- `delete_fixed_charge`, `remove_fixed_charge_amount`, `delete_channel`, `delete_appliance`,
  `remove_target_hourly_rate`, `remove_production_hours` and `remove_kwh_price`, by the identifier
  a reading tool gives; `stop_selling` takes a product off a channel and `remove_packaging` a
  packaging of a product there, by the channel, the product and the article of the packaging.
- None deletes: each leaves a request to validate in Activité and changes nothing until a person
  accepts it there. A deletion the rules refuse is refused at once and nothing is asked: a channel
  that still sells, an appliance a step uses, the only amount of a fixed charge, a product the
  channel does not sell. Tell the person it waits for them.

To answer "is this price right?": `read_full_cost` of the recipe, compare its margin with the
target of each channel, and give the minimum price where it is under.
