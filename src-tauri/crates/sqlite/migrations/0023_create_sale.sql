-- The sales of Profitability (CPT-13.2, CPT-13.3, CPT-13.7): a product sold on a channel at a price
-- of a piece including tax, with its VAT rate of its own when it has one. The identifiers are UUIDs
-- written in lower case with hyphens, checked by their shape as in the table `article`.
--
-- The product is a recipe of Recipes or an article of Purchasing, never both: exactly one of
-- `recipe_id` and `article_id` is given, which the table holds itself, as `recipe_component` holds
-- its ingredient or its nested recipe. A sale keeps its channel and its product: the three foreign
-- keys have no cascade, so they refuse the deletion of a channel a product is sold on, and of a
-- recipe or an article sold, whatever the application checked before. That the product may be
-- sold (a recipe whose yield is a number of pieces, an article dosed in pieces that is not
-- packaging) is held by the application, which reads the product when the sale is made.
--
-- A product is sold once on a channel: the two unique constraints refuse a second sale of a recipe
-- or of an article on it (a null column is never equal to another, so each holds for the product
-- it names). Their indexes, which begin with the channel, are what the sales of a channel are read
-- by; the sales of a product are read by the two indexes below.
--
-- The price is above zero, kept as the table `article` keeps a ratio, its numerator digits alone
-- with one of them not zero. The VAT rate of its own is none when the product takes the default
-- of the channel (Q-1005), both columns null together, and otherwise in percent, 0 or more and
-- below 100, compared on its digits as the loss of a component is (`recipe_component`).
CREATE TABLE sale (
  id TEXT PRIMARY KEY NOT NULL,
  channel_id TEXT NOT NULL CONSTRAINT sale_channel_known REFERENCES channel (id),
  recipe_id TEXT CONSTRAINT sale_recipe_known REFERENCES recipe (id),
  article_id TEXT CONSTRAINT sale_article_known REFERENCES article (id),
  price_numerator TEXT NOT NULL,
  price_denominator TEXT NOT NULL,
  vat_rate_numerator TEXT,
  vat_rate_denominator TEXT,
  CONSTRAINT sale_one_per_channel_and_recipe UNIQUE (channel_id, recipe_id),
  CONSTRAINT sale_one_per_channel_and_article UNIQUE (channel_id, article_id),
  CONSTRAINT sale_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT sale_channel_id_a_uuid CHECK (
    length(channel_id) = 36
    AND substr(channel_id, 9, 1) = '-'
    AND substr(channel_id, 14, 1) = '-'
    AND substr(channel_id, 19, 1) = '-'
    AND substr(channel_id, 24, 1) = '-'
    AND replace(channel_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT sale_recipe_id_a_uuid CHECK (
    length(recipe_id) = 36
    AND substr(recipe_id, 9, 1) = '-'
    AND substr(recipe_id, 14, 1) = '-'
    AND substr(recipe_id, 19, 1) = '-'
    AND substr(recipe_id, 24, 1) = '-'
    AND replace(recipe_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT sale_article_id_a_uuid CHECK (
    length(article_id) = 36
    AND substr(article_id, 9, 1) = '-'
    AND substr(article_id, 14, 1) = '-'
    AND substr(article_id, 19, 1) = '-'
    AND substr(article_id, 24, 1) = '-'
    AND replace(article_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT sale_a_recipe_or_an_article CHECK ((recipe_id IS NULL) <> (article_id IS NULL)),
  CONSTRAINT sale_price_denominator_above_zero CHECK (
    length(price_denominator) BETWEEN 1 AND 40
    AND price_denominator NOT GLOB '*[^0-9]*'
    AND price_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT sale_price_above_zero CHECK (
    length(price_numerator) BETWEEN 1 AND 40
    AND price_numerator NOT GLOB '*[^0-9]*'
    AND price_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT sale_vat_rate_whole CHECK ((vat_rate_numerator IS NULL) = (vat_rate_denominator IS NULL)),
  CONSTRAINT sale_vat_rate_denominator_above_zero CHECK (
    length(vat_rate_denominator) BETWEEN 1 AND 40
    AND vat_rate_denominator NOT GLOB '*[^0-9]*'
    AND vat_rate_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT sale_vat_rate_in_bounds CHECK (
    length(vat_rate_numerator) BETWEEN 1 AND 40
    AND vat_rate_numerator NOT GLOB '*[^0-9]*'
    AND (
      length(ltrim(vat_rate_numerator, '0')) < length(ltrim(vat_rate_denominator, '0') || '00')
      OR (
        length(ltrim(vat_rate_numerator, '0')) = length(ltrim(vat_rate_denominator, '0') || '00')
        AND ltrim(vat_rate_numerator, '0') < ltrim(vat_rate_denominator, '0') || '00'
      )
    )
  )
) STRICT;

-- What the sales of a recipe are read by, and what the foreign key looks through when a recipe is
-- deleted.
CREATE INDEX sale_recipe ON sale (recipe_id);
-- What the sales of an article are read by, and what the foreign key looks through when an article
-- is deleted.
CREATE INDEX sale_article ON sale (article_id);
