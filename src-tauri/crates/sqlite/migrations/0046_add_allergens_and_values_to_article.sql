-- What an ingredient or a product resold holds for its label (CPT-26.16; CPT-26.1, CPT-26.2;
-- docs/decisions.md, "The choices of the tickets of AL", choices 1, 2, 5 and 6): its allergens and
-- its traces, the cereals of its gluten and the nuts of its fruits à coque, its seven values per
-- 100 g with their source, and its name on the label. A packaging holds none of them. Every article
-- kept before this migration is not typed: no allergen, no value, no name on the label.
--
-- Whether the allergens of an article are typed, 1 or 0: an article typed with none contained and
-- no trace is known, which one not typed is not, so the rows of `article_allergen` alone cannot
-- tell them apart. A packaging is never typed. The name on the label is the text typed, its
-- asterisks kept, one line of 500 characters at most, trimmed: null when the article's name
-- stands for it, never empty, and never for a packaging. SQLite adds a column with its own checks,
-- not a table constraint: each check names the columns kept before it.
ALTER TABLE article ADD COLUMN allergens_typed INTEGER NOT NULL DEFAULT 0
  CONSTRAINT article_allergens_typed_a_flag CHECK (allergens_typed IN (0, 1))
  CONSTRAINT article_allergens_typed_of_a_food CHECK (
    allergens_typed = 0 OR type <> 'packaging'
  );
ALTER TABLE article ADD COLUMN label_name TEXT
  CONSTRAINT article_label_name_a_line CHECK (
    length(label_name) BETWEEN 1 AND 500 AND label_name = trim(label_name)
  )
  CONSTRAINT article_label_name_of_a_food CHECK (label_name IS NULL OR type <> 'packaging');

-- What the rows of the allergens of an article name: the article and whether it is typed, which a
-- foreign key of two columns looks up. Unique, as its identifier alone is.
CREATE UNIQUE INDEX article_allergens_typed ON article (id, allergens_typed);

-- The allergens of an article, one row each: an allergen it contains or a trace, the "peut
-- contenir" its supplier prints, by the keys of the fourteen of Annex II of Regulation (EU)
-- 1169/2011. `id` is the identifier of the article, as each table of the parts of an object names
-- its owner. One row per allergen, so that an allergen is never both contained and a trace. The
-- rows are those of an article typed alone: `typed` is always 1, and the foreign key of two
-- columns finds the article typed; none hangs on an article not typed. No cascade: the
-- application removes the rows of an article before it. The two foreign keys of the allergens
-- and of their kinds are checked as the unit ends, so that a replacement writes the article, then
-- its allergens, in the order it likes; a row written alone is checked as its statement ends.
CREATE TABLE article_allergen (
  id TEXT NOT NULL,
  allergen TEXT NOT NULL,
  presence TEXT NOT NULL,
  typed INTEGER NOT NULL DEFAULT 1,
  CONSTRAINT article_allergen_one_per_allergen PRIMARY KEY (id, allergen),
  CONSTRAINT article_allergen_of_its_presence UNIQUE (id, allergen, presence),
  CONSTRAINT article_allergen_article_typed FOREIGN KEY (id, typed)
    REFERENCES article (id, allergens_typed) DEFERRABLE INITIALLY DEFERRED,
  CONSTRAINT article_allergen_typed CHECK (typed = 1),
  CONSTRAINT article_allergen_known CHECK (
    allergen IN (
      'gluten', 'crustaceans', 'eggs', 'fish', 'peanuts', 'soybeans', 'milk', 'nuts', 'celery',
      'mustard', 'sesame', 'sulphites', 'lupin', 'molluscs'
    )
  ),
  CONSTRAINT article_allergen_contained_or_a_trace CHECK (presence IN ('contained', 'trace'))
) STRICT;

-- The cereals of the gluten an article contains and the nuts of its fruits à coque, one row each,
-- by the keys of points 1 and 8 of Annex II: a cereal is a kind of gluten, a nut of fruits à
-- coque. The foreign key of three columns finds the allergen of the kind contained by the article,
-- never a trace: `presence` is always 'contained'. That gluten or fruits à coque contained has a
-- kind at least is held by the application. No cascade, checked as the unit ends.
CREATE TABLE article_allergen_kind (
  id TEXT NOT NULL,
  allergen TEXT NOT NULL,
  kind TEXT NOT NULL,
  presence TEXT NOT NULL DEFAULT 'contained',
  CONSTRAINT article_allergen_kind_one_per_kind PRIMARY KEY (id, kind),
  CONSTRAINT article_allergen_kind_of_an_allergen_contained FOREIGN KEY (id, allergen, presence)
    REFERENCES article_allergen (id, allergen, presence) DEFERRABLE INITIALLY DEFERRED,
  CONSTRAINT article_allergen_kind_contained CHECK (presence = 'contained'),
  CONSTRAINT article_allergen_kind_known CHECK (
    (allergen = 'gluten' AND kind IN ('wheat', 'rye', 'barley', 'oats', 'spelt', 'kamut'))
    OR (
      allergen = 'nuts'
      AND kind IN (
        'almonds', 'hazelnuts', 'walnuts', 'cashews', 'pecans', 'brazil_nuts', 'pistachios',
        'macadamia'
      )
    )
  )
) STRICT;

-- The values of an article per 100 g, one row for an article that has them, none for one that has
-- not: its energy in kcal, then its fat, saturates, carbohydrate, sugars, protein and salt in
-- grams, each an exact ratio of zero or more kept as the table `article` keeps one, the seven
-- given together. Their source is one of the four keys, with the day of their last change at the
-- venue (`YYYY-MM-DD`) and, for a supplier's label or sheet alone, the identifier of the preferred
-- offer of the article that day, which names its supplier and its pack. That offer may be deleted
-- since: its identifier stays as it was typed, no foreign key holding it, so that the undo of its
-- deletion finds it again (docs/decisions.md, "The allergens and values of an article on SQLite").
--
-- The saturates are within the fat, the sugars within the carbohydrate. Ratios of 40 digits cannot
-- be multiplied exactly by SQLite: the check compares their products as REAL, a value refused
-- only above the other by more than a billionth of it, so that the table never refuses what the
-- domain takes; one above by less is refused by the domain as the row is read.
CREATE TABLE article_values (
  id TEXT PRIMARY KEY NOT NULL CONSTRAINT article_values_article_known REFERENCES article (id),
  energy_numerator TEXT NOT NULL,
  energy_denominator TEXT NOT NULL,
  fat_numerator TEXT NOT NULL,
  fat_denominator TEXT NOT NULL,
  saturates_numerator TEXT NOT NULL,
  saturates_denominator TEXT NOT NULL,
  carbohydrate_numerator TEXT NOT NULL,
  carbohydrate_denominator TEXT NOT NULL,
  sugars_numerator TEXT NOT NULL,
  sugars_denominator TEXT NOT NULL,
  protein_numerator TEXT NOT NULL,
  protein_denominator TEXT NOT NULL,
  salt_numerator TEXT NOT NULL,
  salt_denominator TEXT NOT NULL,
  source TEXT NOT NULL,
  day TEXT NOT NULL,
  offer_id TEXT,
  CONSTRAINT article_values_energy_not_below_zero CHECK (
    length(energy_numerator) BETWEEN 1 AND 40 AND energy_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT article_values_energy_denominator_above_zero CHECK (
    length(energy_denominator) BETWEEN 1 AND 40
    AND energy_denominator NOT GLOB '*[^0-9]*'
    AND energy_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_values_fat_not_below_zero CHECK (
    length(fat_numerator) BETWEEN 1 AND 40 AND fat_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT article_values_fat_denominator_above_zero CHECK (
    length(fat_denominator) BETWEEN 1 AND 40
    AND fat_denominator NOT GLOB '*[^0-9]*'
    AND fat_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_values_saturates_not_below_zero CHECK (
    length(saturates_numerator) BETWEEN 1 AND 40 AND saturates_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT article_values_saturates_denominator_above_zero CHECK (
    length(saturates_denominator) BETWEEN 1 AND 40
    AND saturates_denominator NOT GLOB '*[^0-9]*'
    AND saturates_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_values_carbohydrate_not_below_zero CHECK (
    length(carbohydrate_numerator) BETWEEN 1 AND 40
    AND carbohydrate_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT article_values_carbohydrate_denominator_above_zero CHECK (
    length(carbohydrate_denominator) BETWEEN 1 AND 40
    AND carbohydrate_denominator NOT GLOB '*[^0-9]*'
    AND carbohydrate_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_values_sugars_not_below_zero CHECK (
    length(sugars_numerator) BETWEEN 1 AND 40 AND sugars_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT article_values_sugars_denominator_above_zero CHECK (
    length(sugars_denominator) BETWEEN 1 AND 40
    AND sugars_denominator NOT GLOB '*[^0-9]*'
    AND sugars_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_values_protein_not_below_zero CHECK (
    length(protein_numerator) BETWEEN 1 AND 40 AND protein_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT article_values_protein_denominator_above_zero CHECK (
    length(protein_denominator) BETWEEN 1 AND 40
    AND protein_denominator NOT GLOB '*[^0-9]*'
    AND protein_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_values_salt_not_below_zero CHECK (
    length(salt_numerator) BETWEEN 1 AND 40 AND salt_numerator NOT GLOB '*[^0-9]*'
  ),
  CONSTRAINT article_values_salt_denominator_above_zero CHECK (
    length(salt_denominator) BETWEEN 1 AND 40
    AND salt_denominator NOT GLOB '*[^0-9]*'
    AND salt_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_values_saturates_within_the_fat CHECK (
    CAST(saturates_numerator AS REAL) * CAST(fat_denominator AS REAL)
    <= CAST(fat_numerator AS REAL) * CAST(saturates_denominator AS REAL) * 1.000000001
  ),
  CONSTRAINT article_values_sugars_within_the_carbohydrate CHECK (
    CAST(sugars_numerator AS REAL) * CAST(carbohydrate_denominator AS REAL)
    <= CAST(carbohydrate_numerator AS REAL) * CAST(sugars_denominator AS REAL) * 1.000000001
  ),
  CONSTRAINT article_values_source_known CHECK (
    source IN ('supplier_label', 'supplier_sheet', 'reference_table', 'estimated')
  ),
  CONSTRAINT article_values_day_a_calendar_day CHECK (date(day) IS day),
  CONSTRAINT article_values_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT article_values_offer_id_a_uuid CHECK (
    length(offer_id) = 36
    AND substr(offer_id, 9, 1) = '-'
    AND substr(offer_id, 14, 1) = '-'
    AND substr(offer_id, 19, 1) = '-'
    AND substr(offer_id, 24, 1) = '-'
    AND replace(offer_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT article_values_offer_of_a_supplier_source CHECK (
    offer_id IS NULL OR source IN ('supplier_label', 'supplier_sheet')
  )
) STRICT;
