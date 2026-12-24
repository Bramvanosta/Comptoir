-- The weight of a piece after baking and the mark without nutrition values of a recipe (CPT-26.18,
-- docs/decisions.md, "The choices of the tickets of AL", choices 15 and 16). The weight is what one
-- piece weighs after baking, or the whole cake, weighed once: an exact mass above zero in the wire
-- form of a quantity, its three columns null together, for a recipe whose yield is in pieces alone;
-- null for every recipe kept before these columns, which waits to be weighed. The mark is 1 for a
-- recipe without nutrition values, an infusion whose values as sold cannot be drawn from its
-- leaves, 0 otherwise, which every recipe kept before is. SQLite adds a column with its own checks,
-- not a table constraint, and a check names only the columns added before it: the three columns of
-- the weight are held null together by the check of the mark, added last.
ALTER TABLE recipe ADD COLUMN piece_weight_after_baking_numerator TEXT
  CONSTRAINT recipe_piece_weight_after_baking_above_zero CHECK (
    length(piece_weight_after_baking_numerator) BETWEEN 1 AND 40
    AND piece_weight_after_baking_numerator NOT GLOB '*[^0-9]*'
    AND piece_weight_after_baking_numerator GLOB '*[1-9]*'
  );
ALTER TABLE recipe ADD COLUMN piece_weight_after_baking_denominator TEXT
  CONSTRAINT recipe_piece_weight_after_baking_denominator_above_zero CHECK (
    length(piece_weight_after_baking_denominator) BETWEEN 1 AND 40
    AND piece_weight_after_baking_denominator NOT GLOB '*[^0-9]*'
    AND piece_weight_after_baking_denominator GLOB '*[1-9]*'
  );
ALTER TABLE recipe ADD COLUMN piece_weight_after_baking_unit TEXT
  CONSTRAINT recipe_piece_weight_after_baking_a_mass_of_pieces CHECK (
    piece_weight_after_baking_unit IS NULL
    OR (piece_weight_after_baking_unit IN ('gram', 'kilogram') AND yield_unit = 'piece')
  );
ALTER TABLE recipe ADD COLUMN without_nutrition_values INTEGER NOT NULL DEFAULT 0
  CONSTRAINT recipe_without_nutrition_values_a_flag CHECK (without_nutrition_values IN (0, 1))
  CONSTRAINT recipe_piece_weight_after_baking_null_together CHECK (
    (piece_weight_after_baking_numerator IS NULL) = (piece_weight_after_baking_unit IS NULL)
    AND (piece_weight_after_baking_denominator IS NULL) = (piece_weight_after_baking_unit IS NULL)
  );
