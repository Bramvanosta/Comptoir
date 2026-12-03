-- The offers of Purchasing: what ties an article to a supplier that sells it, with the pack it is
-- sold in and whether it is the preferred offer of its article. The identifiers are UUIDs written
-- in lower case with hyphens, checked by their shape as in the table `article`. An offer keeps its
-- article and its supplier: the two foreign keys have no cascade, so they refuse the deletion of
-- an article or of a supplier that has an offer, whatever the application asked before.
--
-- The pack size is a quantity above zero, kept as the table `article` keeps one: a numerator and a
-- denominator of base-ten digits, and a unit of the product, here any of them. A pack without a
-- name has none (null), never an empty one. Whether the offer is preferred is 1 or 0.
--
-- One offer per article is the preferred one: the partial unique index refuses a second. The
-- application clears the earlier one before it sets the new one, in one unit. That an article with
-- offers has a preferred one at all is held by the application, which changes the offers of one
-- article one after the other.
CREATE TABLE offer (
  id TEXT PRIMARY KEY NOT NULL,
  article_id TEXT NOT NULL CONSTRAINT offer_article_known REFERENCES article (id),
  supplier_id TEXT NOT NULL CONSTRAINT offer_supplier_known REFERENCES supplier (id),
  pack_size_numerator TEXT NOT NULL,
  pack_size_denominator TEXT NOT NULL,
  pack_size_unit TEXT NOT NULL,
  pack_name TEXT,
  is_preferred INTEGER NOT NULL,
  CONSTRAINT offer_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT offer_article_id_a_uuid CHECK (
    length(article_id) = 36
    AND substr(article_id, 9, 1) = '-'
    AND substr(article_id, 14, 1) = '-'
    AND substr(article_id, 19, 1) = '-'
    AND substr(article_id, 24, 1) = '-'
    AND replace(article_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT offer_supplier_id_a_uuid CHECK (
    length(supplier_id) = 36
    AND substr(supplier_id, 9, 1) = '-'
    AND substr(supplier_id, 14, 1) = '-'
    AND substr(supplier_id, 19, 1) = '-'
    AND substr(supplier_id, 24, 1) = '-'
    AND replace(supplier_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT offer_pack_size_denominator_above_zero CHECK (
    length(pack_size_denominator) BETWEEN 1 AND 40
    AND pack_size_denominator NOT GLOB '*[^0-9]*'
    AND pack_size_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT offer_pack_size_above_zero CHECK (
    length(pack_size_numerator) BETWEEN 1 AND 40
    AND pack_size_numerator NOT GLOB '*[^0-9]*'
    AND pack_size_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT offer_pack_size_unit_known CHECK (
    pack_size_unit IN ('gram', 'kilogram', 'millilitre', 'litre', 'piece')
  ),
  CONSTRAINT offer_pack_name_not_empty CHECK (pack_name <> ''),
  CONSTRAINT offer_is_preferred_a_boolean CHECK (is_preferred IN (0, 1))
) STRICT;

CREATE UNIQUE INDEX offer_one_preferred_per_article ON offer (article_id) WHERE is_preferred = 1;
-- What the offers of an article and of a supplier are read by, and what the foreign keys look
-- through when an article or a supplier is deleted.
CREATE INDEX offer_article ON offer (article_id);
CREATE INDEX offer_supplier ON offer (supplier_id);
