-- What tells one offer from another beside its pack (docs/decisions.md, "The trial of the
-- assistant on real recipes"): the brand of the product, its range, its label as a free text, the
-- link to its page at the supplier and a note, each null when the offer has none, which every
-- offer kept before these columns has. The application keeps each one line, trimmed, never empty;
-- the table refuses an empty one, and a link that is not the address of a page on the web.
ALTER TABLE offer ADD COLUMN brand TEXT CONSTRAINT offer_brand_not_empty CHECK (brand <> '');
ALTER TABLE offer ADD COLUMN product_range TEXT
  CONSTRAINT offer_product_range_not_empty CHECK (product_range <> '');
ALTER TABLE offer ADD COLUMN label TEXT CONSTRAINT offer_label_not_empty CHECK (label <> '');
ALTER TABLE offer ADD COLUMN link TEXT
  CONSTRAINT offer_link_a_page CHECK (link GLOB 'https://?*' OR link GLOB 'http://?*');
ALTER TABLE offer ADD COLUMN note TEXT CONSTRAINT offer_note_not_empty CHECK (note <> '');
