-- The forecast (CPT-27.20): the venue over three years, its settings, its calendar, its sales,
-- its charges, its staff, its investments, its loans and its aids, and its scenarios, one table
-- for each object and for each list an object holds. A station keeps one forecast.
--
-- The identifiers are UUIDs written in lower case with hyphens, checked by their shape as in the
-- table `article`. A ratio is kept as two texts, its numerator and its denominator in base ten, the
-- denominator above zero, as the table `article` keeps one; a numerator is digits alone, or
-- after a minus for a value the domain lets fall below zero. A key is one of those the domain
-- writes. What the domain refuses beyond a column (a range, shares that make 100 %, days open a
-- month has) is held by the domain: a row it refuses fails its read, naming its object.
--
-- The objects of the forecast name the channels, the recipes and the articles of other contexts,
-- and each other in a share of sales and in a change of a scenario, by their identifiers alone,
-- without a foreign key: the forecast says what it names that is gone, and deletes nothing on its
-- own. A list an object holds refers to its object by a foreign key without cascade: the
-- application removes the list with its object, in the same unit.
--
-- The objects of a list of the forecast (its sales, its charges, its staff, its investments, its
-- loans and aids, its scenarios) are listed in the order they were added: `position` is a whole
-- number above zero that belongs to one object, the next one after every position kept given to
-- an object added. The rowid of SQLite is not that order, since `VACUUM` may renumber the rowids
-- of a table without an `INTEGER PRIMARY KEY`. A name is unique in its list whatever the case of
-- its letters: `folded_name` is the name as the domain folds it (`Name::folded`), never SQLite's
-- `lower()`, which folds ASCII alone.
--
-- A table of months holds the twelve months of the first year of its object, each by its place
-- from the first month, 0 to 11: its `id` is the identifier of its object, so that what a
-- database holds is read by the `id` of each table.


-- The forecast and its settings: its first month, written `YYYY-MM`; the contribution rate, none
-- until the person gives it, and its base; the net pay aimed for, none until given; the change of
-- the sales of years 2 and 3, in percent, -100 or more; the own contribution; the VAT rate of the
-- purchases of the recipes and how often the VAT due is paid. `only_row` holds one row at most.

CREATE TABLE forecast (
  id TEXT PRIMARY KEY NOT NULL,
  only_row INTEGER NOT NULL DEFAULT 1 CONSTRAINT forecast_only_row UNIQUE,
  first_month TEXT NOT NULL,
  contribution_rate_numerator TEXT,
  contribution_rate_denominator TEXT,
  contribution_base TEXT NOT NULL,
  net_pay_aimed_for_numerator TEXT,
  net_pay_aimed_for_denominator TEXT,
  change_of_the_second_year_numerator TEXT NOT NULL,
  change_of_the_second_year_denominator TEXT NOT NULL,
  change_of_the_third_year_numerator TEXT NOT NULL,
  change_of_the_third_year_denominator TEXT NOT NULL,
  own_contribution_numerator TEXT NOT NULL,
  own_contribution_denominator TEXT NOT NULL,
  purchases_vat_rate_numerator TEXT NOT NULL,
  purchases_vat_rate_denominator TEXT NOT NULL,
  vat_period TEXT NOT NULL,
  CONSTRAINT forecast_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_only_row_one CHECK (only_row = 1),
  CONSTRAINT forecast_first_month_a_month CHECK (
    first_month GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]'
    AND substr(first_month, 6, 2) BETWEEN '01' AND '12'
  ),
  CONSTRAINT forecast_contribution_rate_whole CHECK ((contribution_rate_numerator IS NULL) = (contribution_rate_denominator IS NULL)),
  CONSTRAINT forecast_contribution_rate_numerator_a_number CHECK (
    length(contribution_rate_numerator) BETWEEN 1 AND 40
    AND contribution_rate_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_contribution_rate_denominator_above_zero CHECK (
    length(contribution_rate_denominator) BETWEEN 1 AND 40
    AND contribution_rate_denominator NOT GLOB '*[^0-9]*'
    AND contribution_rate_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_contribution_base_known CHECK (contribution_base IN ('turnover', 'result')),
  CONSTRAINT forecast_net_pay_aimed_for_whole CHECK ((net_pay_aimed_for_numerator IS NULL) = (net_pay_aimed_for_denominator IS NULL)),
  CONSTRAINT forecast_net_pay_aimed_for_numerator_a_number CHECK (
    length(net_pay_aimed_for_numerator) BETWEEN 1 AND 40
    AND net_pay_aimed_for_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_net_pay_aimed_for_denominator_above_zero CHECK (
    length(net_pay_aimed_for_denominator) BETWEEN 1 AND 40
    AND net_pay_aimed_for_denominator NOT GLOB '*[^0-9]*'
    AND net_pay_aimed_for_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_change_of_the_second_year_numerator_a_number CHECK (
    length((CASE WHEN substr(change_of_the_second_year_numerator, 1, 1) = '-' THEN substr(change_of_the_second_year_numerator, 2) ELSE change_of_the_second_year_numerator END)) BETWEEN 1 AND 40
    AND (CASE WHEN substr(change_of_the_second_year_numerator, 1, 1) = '-' THEN substr(change_of_the_second_year_numerator, 2) ELSE change_of_the_second_year_numerator END) NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_change_of_the_second_year_denominator_above_zero CHECK (
    length(change_of_the_second_year_denominator) BETWEEN 1 AND 40
    AND change_of_the_second_year_denominator NOT GLOB '*[^0-9]*'
    AND change_of_the_second_year_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_change_of_the_third_year_numerator_a_number CHECK (
    length((CASE WHEN substr(change_of_the_third_year_numerator, 1, 1) = '-' THEN substr(change_of_the_third_year_numerator, 2) ELSE change_of_the_third_year_numerator END)) BETWEEN 1 AND 40
    AND (CASE WHEN substr(change_of_the_third_year_numerator, 1, 1) = '-' THEN substr(change_of_the_third_year_numerator, 2) ELSE change_of_the_third_year_numerator END) NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_change_of_the_third_year_denominator_above_zero CHECK (
    length(change_of_the_third_year_denominator) BETWEEN 1 AND 40
    AND change_of_the_third_year_denominator NOT GLOB '*[^0-9]*'
    AND change_of_the_third_year_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_own_contribution_numerator_a_number CHECK (
    length(own_contribution_numerator) BETWEEN 1 AND 40
    AND own_contribution_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_own_contribution_denominator_above_zero CHECK (
    length(own_contribution_denominator) BETWEEN 1 AND 40
    AND own_contribution_denominator NOT GLOB '*[^0-9]*'
    AND own_contribution_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_purchases_vat_rate_numerator_a_number CHECK (
    length(purchases_vat_rate_numerator) BETWEEN 1 AND 40
    AND purchases_vat_rate_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_purchases_vat_rate_denominator_above_zero CHECK (
    length(purchases_vat_rate_denominator) BETWEEN 1 AND 40
    AND purchases_vat_rate_denominator NOT GLOB '*[^0-9]*'
    AND purchases_vat_rate_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_vat_period_known CHECK (vat_period IN ('month', 'quarter'))
) STRICT;


-- The calendar of the forecast and the person's hours: the days open of each month, half days
-- counted, its season, none for a month closed, and the person's hours, none on every month until
-- the person gives them.

CREATE TABLE forecast_month (
  id TEXT NOT NULL CONSTRAINT forecast_month_forecast_known REFERENCES forecast (id),
  place INTEGER NOT NULL,
  days_open_numerator TEXT NOT NULL,
  days_open_denominator TEXT NOT NULL,
  season TEXT,
  hours_numerator TEXT,
  hours_denominator TEXT,
  CONSTRAINT forecast_month_one_per_place PRIMARY KEY (id, place),
  CONSTRAINT forecast_month_place_of_a_month CHECK (place BETWEEN 0 AND 11),
  CONSTRAINT forecast_month_days_open_numerator_a_number CHECK (
    length(days_open_numerator) BETWEEN 1 AND 40
    AND days_open_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_month_days_open_denominator_above_zero CHECK (
    length(days_open_denominator) BETWEEN 1 AND 40
    AND days_open_denominator NOT GLOB '*[^0-9]*'
    AND days_open_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_month_season_known CHECK (season IS NULL OR season IN ('winter', 'summer')),
  CONSTRAINT forecast_month_hours_whole CHECK ((hours_numerator IS NULL) = (hours_denominator IS NULL)),
  CONSTRAINT forecast_month_hours_numerator_a_number CHECK (
    length(hours_numerator) BETWEEN 1 AND 40
    AND hours_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_month_hours_denominator_above_zero CHECK (
    length(hours_denominator) BETWEEN 1 AND 40
    AND hours_denominator NOT GLOB '*[^0-9]*'
    AND hours_denominator GLOB '*[1-9]*'
  )
) STRICT;


-- The sales of the forecast, each on a channel, in one of four ways, whose values are given for
-- that way alone: by visitors and a basket, the visitors in winter and in summer; by market, the
-- placement, and one amount a market with its cost rate when it is sold as one amount; a
-- gathering, its price a person, its people in winter and in summer, its formula, a recipe, its
-- hours a date and its helper, none or a name, a description and a cost a date; an amount over the
-- year, its amount and its hours for 100 €. The last year's figure is none until given.

CREATE TABLE forecast_sale (
  id TEXT PRIMARY KEY NOT NULL,
  forecast_id TEXT NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT forecast_sale_name_unique UNIQUE,
  position INTEGER NOT NULL CONSTRAINT forecast_sale_position_unique UNIQUE,
  channel_id TEXT NOT NULL,
  way TEXT NOT NULL,
  source TEXT NOT NULL,
  note TEXT,
  last_year_numerator TEXT,
  last_year_denominator TEXT,
  visitors_in_winter_numerator TEXT,
  visitors_in_winter_denominator TEXT,
  visitors_in_summer_numerator TEXT,
  visitors_in_summer_denominator TEXT,
  placement_numerator TEXT,
  placement_denominator TEXT,
  one_amount_numerator TEXT,
  one_amount_denominator TEXT,
  one_amount_cost_rate_numerator TEXT,
  one_amount_cost_rate_denominator TEXT,
  price_per_person_numerator TEXT,
  price_per_person_denominator TEXT,
  people_in_winter_numerator TEXT,
  people_in_winter_denominator TEXT,
  people_in_summer_numerator TEXT,
  people_in_summer_denominator TEXT,
  hours_per_date_numerator TEXT,
  hours_per_date_denominator TEXT,
  helper_cost_per_date_numerator TEXT,
  helper_cost_per_date_denominator TEXT,
  formula_id TEXT,
  helper_name TEXT,
  helper_description TEXT,
  amount_numerator TEXT,
  amount_denominator TEXT,
  hours_per_100_euros_numerator TEXT,
  hours_per_100_euros_denominator TEXT,
  CONSTRAINT forecast_sale_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_sale_forecast_id_a_uuid CHECK (
    length(forecast_id) = 36
    AND substr(forecast_id, 9, 1) = '-'
    AND substr(forecast_id, 14, 1) = '-'
    AND substr(forecast_id, 19, 1) = '-'
    AND substr(forecast_id, 24, 1) = '-'
    AND replace(forecast_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_sale_name_not_empty CHECK (length(name) > 0),
  CONSTRAINT forecast_sale_folded_name_not_empty CHECK (length(folded_name) > 0),
  CONSTRAINT forecast_sale_position_above_zero CHECK (position > 0),
  CONSTRAINT forecast_sale_channel_id_a_uuid CHECK (
    length(channel_id) = 36
    AND substr(channel_id, 9, 1) = '-'
    AND substr(channel_id, 14, 1) = '-'
    AND substr(channel_id, 19, 1) = '-'
    AND substr(channel_id, 24, 1) = '-'
    AND replace(channel_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_sale_way_known CHECK (way IN ('visitors_and_basket', 'by_market', 'gathering', 'amount_over_the_year')),
  CONSTRAINT forecast_sale_source_known CHECK (source IN ('measured', 'contract', 'quote', 'survey', 'estimated', 'to_estimate')),
  CONSTRAINT forecast_sale_note_not_empty CHECK (note IS NULL OR length(note) > 0),
  CONSTRAINT forecast_sale_last_year_whole CHECK ((last_year_numerator IS NULL) = (last_year_denominator IS NULL)),
  CONSTRAINT forecast_sale_last_year_numerator_a_number CHECK (
    length(last_year_numerator) BETWEEN 1 AND 40
    AND last_year_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_last_year_denominator_above_zero CHECK (
    length(last_year_denominator) BETWEEN 1 AND 40
    AND last_year_denominator NOT GLOB '*[^0-9]*'
    AND last_year_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_sale_visitors_in_winter_whole CHECK ((visitors_in_winter_numerator IS NULL) = (visitors_in_winter_denominator IS NULL)),
  CONSTRAINT forecast_sale_visitors_in_winter_numerator_a_number CHECK (
    length(visitors_in_winter_numerator) BETWEEN 1 AND 40
    AND visitors_in_winter_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_visitors_in_winter_denominator_above_zero CHECK (
    length(visitors_in_winter_denominator) BETWEEN 1 AND 40
    AND visitors_in_winter_denominator NOT GLOB '*[^0-9]*'
    AND visitors_in_winter_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_sale_visitors_in_winter_of_its_way CHECK ((way = 'visitors_and_basket') = (visitors_in_winter_numerator IS NOT NULL)),
  CONSTRAINT forecast_sale_visitors_in_summer_whole CHECK ((visitors_in_summer_numerator IS NULL) = (visitors_in_summer_denominator IS NULL)),
  CONSTRAINT forecast_sale_visitors_in_summer_numerator_a_number CHECK (
    length(visitors_in_summer_numerator) BETWEEN 1 AND 40
    AND visitors_in_summer_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_visitors_in_summer_denominator_above_zero CHECK (
    length(visitors_in_summer_denominator) BETWEEN 1 AND 40
    AND visitors_in_summer_denominator NOT GLOB '*[^0-9]*'
    AND visitors_in_summer_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_sale_visitors_in_summer_of_its_way CHECK ((way = 'visitors_and_basket') = (visitors_in_summer_numerator IS NOT NULL)),
  CONSTRAINT forecast_sale_placement_whole CHECK ((placement_numerator IS NULL) = (placement_denominator IS NULL)),
  CONSTRAINT forecast_sale_placement_numerator_a_number CHECK (
    length(placement_numerator) BETWEEN 1 AND 40
    AND placement_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_placement_denominator_above_zero CHECK (
    length(placement_denominator) BETWEEN 1 AND 40
    AND placement_denominator NOT GLOB '*[^0-9]*'
    AND placement_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_sale_placement_of_its_way CHECK ((way = 'by_market') = (placement_numerator IS NOT NULL)),
  CONSTRAINT forecast_sale_one_amount_whole CHECK ((one_amount_numerator IS NULL) = (one_amount_denominator IS NULL)),
  CONSTRAINT forecast_sale_one_amount_numerator_a_number CHECK (
    length(one_amount_numerator) BETWEEN 1 AND 40
    AND one_amount_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_one_amount_denominator_above_zero CHECK (
    length(one_amount_denominator) BETWEEN 1 AND 40
    AND one_amount_denominator NOT GLOB '*[^0-9]*'
    AND one_amount_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_sale_one_amount_of_its_way CHECK (one_amount_numerator IS NULL OR (way = 'by_market')),
  CONSTRAINT forecast_sale_one_amount_cost_rate_whole CHECK ((one_amount_cost_rate_numerator IS NULL) = (one_amount_cost_rate_denominator IS NULL)),
  CONSTRAINT forecast_sale_one_amount_cost_rate_numerator_a_number CHECK (
    length(one_amount_cost_rate_numerator) BETWEEN 1 AND 40
    AND one_amount_cost_rate_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_one_amount_cost_rate_denominator_above_zero CHECK (
    length(one_amount_cost_rate_denominator) BETWEEN 1 AND 40
    AND one_amount_cost_rate_denominator NOT GLOB '*[^0-9]*'
    AND one_amount_cost_rate_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_sale_one_amount_cost_rate_of_its_way CHECK (one_amount_cost_rate_numerator IS NULL OR (way = 'by_market')),
  CONSTRAINT forecast_sale_one_amount_whole CHECK ((one_amount_numerator IS NULL) = (one_amount_cost_rate_numerator IS NULL)),
  CONSTRAINT forecast_sale_price_per_person_whole CHECK ((price_per_person_numerator IS NULL) = (price_per_person_denominator IS NULL)),
  CONSTRAINT forecast_sale_price_per_person_numerator_a_number CHECK (
    length(price_per_person_numerator) BETWEEN 1 AND 40
    AND price_per_person_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_price_per_person_denominator_above_zero CHECK (
    length(price_per_person_denominator) BETWEEN 1 AND 40
    AND price_per_person_denominator NOT GLOB '*[^0-9]*'
    AND price_per_person_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_sale_price_per_person_of_its_way CHECK ((way = 'gathering') = (price_per_person_numerator IS NOT NULL)),
  CONSTRAINT forecast_sale_people_in_winter_whole CHECK ((people_in_winter_numerator IS NULL) = (people_in_winter_denominator IS NULL)),
  CONSTRAINT forecast_sale_people_in_winter_numerator_a_number CHECK (
    length(people_in_winter_numerator) BETWEEN 1 AND 40
    AND people_in_winter_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_people_in_winter_denominator_above_zero CHECK (
    length(people_in_winter_denominator) BETWEEN 1 AND 40
    AND people_in_winter_denominator NOT GLOB '*[^0-9]*'
    AND people_in_winter_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_sale_people_in_winter_of_its_way CHECK ((way = 'gathering') = (people_in_winter_numerator IS NOT NULL)),
  CONSTRAINT forecast_sale_people_in_summer_whole CHECK ((people_in_summer_numerator IS NULL) = (people_in_summer_denominator IS NULL)),
  CONSTRAINT forecast_sale_people_in_summer_numerator_a_number CHECK (
    length(people_in_summer_numerator) BETWEEN 1 AND 40
    AND people_in_summer_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_people_in_summer_denominator_above_zero CHECK (
    length(people_in_summer_denominator) BETWEEN 1 AND 40
    AND people_in_summer_denominator NOT GLOB '*[^0-9]*'
    AND people_in_summer_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_sale_people_in_summer_of_its_way CHECK ((way = 'gathering') = (people_in_summer_numerator IS NOT NULL)),
  CONSTRAINT forecast_sale_hours_per_date_whole CHECK ((hours_per_date_numerator IS NULL) = (hours_per_date_denominator IS NULL)),
  CONSTRAINT forecast_sale_hours_per_date_numerator_a_number CHECK (
    length(hours_per_date_numerator) BETWEEN 1 AND 40
    AND hours_per_date_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_hours_per_date_denominator_above_zero CHECK (
    length(hours_per_date_denominator) BETWEEN 1 AND 40
    AND hours_per_date_denominator NOT GLOB '*[^0-9]*'
    AND hours_per_date_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_sale_hours_per_date_of_its_way CHECK ((way = 'gathering') = (hours_per_date_numerator IS NOT NULL)),
  CONSTRAINT forecast_sale_helper_cost_per_date_whole CHECK ((helper_cost_per_date_numerator IS NULL) = (helper_cost_per_date_denominator IS NULL)),
  CONSTRAINT forecast_sale_helper_cost_per_date_numerator_a_number CHECK (
    length(helper_cost_per_date_numerator) BETWEEN 1 AND 40
    AND helper_cost_per_date_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_helper_cost_per_date_denominator_above_zero CHECK (
    length(helper_cost_per_date_denominator) BETWEEN 1 AND 40
    AND helper_cost_per_date_denominator NOT GLOB '*[^0-9]*'
    AND helper_cost_per_date_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_sale_helper_cost_per_date_of_its_way CHECK (helper_cost_per_date_numerator IS NULL OR (way = 'gathering')),
  CONSTRAINT forecast_sale_formula_id_a_uuid CHECK (
    length(formula_id) = 36
    AND substr(formula_id, 9, 1) = '-'
    AND substr(formula_id, 14, 1) = '-'
    AND substr(formula_id, 19, 1) = '-'
    AND substr(formula_id, 24, 1) = '-'
    AND replace(formula_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_sale_formula_id_of_its_way CHECK ((way = 'gathering') = (formula_id IS NOT NULL)),
  CONSTRAINT forecast_sale_helper_whole CHECK ((helper_name IS NULL) = (helper_cost_per_date_numerator IS NULL)),
  CONSTRAINT forecast_sale_helper_name_not_empty CHECK (helper_name IS NULL OR length(helper_name) > 0),
  CONSTRAINT forecast_sale_helper_description_of_a_helper CHECK (helper_description IS NULL OR (helper_name IS NOT NULL AND length(helper_description) > 0)),
  CONSTRAINT forecast_sale_amount_whole CHECK ((amount_numerator IS NULL) = (amount_denominator IS NULL)),
  CONSTRAINT forecast_sale_amount_numerator_a_number CHECK (
    length(amount_numerator) BETWEEN 1 AND 40
    AND amount_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_amount_denominator_above_zero CHECK (
    length(amount_denominator) BETWEEN 1 AND 40
    AND amount_denominator NOT GLOB '*[^0-9]*'
    AND amount_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_sale_amount_of_its_way CHECK ((way = 'amount_over_the_year') = (amount_numerator IS NOT NULL)),
  CONSTRAINT forecast_sale_hours_per_100_euros_whole CHECK ((hours_per_100_euros_numerator IS NULL) = (hours_per_100_euros_denominator IS NULL)),
  CONSTRAINT forecast_sale_hours_per_100_euros_numerator_a_number CHECK (
    length(hours_per_100_euros_numerator) BETWEEN 1 AND 40
    AND hours_per_100_euros_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_hours_per_100_euros_denominator_above_zero CHECK (
    length(hours_per_100_euros_denominator) BETWEEN 1 AND 40
    AND hours_per_100_euros_denominator NOT GLOB '*[^0-9]*'
    AND hours_per_100_euros_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_sale_hours_per_100_euros_of_its_way CHECK ((way = 'amount_over_the_year') = (hours_per_100_euros_numerator IS NOT NULL))
) STRICT;


-- The basket of a sale by visitors and a basket: a product of its channel, a recipe or an article,
-- once in the basket, with its quantity, in the order of the basket.

CREATE TABLE forecast_basket_line (
  id TEXT PRIMARY KEY NOT NULL,
  sale_id TEXT NOT NULL CONSTRAINT forecast_basket_line_sale_known REFERENCES forecast_sale (id),
  position INTEGER NOT NULL,
  product_kind TEXT NOT NULL,
  product_id TEXT NOT NULL,
  quantity_numerator TEXT NOT NULL,
  quantity_denominator TEXT NOT NULL,
  CONSTRAINT forecast_basket_line_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_basket_line_position_unique UNIQUE (sale_id, position),
  CONSTRAINT forecast_basket_line_product_once UNIQUE (sale_id, product_kind, product_id),
  CONSTRAINT forecast_basket_line_position_above_zero CHECK (position > 0),
  CONSTRAINT forecast_basket_line_product_kind_known CHECK (product_kind IN ('recipe', 'article')),
  CONSTRAINT forecast_basket_line_product_id_a_uuid CHECK (
    length(product_id) = 36
    AND substr(product_id, 9, 1) = '-'
    AND substr(product_id, 14, 1) = '-'
    AND substr(product_id, 19, 1) = '-'
    AND substr(product_id, 24, 1) = '-'
    AND replace(product_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_basket_line_quantity_numerator_a_number CHECK (
    length(quantity_numerator) BETWEEN 1 AND 40
    AND quantity_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_basket_line_quantity_denominator_above_zero CHECK (
    length(quantity_denominator) BETWEEN 1 AND 40
    AND quantity_denominator NOT GLOB '*[^0-9]*'
    AND quantity_denominator GLOB '*[1-9]*'
  )
) STRICT;


-- The pieces of each product a market of a sale by market sells, once each, in their order.

CREATE TABLE forecast_market_pieces (
  id TEXT PRIMARY KEY NOT NULL,
  sale_id TEXT NOT NULL CONSTRAINT forecast_market_pieces_sale_known REFERENCES forecast_sale (id),
  position INTEGER NOT NULL,
  product_kind TEXT NOT NULL,
  product_id TEXT NOT NULL,
  pieces_numerator TEXT NOT NULL,
  pieces_denominator TEXT NOT NULL,
  CONSTRAINT forecast_market_pieces_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_market_pieces_position_unique UNIQUE (sale_id, position),
  CONSTRAINT forecast_market_pieces_product_once UNIQUE (sale_id, product_kind, product_id),
  CONSTRAINT forecast_market_pieces_position_above_zero CHECK (position > 0),
  CONSTRAINT forecast_market_pieces_product_kind_known CHECK (product_kind IN ('recipe', 'article')),
  CONSTRAINT forecast_market_pieces_product_id_a_uuid CHECK (
    length(product_id) = 36
    AND substr(product_id, 9, 1) = '-'
    AND substr(product_id, 14, 1) = '-'
    AND substr(product_id, 19, 1) = '-'
    AND substr(product_id, 24, 1) = '-'
    AND replace(product_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_market_pieces_pieces_numerator_a_number CHECK (
    length(pieces_numerator) BETWEEN 1 AND 40
    AND pieces_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_market_pieces_pieces_denominator_above_zero CHECK (
    length(pieces_denominator) BETWEEN 1 AND 40
    AND pieces_denominator NOT GLOB '*[^0-9]*'
    AND pieces_denominator GLOB '*[1-9]*'
  )
) STRICT;


-- The months of a sale: the markets of a sale by market, the dates of a gathering, or the shares
-- of an amount over the year, in percent, with last year's shares, none on every month until
-- given. A sale by visitors and a basket has none.

CREATE TABLE forecast_sale_month (
  id TEXT NOT NULL CONSTRAINT forecast_sale_month_sale_known REFERENCES forecast_sale (id),
  place INTEGER NOT NULL,
  value_numerator TEXT NOT NULL,
  value_denominator TEXT NOT NULL,
  last_year_share_numerator TEXT,
  last_year_share_denominator TEXT,
  CONSTRAINT forecast_sale_month_one_per_place PRIMARY KEY (id, place),
  CONSTRAINT forecast_sale_month_place_of_a_month CHECK (place BETWEEN 0 AND 11),
  CONSTRAINT forecast_sale_month_value_numerator_a_number CHECK (
    length(value_numerator) BETWEEN 1 AND 40
    AND value_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_month_value_denominator_above_zero CHECK (
    length(value_denominator) BETWEEN 1 AND 40
    AND value_denominator NOT GLOB '*[^0-9]*'
    AND value_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_sale_month_last_year_share_whole CHECK ((last_year_share_numerator IS NULL) = (last_year_share_denominator IS NULL)),
  CONSTRAINT forecast_sale_month_last_year_share_numerator_a_number CHECK (
    length(last_year_share_numerator) BETWEEN 1 AND 40
    AND last_year_share_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_sale_month_last_year_share_denominator_above_zero CHECK (
    length(last_year_share_denominator) BETWEEN 1 AND 40
    AND last_year_share_denominator NOT GLOB '*[^0-9]*'
    AND last_year_share_denominator GLOB '*[1-9]*'
  )
) STRICT;


-- The charges of the forecast, each of one kind, whose values are given for that kind alone: of
-- each month, a low and a high estimate and the amount kept; of each year, the same, its month,
-- 1 for January, and whether it is a tax; a share of sales, its rate in percent, on every sale or
-- on those named; of the start, its amount and whether it is a charge of the first year. Its VAT
-- rate is in percent.

CREATE TABLE forecast_charge (
  id TEXT PRIMARY KEY NOT NULL,
  forecast_id TEXT NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT forecast_charge_name_unique UNIQUE,
  position INTEGER NOT NULL CONSTRAINT forecast_charge_position_unique UNIQUE,
  kind TEXT NOT NULL,
  source TEXT NOT NULL,
  note TEXT,
  vat_rate_numerator TEXT NOT NULL,
  vat_rate_denominator TEXT NOT NULL,
  low_numerator TEXT,
  low_denominator TEXT,
  kept_numerator TEXT,
  kept_denominator TEXT,
  high_numerator TEXT,
  high_denominator TEXT,
  month INTEGER,
  is_a_tax INTEGER,
  rate_numerator TEXT,
  rate_denominator TEXT,
  every_sale INTEGER,
  amount_numerator TEXT,
  amount_denominator TEXT,
  is_a_charge INTEGER,
  CONSTRAINT forecast_charge_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_charge_forecast_id_a_uuid CHECK (
    length(forecast_id) = 36
    AND substr(forecast_id, 9, 1) = '-'
    AND substr(forecast_id, 14, 1) = '-'
    AND substr(forecast_id, 19, 1) = '-'
    AND substr(forecast_id, 24, 1) = '-'
    AND replace(forecast_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_charge_name_not_empty CHECK (length(name) > 0),
  CONSTRAINT forecast_charge_folded_name_not_empty CHECK (length(folded_name) > 0),
  CONSTRAINT forecast_charge_position_above_zero CHECK (position > 0),
  CONSTRAINT forecast_charge_kind_known CHECK (kind IN ('each_month', 'each_year', 'share_of_sales', 'start')),
  CONSTRAINT forecast_charge_source_known CHECK (source IN ('measured', 'contract', 'quote', 'survey', 'estimated', 'to_estimate')),
  CONSTRAINT forecast_charge_note_not_empty CHECK (note IS NULL OR length(note) > 0),
  CONSTRAINT forecast_charge_vat_rate_numerator_a_number CHECK (
    length(vat_rate_numerator) BETWEEN 1 AND 40
    AND vat_rate_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_charge_vat_rate_denominator_above_zero CHECK (
    length(vat_rate_denominator) BETWEEN 1 AND 40
    AND vat_rate_denominator NOT GLOB '*[^0-9]*'
    AND vat_rate_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_charge_low_whole CHECK ((low_numerator IS NULL) = (low_denominator IS NULL)),
  CONSTRAINT forecast_charge_low_numerator_a_number CHECK (
    length(low_numerator) BETWEEN 1 AND 40
    AND low_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_charge_low_denominator_above_zero CHECK (
    length(low_denominator) BETWEEN 1 AND 40
    AND low_denominator NOT GLOB '*[^0-9]*'
    AND low_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_charge_low_of_its_kind CHECK ((kind IN ('each_month', 'each_year')) = (low_numerator IS NOT NULL)),
  CONSTRAINT forecast_charge_kept_whole CHECK ((kept_numerator IS NULL) = (kept_denominator IS NULL)),
  CONSTRAINT forecast_charge_kept_numerator_a_number CHECK (
    length(kept_numerator) BETWEEN 1 AND 40
    AND kept_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_charge_kept_denominator_above_zero CHECK (
    length(kept_denominator) BETWEEN 1 AND 40
    AND kept_denominator NOT GLOB '*[^0-9]*'
    AND kept_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_charge_kept_of_its_kind CHECK ((kind IN ('each_month', 'each_year')) = (kept_numerator IS NOT NULL)),
  CONSTRAINT forecast_charge_high_whole CHECK ((high_numerator IS NULL) = (high_denominator IS NULL)),
  CONSTRAINT forecast_charge_high_numerator_a_number CHECK (
    length(high_numerator) BETWEEN 1 AND 40
    AND high_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_charge_high_denominator_above_zero CHECK (
    length(high_denominator) BETWEEN 1 AND 40
    AND high_denominator NOT GLOB '*[^0-9]*'
    AND high_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_charge_high_of_its_kind CHECK ((kind IN ('each_month', 'each_year')) = (high_numerator IS NOT NULL)),
  CONSTRAINT forecast_charge_month_of_its_kind CHECK ((kind = 'each_year') = (month IS NOT NULL)),
  CONSTRAINT forecast_charge_month_of_the_year CHECK (month BETWEEN 1 AND 12),
  CONSTRAINT forecast_charge_is_a_tax_of_its_kind CHECK ((kind = 'each_year') = (is_a_tax IS NOT NULL)),
  CONSTRAINT forecast_charge_is_a_tax_a_boolean CHECK (is_a_tax IN (0, 1)),
  CONSTRAINT forecast_charge_rate_whole CHECK ((rate_numerator IS NULL) = (rate_denominator IS NULL)),
  CONSTRAINT forecast_charge_rate_numerator_a_number CHECK (
    length(rate_numerator) BETWEEN 1 AND 40
    AND rate_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_charge_rate_denominator_above_zero CHECK (
    length(rate_denominator) BETWEEN 1 AND 40
    AND rate_denominator NOT GLOB '*[^0-9]*'
    AND rate_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_charge_rate_of_its_kind CHECK ((kind = 'share_of_sales') = (rate_numerator IS NOT NULL)),
  CONSTRAINT forecast_charge_every_sale_of_its_kind CHECK ((kind = 'share_of_sales') = (every_sale IS NOT NULL)),
  CONSTRAINT forecast_charge_every_sale_a_boolean CHECK (every_sale IN (0, 1)),
  CONSTRAINT forecast_charge_amount_whole CHECK ((amount_numerator IS NULL) = (amount_denominator IS NULL)),
  CONSTRAINT forecast_charge_amount_numerator_a_number CHECK (
    length(amount_numerator) BETWEEN 1 AND 40
    AND amount_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_charge_amount_denominator_above_zero CHECK (
    length(amount_denominator) BETWEEN 1 AND 40
    AND amount_denominator NOT GLOB '*[^0-9]*'
    AND amount_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_charge_amount_of_its_kind CHECK ((kind = 'start') = (amount_numerator IS NOT NULL)),
  CONSTRAINT forecast_charge_is_a_charge_of_its_kind CHECK ((kind = 'start') = (is_a_charge IS NOT NULL)),
  CONSTRAINT forecast_charge_is_a_charge_a_boolean CHECK (is_a_charge IN (0, 1))
) STRICT;


-- The dated changes of a charge of each month: another amount from a month on, one per month.

CREATE TABLE forecast_charge_change (
  id TEXT PRIMARY KEY NOT NULL,
  charge_id TEXT NOT NULL CONSTRAINT forecast_charge_change_charge_known REFERENCES forecast_charge (id),
  from_month TEXT NOT NULL,
  amount_numerator TEXT NOT NULL,
  amount_denominator TEXT NOT NULL,
  CONSTRAINT forecast_charge_change_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_charge_change_one_per_month UNIQUE (charge_id, from_month),
  CONSTRAINT forecast_charge_change_from_month_a_month CHECK (
    from_month GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]'
    AND substr(from_month, 6, 2) BETWEEN '01' AND '12'
  ),
  CONSTRAINT forecast_charge_change_amount_numerator_a_number CHECK (
    length(amount_numerator) BETWEEN 1 AND 40
    AND amount_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_charge_change_amount_denominator_above_zero CHECK (
    length(amount_denominator) BETWEEN 1 AND 40
    AND amount_denominator NOT GLOB '*[^0-9]*'
    AND amount_denominator GLOB '*[1-9]*'
  )
) STRICT;


-- The sales a share of sales is taken on, when it names them, in their order. A sale named may be
-- deleted since: the domain says it.

CREATE TABLE forecast_charge_sale (
  id TEXT NOT NULL CONSTRAINT forecast_charge_sale_charge_known REFERENCES forecast_charge (id),
  position INTEGER NOT NULL,
  sale_id TEXT NOT NULL,
  CONSTRAINT forecast_charge_sale_one_per_position PRIMARY KEY (id, position),
  CONSTRAINT forecast_charge_sale_sale_once UNIQUE (id, sale_id),
  CONSTRAINT forecast_charge_sale_position_above_zero CHECK (position > 0),
  CONSTRAINT forecast_charge_sale_sale_id_a_uuid CHECK (
    length(sale_id) = 36
    AND substr(sale_id, 9, 1) = '-'
    AND substr(sale_id, 14, 1) = '-'
    AND substr(sale_id, 19, 1) = '-'
    AND substr(sale_id, 24, 1) = '-'
    AND replace(sale_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  )
) STRICT;


-- The staff of the forecast: a person paid by the hour, an optional description, the hourly cost
-- with its contributions.

CREATE TABLE forecast_staff_member (
  id TEXT PRIMARY KEY NOT NULL,
  forecast_id TEXT NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT forecast_staff_member_name_unique UNIQUE,
  position INTEGER NOT NULL CONSTRAINT forecast_staff_member_position_unique UNIQUE,
  description TEXT,
  hourly_cost_numerator TEXT NOT NULL,
  hourly_cost_denominator TEXT NOT NULL,
  source TEXT NOT NULL,
  note TEXT,
  CONSTRAINT forecast_staff_member_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_staff_member_forecast_id_a_uuid CHECK (
    length(forecast_id) = 36
    AND substr(forecast_id, 9, 1) = '-'
    AND substr(forecast_id, 14, 1) = '-'
    AND substr(forecast_id, 19, 1) = '-'
    AND substr(forecast_id, 24, 1) = '-'
    AND replace(forecast_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_staff_member_name_not_empty CHECK (length(name) > 0),
  CONSTRAINT forecast_staff_member_folded_name_not_empty CHECK (length(folded_name) > 0),
  CONSTRAINT forecast_staff_member_position_above_zero CHECK (position > 0),
  CONSTRAINT forecast_staff_member_description_not_empty CHECK (description IS NULL OR length(description) > 0),
  CONSTRAINT forecast_staff_member_hourly_cost_numerator_a_number CHECK (
    length(hourly_cost_numerator) BETWEEN 1 AND 40
    AND hourly_cost_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_staff_member_hourly_cost_denominator_above_zero CHECK (
    length(hourly_cost_denominator) BETWEEN 1 AND 40
    AND hourly_cost_denominator NOT GLOB '*[^0-9]*'
    AND hourly_cost_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_staff_member_source_known CHECK (source IN ('measured', 'contract', 'quote', 'survey', 'estimated', 'to_estimate')),
  CONSTRAINT forecast_staff_member_note_not_empty CHECK (note IS NULL OR length(note) > 0)
) STRICT;


-- The hours of each month of a person of the staff.

CREATE TABLE forecast_staff_month (
  id TEXT NOT NULL CONSTRAINT forecast_staff_month_member_known REFERENCES forecast_staff_member (id),
  place INTEGER NOT NULL,
  hours_numerator TEXT NOT NULL,
  hours_denominator TEXT NOT NULL,
  CONSTRAINT forecast_staff_month_one_per_place PRIMARY KEY (id, place),
  CONSTRAINT forecast_staff_month_place_of_a_month CHECK (place BETWEEN 0 AND 11),
  CONSTRAINT forecast_staff_month_hours_numerator_a_number CHECK (
    length(hours_numerator) BETWEEN 1 AND 40
    AND hours_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_staff_month_hours_denominator_above_zero CHECK (
    length(hours_denominator) BETWEEN 1 AND 40
    AND hours_denominator NOT GLOB '*[^0-9]*'
    AND hours_denominator GLOB '*[1-9]*'
  )
) STRICT;


-- The investments of the forecast: a category, a low and a high estimate and the amount kept, the
-- years of its depreciation, none for an investment not depreciated, and its VAT rate in percent.

CREATE TABLE forecast_investment (
  id TEXT PRIMARY KEY NOT NULL,
  forecast_id TEXT NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT forecast_investment_name_unique UNIQUE,
  position INTEGER NOT NULL CONSTRAINT forecast_investment_position_unique UNIQUE,
  category TEXT NOT NULL,
  low_numerator TEXT NOT NULL,
  low_denominator TEXT NOT NULL,
  kept_numerator TEXT NOT NULL,
  kept_denominator TEXT NOT NULL,
  high_numerator TEXT NOT NULL,
  high_denominator TEXT NOT NULL,
  source TEXT NOT NULL,
  note TEXT,
  depreciation_years INTEGER,
  vat_rate_numerator TEXT NOT NULL,
  vat_rate_denominator TEXT NOT NULL,
  CONSTRAINT forecast_investment_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_investment_forecast_id_a_uuid CHECK (
    length(forecast_id) = 36
    AND substr(forecast_id, 9, 1) = '-'
    AND substr(forecast_id, 14, 1) = '-'
    AND substr(forecast_id, 19, 1) = '-'
    AND substr(forecast_id, 24, 1) = '-'
    AND replace(forecast_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_investment_name_not_empty CHECK (length(name) > 0),
  CONSTRAINT forecast_investment_folded_name_not_empty CHECK (length(folded_name) > 0),
  CONSTRAINT forecast_investment_position_above_zero CHECK (position > 0),
  CONSTRAINT forecast_investment_category_not_empty CHECK (length(category) > 0),
  CONSTRAINT forecast_investment_low_numerator_a_number CHECK (
    length(low_numerator) BETWEEN 1 AND 40
    AND low_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_investment_low_denominator_above_zero CHECK (
    length(low_denominator) BETWEEN 1 AND 40
    AND low_denominator NOT GLOB '*[^0-9]*'
    AND low_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_investment_kept_numerator_a_number CHECK (
    length(kept_numerator) BETWEEN 1 AND 40
    AND kept_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_investment_kept_denominator_above_zero CHECK (
    length(kept_denominator) BETWEEN 1 AND 40
    AND kept_denominator NOT GLOB '*[^0-9]*'
    AND kept_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_investment_high_numerator_a_number CHECK (
    length(high_numerator) BETWEEN 1 AND 40
    AND high_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_investment_high_denominator_above_zero CHECK (
    length(high_denominator) BETWEEN 1 AND 40
    AND high_denominator NOT GLOB '*[^0-9]*'
    AND high_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_investment_source_known CHECK (source IN ('measured', 'contract', 'quote', 'survey', 'estimated', 'to_estimate')),
  CONSTRAINT forecast_investment_note_not_empty CHECK (note IS NULL OR length(note) > 0),
  CONSTRAINT forecast_investment_depreciation_years_above_zero CHECK (depreciation_years IS NULL OR depreciation_years > 0),
  CONSTRAINT forecast_investment_vat_rate_numerator_a_number CHECK (
    length(vat_rate_numerator) BETWEEN 1 AND 40
    AND vat_rate_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_investment_vat_rate_denominator_above_zero CHECK (
    length(vat_rate_denominator) BETWEEN 1 AND 40
    AND vat_rate_denominator NOT GLOB '*[^0-9]*'
    AND vat_rate_denominator GLOB '*[1-9]*'
  )
) STRICT;


-- The loans and the aids of the forecast, one list, a name unique among both: a loan, its amount,
-- its yearly rate in percent, its duration and its deferral in months; an aid, its amount and its
-- month, written `YYYY-MM`.

CREATE TABLE forecast_financing (
  id TEXT PRIMARY KEY NOT NULL,
  forecast_id TEXT NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT forecast_financing_name_unique UNIQUE,
  position INTEGER NOT NULL CONSTRAINT forecast_financing_position_unique UNIQUE,
  kind TEXT NOT NULL,
  source TEXT NOT NULL,
  note TEXT,
  amount_numerator TEXT NOT NULL,
  amount_denominator TEXT NOT NULL,
  yearly_rate_numerator TEXT,
  yearly_rate_denominator TEXT,
  months INTEGER,
  deferral INTEGER,
  month TEXT,
  CONSTRAINT forecast_financing_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_financing_forecast_id_a_uuid CHECK (
    length(forecast_id) = 36
    AND substr(forecast_id, 9, 1) = '-'
    AND substr(forecast_id, 14, 1) = '-'
    AND substr(forecast_id, 19, 1) = '-'
    AND substr(forecast_id, 24, 1) = '-'
    AND replace(forecast_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_financing_name_not_empty CHECK (length(name) > 0),
  CONSTRAINT forecast_financing_folded_name_not_empty CHECK (length(folded_name) > 0),
  CONSTRAINT forecast_financing_position_above_zero CHECK (position > 0),
  CONSTRAINT forecast_financing_kind_known CHECK (kind IN ('loan', 'aid')),
  CONSTRAINT forecast_financing_source_known CHECK (source IN ('measured', 'contract', 'quote', 'survey', 'estimated', 'to_estimate')),
  CONSTRAINT forecast_financing_note_not_empty CHECK (note IS NULL OR length(note) > 0),
  CONSTRAINT forecast_financing_amount_numerator_a_number CHECK (
    length(amount_numerator) BETWEEN 1 AND 40
    AND amount_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_financing_amount_denominator_above_zero CHECK (
    length(amount_denominator) BETWEEN 1 AND 40
    AND amount_denominator NOT GLOB '*[^0-9]*'
    AND amount_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_financing_yearly_rate_whole CHECK ((yearly_rate_numerator IS NULL) = (yearly_rate_denominator IS NULL)),
  CONSTRAINT forecast_financing_yearly_rate_numerator_a_number CHECK (
    length(yearly_rate_numerator) BETWEEN 1 AND 40
    AND yearly_rate_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_financing_yearly_rate_denominator_above_zero CHECK (
    length(yearly_rate_denominator) BETWEEN 1 AND 40
    AND yearly_rate_denominator NOT GLOB '*[^0-9]*'
    AND yearly_rate_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_financing_yearly_rate_of_its_kind CHECK ((kind = 'loan') = (yearly_rate_numerator IS NOT NULL)),
  CONSTRAINT forecast_financing_months_of_its_kind CHECK ((kind = 'loan') = (months IS NOT NULL)),
  CONSTRAINT forecast_financing_deferral_of_its_kind CHECK ((kind = 'loan') = (deferral IS NOT NULL)),
  CONSTRAINT forecast_financing_months_above_zero CHECK (months > 0),
  CONSTRAINT forecast_financing_deferral_counted CHECK (deferral >= 0),
  CONSTRAINT forecast_financing_month_of_its_kind CHECK ((kind = 'aid') = (month IS NOT NULL)),
  CONSTRAINT forecast_financing_month_a_month CHECK (
    month GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]'
    AND substr(month, 6, 2) BETWEEN '01' AND '12'
  )
) STRICT;


-- The scenarios of the forecast, each a name and its changes.

CREATE TABLE forecast_scenario (
  id TEXT PRIMARY KEY NOT NULL,
  forecast_id TEXT NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT forecast_scenario_name_unique UNIQUE,
  position INTEGER NOT NULL CONSTRAINT forecast_scenario_position_unique UNIQUE,
  CONSTRAINT forecast_scenario_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_scenario_forecast_id_a_uuid CHECK (
    length(forecast_id) = 36
    AND substr(forecast_id, 9, 1) = '-'
    AND substr(forecast_id, 14, 1) = '-'
    AND substr(forecast_id, 19, 1) = '-'
    AND substr(forecast_id, 24, 1) = '-'
    AND replace(forecast_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_scenario_name_not_empty CHECK (length(name) > 0),
  CONSTRAINT forecast_scenario_folded_name_not_empty CHECK (length(folded_name) > 0),
  CONSTRAINT forecast_scenario_position_above_zero CHECK (position > 0)
) STRICT;


-- The changes of a scenario, in their order: every sale at a percentage; a value set on a sale
-- (`sale_value`), its visitors, a line of its basket or its pieces at a market (`line_id`), its
-- markets, its people or its dates, its amount; the amount kept of a charge or an investment; the
-- amount of a loan; the net pay aimed for. `target_id` names the sale, the charge, the investment
-- or the loan; `value` holds the value set, but markets and dates, held by month.

CREATE TABLE forecast_scenario_change (
  id TEXT PRIMARY KEY NOT NULL,
  scenario_id TEXT NOT NULL CONSTRAINT forecast_scenario_change_scenario_known REFERENCES forecast_scenario (id),
  position INTEGER NOT NULL,
  kind TEXT NOT NULL,
  target_id TEXT,
  sale_value TEXT,
  line_id TEXT,
  value_numerator TEXT,
  value_denominator TEXT,
  CONSTRAINT forecast_scenario_change_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_scenario_change_position_unique UNIQUE (scenario_id, position),
  CONSTRAINT forecast_scenario_change_position_above_zero CHECK (position > 0),
  CONSTRAINT forecast_scenario_change_kind_known CHECK (kind IN ('every_sale', 'sale', 'charge_kept', 'investment_kept', 'loan_amount', 'net_pay_aimed_for')),
  CONSTRAINT forecast_scenario_change_target_id_a_uuid CHECK (
    length(target_id) = 36
    AND substr(target_id, 9, 1) = '-'
    AND substr(target_id, 14, 1) = '-'
    AND substr(target_id, 19, 1) = '-'
    AND substr(target_id, 24, 1) = '-'
    AND replace(target_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_scenario_change_target_id_of_its_kind CHECK ((kind NOT IN ('every_sale', 'net_pay_aimed_for')) = (target_id IS NOT NULL)),
  CONSTRAINT forecast_scenario_change_sale_value_known CHECK (sale_value IS NULL OR sale_value IN ('visitors_in_winter', 'visitors_in_summer', 'basket_line', 'market_pieces', 'markets', 'people_in_winter', 'people_in_summer', 'dates', 'amount')),
  CONSTRAINT forecast_scenario_change_sale_value_of_its_kind CHECK ((kind = 'sale') = (sale_value IS NOT NULL)),
  CONSTRAINT forecast_scenario_change_line_id_a_uuid CHECK (
    length(line_id) = 36
    AND substr(line_id, 9, 1) = '-'
    AND substr(line_id, 14, 1) = '-'
    AND substr(line_id, 19, 1) = '-'
    AND substr(line_id, 24, 1) = '-'
    AND replace(line_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT forecast_scenario_change_line_id_of_its_value CHECK ((sale_value IS NOT NULL AND sale_value IN ('basket_line', 'market_pieces')) = (line_id IS NOT NULL)),
  CONSTRAINT forecast_scenario_change_value_whole CHECK ((value_numerator IS NULL) = (value_denominator IS NULL)),
  CONSTRAINT forecast_scenario_change_value_numerator_a_number CHECK (
    length((CASE WHEN substr(value_numerator, 1, 1) = '-' THEN substr(value_numerator, 2) ELSE value_numerator END)) BETWEEN 1 AND 40
    AND (CASE WHEN substr(value_numerator, 1, 1) = '-' THEN substr(value_numerator, 2) ELSE value_numerator END) NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_scenario_change_value_denominator_above_zero CHECK (
    length(value_denominator) BETWEEN 1 AND 40
    AND value_denominator NOT GLOB '*[^0-9]*'
    AND value_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT forecast_scenario_change_value_of_its_kind CHECK ((sale_value IS NULL OR sale_value NOT IN ('markets', 'dates')) = (value_numerator IS NOT NULL))
) STRICT;


-- The markets or the dates of each month a change of a scenario sets.

CREATE TABLE forecast_scenario_change_month (
  id TEXT NOT NULL CONSTRAINT forecast_scenario_change_month_change_known REFERENCES forecast_scenario_change (id),
  place INTEGER NOT NULL,
  value_numerator TEXT NOT NULL,
  value_denominator TEXT NOT NULL,
  CONSTRAINT forecast_scenario_change_month_one_per_place PRIMARY KEY (id, place),
  CONSTRAINT forecast_scenario_change_month_place_of_a_month CHECK (place BETWEEN 0 AND 11),
  CONSTRAINT forecast_scenario_change_month_value_numerator_a_number CHECK (
    length(value_numerator) BETWEEN 1 AND 40
    AND value_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT forecast_scenario_change_month_value_denominator_above_zero CHECK (
    length(value_denominator) BETWEEN 1 AND 40
    AND value_denominator NOT GLOB '*[^0-9]*'
    AND value_denominator GLOB '*[1-9]*'
  )
) STRICT;
