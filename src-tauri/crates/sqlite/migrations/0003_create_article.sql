-- The articles of Purchasing: anything bought, with the unit it is dosed in and, when they are
-- known, what a piece and what a litre of it weigh. The identifier is a UUID written in lower case
-- with hyphens, the one form the application writes, checked by its shape so that no other
-- spelling of one identifier can stand beside it. `folded_name` is the name as the application folds it to tell two names apart,
-- whatever the case of their letters: the application writes it, never `lower()` of SQLite, which
-- folds only the letters of ASCII. It belongs to one article: the table refuses a second one
-- itself.
--
-- How an exact number is kept, here and in every later table: a ratio is two `TEXT` columns of
-- base-ten digits, `<what>_numerator` and `<what>_denominator`, as it travels (its wire form):
-- 40 digits at most, the sign apart, the denominator above zero, in lowest terms as the
-- application writes it. A quantity adds `<what>_unit`, one of the units of the product. A
-- quantity that may be unknown has its three columns null together.
--
-- What the application refuses, the table refuses too: a type and a unit are of the closed lists
-- of the product, and a weight is a mass above zero, so its numerator is digits alone, one of them
-- not zero, and its unit is the gram or the kilogram.
CREATE TABLE article (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT article_folded_name_unique UNIQUE,
  type TEXT NOT NULL,
  unit TEXT NOT NULL,
  piece_weight_numerator TEXT,
  piece_weight_denominator TEXT,
  piece_weight_unit TEXT,
  litre_weight_numerator TEXT,
  litre_weight_denominator TEXT,
  litre_weight_unit TEXT,
  CONSTRAINT article_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT article_type_known CHECK (type IN ('ingredient', 'packaging', 'resold_as_it_is')),
  CONSTRAINT article_unit_known CHECK (
    unit IN ('gram', 'kilogram', 'millilitre', 'litre', 'piece')
  ),
  CONSTRAINT article_piece_weight_whole CHECK (
    (piece_weight_numerator IS NULL) = (piece_weight_denominator IS NULL)
    AND (piece_weight_numerator IS NULL) = (piece_weight_unit IS NULL)
  ),
  CONSTRAINT article_piece_weight_denominator_above_zero CHECK (
    length(piece_weight_denominator) BETWEEN 1 AND 40
    AND piece_weight_denominator NOT GLOB '*[^0-9]*'
    AND piece_weight_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_piece_weight_above_zero CHECK (
    length(piece_weight_numerator) BETWEEN 1 AND 40
    AND piece_weight_numerator NOT GLOB '*[^0-9]*'
    AND piece_weight_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_piece_weight_unit_of_mass CHECK (piece_weight_unit IN ('gram', 'kilogram')),
  CONSTRAINT article_litre_weight_whole CHECK (
    (litre_weight_numerator IS NULL) = (litre_weight_denominator IS NULL)
    AND (litre_weight_numerator IS NULL) = (litre_weight_unit IS NULL)
  ),
  CONSTRAINT article_litre_weight_denominator_above_zero CHECK (
    length(litre_weight_denominator) BETWEEN 1 AND 40
    AND litre_weight_denominator NOT GLOB '*[^0-9]*'
    AND litre_weight_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_litre_weight_above_zero CHECK (
    length(litre_weight_numerator) BETWEEN 1 AND 40
    AND litre_weight_numerator NOT GLOB '*[^0-9]*'
    AND litre_weight_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_litre_weight_unit_of_mass CHECK (litre_weight_unit IN ('gram', 'kilogram'))
) STRICT;
