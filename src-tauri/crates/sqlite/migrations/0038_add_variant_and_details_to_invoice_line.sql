-- The reading fills the article, its variant and the offer (CPT-20 of the acceptance of
-- 0.3.0-rc.2; decisions.md, "The reading fills the article, its variant and the offer").
--
-- What the reading proposes of a line gains the variant that changes the use of the product
-- (`proposed_variant`, `T65`), the brand, the range and the label of its offer
-- (`proposed_brand`, `proposed_range`, `proposed_label`), what else the line prints that its note
-- keeps (`proposed_details`, `blanche`), the variant the offers of an article without variants
-- would go into (`proposed_variant_of_its_offers`, `64 %`), and the article of the station the
-- line may be, which the reading is not sure of (`proposed_resembles`).
--
-- What a line is linked to gains the variant its offer goes into: one the article has
-- (`link_variant_id`), or a name the recording adds (`link_variant_name`), with, for the first
-- variants of an article without variants, the one its offers go into
-- (`link_variant_of_its_offers`); and an article to create gains the variant and the brand, the
-- range and the label of its first offer (`link_variant_name`, `link_brand`, `link_range`,
-- `link_label`).
--
-- A text is one line, never empty: a name of 200 characters at most as the other names of a line,
-- a brand, a range and a label of 60 as an offer keeps them, the details of 120 as its note. The
-- identifier of a variant names no row: the recording reads it again, a line whose variant is gone
-- is to link again. Each kept as nullable columns of its own, so that the rows kept before stay as
-- they are.
ALTER TABLE invoice_line ADD COLUMN proposed_variant TEXT
  CONSTRAINT invoice_line_proposed_variant_one_line CHECK (
    length(proposed_variant) BETWEEN 1 AND 200
    AND instr(proposed_variant, char(10)) = 0
    AND instr(proposed_variant, char(13)) = 0
  );
ALTER TABLE invoice_line ADD COLUMN proposed_brand TEXT
  CONSTRAINT invoice_line_proposed_brand_one_line CHECK (
    length(proposed_brand) BETWEEN 1 AND 60
    AND instr(proposed_brand, char(10)) = 0
    AND instr(proposed_brand, char(13)) = 0
  );
ALTER TABLE invoice_line ADD COLUMN proposed_range TEXT
  CONSTRAINT invoice_line_proposed_range_one_line CHECK (
    length(proposed_range) BETWEEN 1 AND 60
    AND instr(proposed_range, char(10)) = 0
    AND instr(proposed_range, char(13)) = 0
  );
ALTER TABLE invoice_line ADD COLUMN proposed_label TEXT
  CONSTRAINT invoice_line_proposed_label_one_line CHECK (
    length(proposed_label) BETWEEN 1 AND 60
    AND instr(proposed_label, char(10)) = 0
    AND instr(proposed_label, char(13)) = 0
  );
ALTER TABLE invoice_line ADD COLUMN proposed_details TEXT
  CONSTRAINT invoice_line_proposed_details_one_line CHECK (
    length(proposed_details) BETWEEN 1 AND 120
    AND instr(proposed_details, char(10)) = 0
    AND instr(proposed_details, char(13)) = 0
  );
ALTER TABLE invoice_line ADD COLUMN proposed_variant_of_its_offers TEXT
  CONSTRAINT invoice_line_proposed_variant_of_its_offers_one_line CHECK (
    length(proposed_variant_of_its_offers) BETWEEN 1 AND 200
    AND instr(proposed_variant_of_its_offers, char(10)) = 0
    AND instr(proposed_variant_of_its_offers, char(13)) = 0
  );
ALTER TABLE invoice_line ADD COLUMN proposed_resembles TEXT
  CONSTRAINT invoice_line_proposed_resembles_one_line CHECK (
    length(proposed_resembles) BETWEEN 1 AND 200
    AND instr(proposed_resembles, char(10)) = 0
    AND instr(proposed_resembles, char(13)) = 0
  );
ALTER TABLE invoice_line ADD COLUMN link_variant_id TEXT
  CONSTRAINT invoice_line_link_variant_id_an_identifier CHECK (length(link_variant_id) = 36);
ALTER TABLE invoice_line ADD COLUMN link_variant_name TEXT
  CONSTRAINT invoice_line_link_variant_name_one_line CHECK (
    length(link_variant_name) BETWEEN 1 AND 200
    AND instr(link_variant_name, char(10)) = 0
    AND instr(link_variant_name, char(13)) = 0
  );
ALTER TABLE invoice_line ADD COLUMN link_variant_of_its_offers TEXT
  CONSTRAINT invoice_line_link_variant_of_its_offers_one_line CHECK (
    length(link_variant_of_its_offers) BETWEEN 1 AND 200
    AND instr(link_variant_of_its_offers, char(10)) = 0
    AND instr(link_variant_of_its_offers, char(13)) = 0
  );
ALTER TABLE invoice_line ADD COLUMN link_brand TEXT
  CONSTRAINT invoice_line_link_brand_one_line CHECK (
    length(link_brand) BETWEEN 1 AND 60
    AND instr(link_brand, char(10)) = 0
    AND instr(link_brand, char(13)) = 0
  );
ALTER TABLE invoice_line ADD COLUMN link_range TEXT
  CONSTRAINT invoice_line_link_range_one_line CHECK (
    length(link_range) BETWEEN 1 AND 60
    AND instr(link_range, char(10)) = 0
    AND instr(link_range, char(13)) = 0
  );
ALTER TABLE invoice_line ADD COLUMN link_label TEXT
  CONSTRAINT invoice_line_link_label_one_line CHECK (
    length(link_label) BETWEEN 1 AND 60
    AND instr(link_label, char(10)) = 0
    AND instr(link_label, char(13)) = 0
  );
