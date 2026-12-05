-- The variants of an article (docs/decisions.md, "variants of an article (J)"): one "Chocolat
-- noir" with its variants, each with a name, its own weight of a piece and of a litre when it
-- weighs otherwise than its article, and its offers. An article without variants has none, as
-- every article kept before this table. The identifiers are UUIDs written in lower case with
-- hyphens, checked by their shape as in the table `article`. The foreign key of the article has no
-- cascade: the application deletes the variants of an article before it. `folded_name` is the name
-- as the application folds it, as the table `article` keeps it: it belongs to one variant of an
-- article, which the unique constraint refuses a second of. The weights are kept as those of the
-- table `article`, each a mass above zero or null together.
CREATE TABLE article_variant (
  id TEXT PRIMARY KEY NOT NULL,
  article_id TEXT NOT NULL CONSTRAINT article_variant_article_known REFERENCES article (id),
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL,
  piece_weight_numerator TEXT,
  piece_weight_denominator TEXT,
  piece_weight_unit TEXT,
  litre_weight_numerator TEXT,
  litre_weight_denominator TEXT,
  litre_weight_unit TEXT,
  CONSTRAINT article_variant_folded_name_unique UNIQUE (article_id, folded_name),
  CONSTRAINT article_variant_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT article_variant_article_id_a_uuid CHECK (
    length(article_id) = 36
    AND substr(article_id, 9, 1) = '-'
    AND substr(article_id, 14, 1) = '-'
    AND substr(article_id, 19, 1) = '-'
    AND substr(article_id, 24, 1) = '-'
    AND replace(article_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT article_variant_name_not_empty CHECK (name <> '' AND folded_name <> ''),
  CONSTRAINT article_variant_piece_weight_whole CHECK (
    (piece_weight_numerator IS NULL) = (piece_weight_denominator IS NULL)
    AND (piece_weight_numerator IS NULL) = (piece_weight_unit IS NULL)
  ),
  CONSTRAINT article_variant_piece_weight_denominator_above_zero CHECK (
    length(piece_weight_denominator) BETWEEN 1 AND 40
    AND piece_weight_denominator NOT GLOB '*[^0-9]*'
    AND piece_weight_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_variant_piece_weight_above_zero CHECK (
    length(piece_weight_numerator) BETWEEN 1 AND 40
    AND piece_weight_numerator NOT GLOB '*[^0-9]*'
    AND piece_weight_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_variant_piece_weight_unit_of_mass CHECK (
    piece_weight_unit IN ('gram', 'kilogram')
  ),
  CONSTRAINT article_variant_litre_weight_whole CHECK (
    (litre_weight_numerator IS NULL) = (litre_weight_denominator IS NULL)
    AND (litre_weight_numerator IS NULL) = (litre_weight_unit IS NULL)
  ),
  CONSTRAINT article_variant_litre_weight_denominator_above_zero CHECK (
    length(litre_weight_denominator) BETWEEN 1 AND 40
    AND litre_weight_denominator NOT GLOB '*[^0-9]*'
    AND litre_weight_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_variant_litre_weight_above_zero CHECK (
    length(litre_weight_numerator) BETWEEN 1 AND 40
    AND litre_weight_numerator NOT GLOB '*[^0-9]*'
    AND litre_weight_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_variant_litre_weight_unit_of_mass CHECK (
    litre_weight_unit IN ('gram', 'kilogram')
  )
) STRICT;

-- What the variants of an article are read by, and what the foreign key looks through when an
-- article is deleted.
CREATE INDEX article_variant_article ON article_variant (article_id);

-- The variant of its article an offer belongs to: null for an offer of an article without
-- variants, which every offer kept before this column has. That an article with variants has
-- every offer in one of them, and that the variant is one of the article of the offer, is held by
-- the application, which reads the offers and the variants of an article under the lock of
-- writing; SQLite adds a column with a reference and a check, not a table constraint, so the
-- article of the variant cannot be checked by a foreign key of two columns. The foreign key has no
-- cascade: it refuses the deletion of a variant that holds an offer.
ALTER TABLE offer ADD COLUMN variant_id TEXT
  CONSTRAINT offer_variant_known REFERENCES article_variant (id)
  CONSTRAINT offer_variant_id_a_uuid CHECK (
    variant_id IS NULL
    OR (
      length(variant_id) = 36
      AND substr(variant_id, 9, 1) = '-'
      AND substr(variant_id, 14, 1) = '-'
      AND substr(variant_id, 19, 1) = '-'
      AND substr(variant_id, 24, 1) = '-'
      AND replace(variant_id, '-', '') NOT GLOB '*[^0-9a-f]*'
    )
  );

-- Whether the offer is the preferred offer of its variant, 1 or 0: 0 for an offer without
-- variant. Each variant has one preferred offer at most, which the partial unique index refuses a
-- second of; the application clears the earlier one before it sets the new one, in one unit. The
-- preferred offer of an article with variants is the preferred offer of one of them, the variant
-- for the article, which the check holds of each offer. Kept as a flag beside `is_preferred`
-- rather than as a column of the variant naming its offer, so that a variant and its offers never
-- name each other, and the rule is written as the one of the article is.
ALTER TABLE offer ADD COLUMN is_preferred_in_variant INTEGER NOT NULL DEFAULT 0
  CONSTRAINT offer_is_preferred_in_variant_a_boolean CHECK (is_preferred_in_variant IN (0, 1))
  CONSTRAINT offer_preferred_in_a_variant_only CHECK (
    is_preferred_in_variant = 0 OR variant_id IS NOT NULL
  )
  CONSTRAINT offer_preferred_of_its_variant_when_preferred CHECK (
    variant_id IS NULL OR is_preferred = 0 OR is_preferred_in_variant = 1
  );

CREATE UNIQUE INDEX offer_one_preferred_per_variant ON offer (variant_id)
WHERE is_preferred_in_variant = 1;
-- What the offers of a variant are read by, and what the foreign key looks through when a variant
-- is deleted.
CREATE INDEX offer_variant ON offer (variant_id);

-- The variant of its article an ingredient of a recipe asks for, costed at the preferred offer of
-- that variant and never at another's: null for a line that asks for the article, any variant, or
-- that is pinned on an offer (migration 0016), the variant of a pinned offer being the offer's.
-- The application keeps a variant and an offer exclusive, and that the variant is one of the
-- article of the component, which it reads under the lock of writing when the component is
-- changed. The foreign key has no cascade, so it refuses the deletion of a variant a component
-- asks for. A nested recipe never has one.
ALTER TABLE recipe_component ADD COLUMN variant_id TEXT
  CONSTRAINT recipe_component_variant_known REFERENCES article_variant (id)
  CONSTRAINT recipe_component_variant_id_a_uuid CHECK (
    variant_id IS NULL
    OR (
      length(variant_id) = 36
      AND substr(variant_id, 9, 1) = '-'
      AND substr(variant_id, 14, 1) = '-'
      AND substr(variant_id, 19, 1) = '-'
      AND substr(variant_id, 24, 1) = '-'
      AND replace(variant_id, '-', '') NOT GLOB '*[^0-9a-f]*'
    )
  )
  CONSTRAINT recipe_component_variant_of_an_ingredient CHECK (
    variant_id IS NULL OR article_id IS NOT NULL
  )
  CONSTRAINT recipe_component_variant_or_offer CHECK (
    variant_id IS NULL OR offer_id IS NULL
  );

-- What the components asking for a variant are read by, and what the foreign key looks through
-- when a variant is deleted.
CREATE INDEX recipe_component_variant ON recipe_component (variant_id);
