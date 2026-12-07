-- The packaging of a product on a channel in Profitability (CPT-13.4, CPT-13.7): an article of
-- Purchasing that each piece sold takes, with the quantity of it a piece takes, counted in the unit
-- the article is dosed in. The identifiers are UUIDs written in lower case with hyphens, checked by
-- their shape as in the table `article`.
--
-- A packaging keeps its sale and its article: the two foreign keys have no cascade, so they refuse
-- the deletion of a sale that has a packaging, which the application removes first, each with its
-- entry in the change journal, and of an article used as packaging, whatever the application
-- checked before. That the article is of the type packaging is held by the application, which
-- reads the article when the packaging is added.
--
-- An article packs a sale once: the unique constraint refuses a second. The packaging of a sale is
-- in one order, the one it was added in, that of its positions: a whole number above zero that
-- belongs to one packaging of its sale, the next one after every position of the sale given to a
-- packaging added. A position is a key that stays: removing a packaging leaves its place empty, so
-- the positions of a sale need not follow each other. The index of that constraint is what the
-- packaging of a sale is read by.
--
-- The quantity per piece is above zero, kept as the table `article` keeps a ratio, its numerator
-- digits alone with one of them not zero.
CREATE TABLE sale_packaging (
  id TEXT PRIMARY KEY NOT NULL,
  sale_id TEXT NOT NULL CONSTRAINT sale_packaging_sale_known REFERENCES sale (id),
  article_id TEXT NOT NULL CONSTRAINT sale_packaging_article_known REFERENCES article (id),
  position INTEGER NOT NULL,
  quantity_per_piece_numerator TEXT NOT NULL,
  quantity_per_piece_denominator TEXT NOT NULL,
  CONSTRAINT sale_packaging_position_unique UNIQUE (sale_id, position),
  CONSTRAINT sale_packaging_one_per_sale_and_article UNIQUE (sale_id, article_id),
  CONSTRAINT sale_packaging_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT sale_packaging_sale_id_a_uuid CHECK (
    length(sale_id) = 36
    AND substr(sale_id, 9, 1) = '-'
    AND substr(sale_id, 14, 1) = '-'
    AND substr(sale_id, 19, 1) = '-'
    AND substr(sale_id, 24, 1) = '-'
    AND replace(sale_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT sale_packaging_article_id_a_uuid CHECK (
    length(article_id) = 36
    AND substr(article_id, 9, 1) = '-'
    AND substr(article_id, 14, 1) = '-'
    AND substr(article_id, 19, 1) = '-'
    AND substr(article_id, 24, 1) = '-'
    AND replace(article_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT sale_packaging_position_above_zero CHECK (position > 0),
  CONSTRAINT sale_packaging_quantity_per_piece_denominator_above_zero CHECK (
    length(quantity_per_piece_denominator) BETWEEN 1 AND 40
    AND quantity_per_piece_denominator NOT GLOB '*[^0-9]*'
    AND quantity_per_piece_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT sale_packaging_quantity_per_piece_above_zero CHECK (
    length(quantity_per_piece_numerator) BETWEEN 1 AND 40
    AND quantity_per_piece_numerator NOT GLOB '*[^0-9]*'
    AND quantity_per_piece_numerator GLOB '*[1-9]*'
  )
) STRICT;

-- What the packaging an article is used as is read by, and what the foreign key looks through when
-- an article is deleted.
CREATE INDEX sale_packaging_article ON sale_packaging (article_id);
