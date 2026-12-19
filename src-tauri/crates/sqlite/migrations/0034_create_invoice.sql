-- The supplier invoices of Purchasing (CPT-29.12): each invoice dropped, its file, the readings by
-- AI it took, its lines with what each is linked to, and the labels confirmed of each supplier. An
-- invoice not recorded is kept outside the change journal, with its readings and the person's
-- corrections; only its recording is journaled, with the labels it confirms (decisions.md, "The
-- choices of the tickets of M5", 1 and 2). No trigger: the import keeps triggers on the tables kept
-- for good alone, and a statement of an invoice that fired one would change rows its store does not
-- count (`SqliteStores::changed_invoice_rows`).
--
-- The identifiers are UUIDs written in lower case with hyphens, checked by their shape as in the
-- table `article`. A text is one line of 200 characters at most, never empty (an empty one is
-- none), but the label of a line, which is empty when the invoice prints none (a line the person
-- links or leaves); the name of a file is one of 255. An amount, a quantity and a rate are each kept as the table
-- `article` keeps a ratio, a numerator and a denominator of base-ten digits; an amount or a
-- quantity read keeps its sign, a discount being a line below zero, so their numerator may start
-- with a minus. A rate is 0 % or more; that it is below 100 % the domain checks exactly, which a
-- comparison of SQLite, in floats, would not. A day is a day of the calendar written
-- `YYYY-MM-DD`, as the table `purchase_price` writes it; an invoice may be dated before 2000. A
-- time is the time of the clock of the station, in UTC, written in RFC 3339 with nine digits of a
-- second, as the journal writes its times.
--
-- The supplier, the offers and the articles an invoice names are not foreign keys: an invoice
-- outlives a supplier, an offer or an article deleted since, which its reading then says gone.
--
-- Its state is to read, with why its last reading failed if one did; to review; or recorded, by the
-- write of the journal that recorded it (`recorded_in`) at its time. A supplier has one invoice of a
-- number recorded, compared character for character (`invoice_already_recorded`, CPT-29.4).
CREATE TABLE invoice (
  id TEXT PRIMARY KEY NOT NULL,
  file_name TEXT NOT NULL,
  file_kind TEXT NOT NULL,
  state TEXT NOT NULL,
  failure TEXT,
  recorded_in TEXT,
  recorded_at TEXT,
  supplier_id TEXT,
  supplier_written TEXT,
  supplier_proposed TEXT,
  number TEXT,
  date TEXT,
  amount_excluding_vat_numerator TEXT,
  amount_excluding_vat_denominator TEXT,
  vat_numerator TEXT,
  vat_denominator TEXT,
  amount_including_vat_numerator TEXT,
  amount_including_vat_denominator TEXT,
  CONSTRAINT invoice_amount_excluding_vat_a_ratio CHECK (
    (amount_excluding_vat_numerator IS NULL) = (amount_excluding_vat_denominator IS NULL)
    AND length(ltrim(amount_excluding_vat_numerator, '-')) BETWEEN 1 AND 40
    AND length(amount_excluding_vat_numerator) - length(ltrim(amount_excluding_vat_numerator, '-'))
      <= 1
    AND ltrim(amount_excluding_vat_numerator, '-') NOT GLOB '*[^0-9]*'
    AND length(amount_excluding_vat_denominator) BETWEEN 1 AND 40
    AND amount_excluding_vat_denominator NOT GLOB '*[^0-9]*'
    AND amount_excluding_vat_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT invoice_amount_including_vat_a_ratio CHECK (
    (amount_including_vat_numerator IS NULL) = (amount_including_vat_denominator IS NULL)
    AND length(ltrim(amount_including_vat_numerator, '-')) BETWEEN 1 AND 40
    AND length(amount_including_vat_numerator) - length(ltrim(amount_including_vat_numerator, '-'))
      <= 1
    AND ltrim(amount_including_vat_numerator, '-') NOT GLOB '*[^0-9]*'
    AND length(amount_including_vat_denominator) BETWEEN 1 AND 40
    AND amount_including_vat_denominator NOT GLOB '*[^0-9]*'
    AND amount_including_vat_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT invoice_date_a_calendar_day CHECK (date(date) IS date),
  CONSTRAINT invoice_file_kind_known CHECK (file_kind IN ('pdf', 'jpeg', 'png', 'heic', 'webp')),
  CONSTRAINT invoice_file_name_one_line CHECK (
    length(file_name) BETWEEN 1 AND 255
    AND instr(file_name, char(10)) = 0
    AND instr(file_name, char(13)) = 0
  ),
  CONSTRAINT invoice_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT invoice_recorded_in_a_uuid CHECK (
    length(recorded_in) = 36
    AND substr(recorded_in, 9, 1) = '-'
    AND substr(recorded_in, 14, 1) = '-'
    AND substr(recorded_in, 19, 1) = '-'
    AND substr(recorded_in, 24, 1) = '-'
    AND replace(recorded_in, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT invoice_state_whole CHECK (
    (
      state = 'to_read'
      AND (
        failure IS NULL
        OR failure IN (
          'key_missing', 'key_refused', 'no_credit', 'provider_unreachable', 'provider_busy',
          'file_unreadable', 'not_an_invoice'
        )
      )
      AND recorded_in IS NULL AND recorded_at IS NULL
    )
    OR (state = 'to_review' AND failure IS NULL AND recorded_in IS NULL AND recorded_at IS NULL)
    OR (
      state = 'recorded' AND failure IS NULL AND recorded_in IS NOT NULL
      AND recorded_at IS NOT NULL
    )
  ),
  CONSTRAINT invoice_supplier_id_a_uuid CHECK (
    length(supplier_id) = 36
    AND substr(supplier_id, 9, 1) = '-'
    AND substr(supplier_id, 14, 1) = '-'
    AND substr(supplier_id, 19, 1) = '-'
    AND substr(supplier_id, 24, 1) = '-'
    AND replace(supplier_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT invoice_texts_one_line CHECK (
    length(supplier_written) BETWEEN 1 AND 200
    AND instr(supplier_written, char(10)) = 0
    AND instr(supplier_written, char(13)) = 0
    AND length(supplier_proposed) BETWEEN 1 AND 200
    AND instr(supplier_proposed, char(10)) = 0
    AND instr(supplier_proposed, char(13)) = 0
    AND length(number) BETWEEN 1 AND 200
    AND instr(number, char(10)) = 0
    AND instr(number, char(13)) = 0
  ),
  CONSTRAINT invoice_vat_a_ratio CHECK (
    (vat_numerator IS NULL) = (vat_denominator IS NULL)
    AND length(ltrim(vat_numerator, '-')) BETWEEN 1 AND 40
    AND length(vat_numerator) - length(ltrim(vat_numerator, '-')) <= 1
    AND ltrim(vat_numerator, '-') NOT GLOB '*[^0-9]*'
    AND length(vat_denominator) BETWEEN 1 AND 40
    AND vat_denominator NOT GLOB '*[^0-9]*'
    AND vat_denominator GLOB '*[1-9]*'
  )
) STRICT;

-- One invoice of a number recorded for a supplier.
CREATE UNIQUE INDEX invoice_recorded_once_per_number ON invoice (supplier_id, number)
  WHERE state = 'recorded';

-- The invoices recorded between two days, which the real spending reads (CPT-29.5).
CREATE INDEX invoice_recorded_by_date ON invoice (date) WHERE state = 'recorded';

-- The file of an invoice, byte for byte, under the identifier of its invoice and the name it was
-- given under: a PDF or a photo of 30 MB at most. In a table of its own, so that an invoice and the
-- list of the invoices are read without it; read only when it is asked.
CREATE TABLE invoice_file (
  id TEXT PRIMARY KEY NOT NULL CONSTRAINT invoice_file_of_an_invoice REFERENCES invoice (id),
  name TEXT NOT NULL,
  bytes BLOB NOT NULL,
  CONSTRAINT invoice_file_bytes_not_empty CHECK (length(bytes) BETWEEN 1 AND 31457280),
  CONSTRAINT invoice_file_name_one_line CHECK (
    length(name) BETWEEN 1 AND 255
    AND instr(name, char(10)) = 0
    AND instr(name, char(13)) = 0
  )
) STRICT;

-- The readings by AI an invoice took, by the identifier of their row of `ai_reading`, in the order
-- they were taken (`position`, from 0): the cost of each is read from its row, never written
-- twice. A reading belongs to one invoice.
CREATE TABLE invoice_reading (
  id TEXT PRIMARY KEY NOT NULL CONSTRAINT invoice_reading_a_reading REFERENCES ai_reading (id),
  invoice_id TEXT NOT NULL CONSTRAINT invoice_reading_of_an_invoice REFERENCES invoice (id),
  position INTEGER NOT NULL,
  CONSTRAINT invoice_reading_one_per_place UNIQUE (invoice_id, position),
  CONSTRAINT invoice_reading_position_not_below_zero CHECK (position >= 0)
) STRICT;

-- The lines of an invoice, in the order it prints them (`position`, from 0): the label as printed,
-- the count of packs, the pack as printed, the unit price and the amount excluding VAT, the rate of
-- VAT in percent, the article the reading proposed by its name, and what the line is linked to
-- (`link`): nothing yet (`to_link`); an offer and how (`offer`, `linked_by`); an article without an
-- offer of the supplier with the pack of the offer it gains (`article`, `link_pack_*`); an article
-- to create with its name, its type, its unit and the pack of its first offer (`to_create`); or
-- left and why (`left`, `left_by`).
CREATE TABLE invoice_line (
  id TEXT PRIMARY KEY NOT NULL,
  invoice_id TEXT NOT NULL CONSTRAINT invoice_line_of_an_invoice REFERENCES invoice (id),
  position INTEGER NOT NULL,
  label TEXT NOT NULL,
  quantity_numerator TEXT,
  quantity_denominator TEXT,
  pack_name TEXT,
  unit_price_numerator TEXT,
  unit_price_denominator TEXT,
  amount_numerator TEXT,
  amount_denominator TEXT,
  vat_rate_numerator TEXT,
  vat_rate_denominator TEXT,
  article_proposed TEXT,
  link TEXT NOT NULL,
  linked_by TEXT,
  left_by TEXT,
  offer_id TEXT,
  article_id TEXT,
  article_name TEXT,
  article_type TEXT,
  article_unit TEXT,
  link_pack_size_numerator TEXT,
  link_pack_size_denominator TEXT,
  link_pack_size_unit TEXT,
  link_pack_name TEXT,
  CONSTRAINT invoice_line_one_per_place UNIQUE (invoice_id, position),
  CONSTRAINT invoice_line_amount_a_ratio CHECK (
    (amount_numerator IS NULL) = (amount_denominator IS NULL)
    AND length(ltrim(amount_numerator, '-')) BETWEEN 1 AND 40
    AND length(amount_numerator) - length(ltrim(amount_numerator, '-')) <= 1
    AND ltrim(amount_numerator, '-') NOT GLOB '*[^0-9]*'
    AND length(amount_denominator) BETWEEN 1 AND 40
    AND amount_denominator NOT GLOB '*[^0-9]*'
    AND amount_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT invoice_line_article_id_a_uuid CHECK (
    length(article_id) = 36
    AND substr(article_id, 9, 1) = '-'
    AND substr(article_id, 14, 1) = '-'
    AND substr(article_id, 19, 1) = '-'
    AND substr(article_id, 24, 1) = '-'
    AND replace(article_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT invoice_line_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT invoice_line_link_pack_size_above_zero CHECK (
    length(link_pack_size_numerator) BETWEEN 1 AND 40
    AND link_pack_size_numerator NOT GLOB '*[^0-9]*'
    AND link_pack_size_numerator GLOB '*[1-9]*'
    AND length(link_pack_size_denominator) BETWEEN 1 AND 40
    AND link_pack_size_denominator NOT GLOB '*[^0-9]*'
    AND link_pack_size_denominator GLOB '*[1-9]*'
    AND link_pack_size_unit IN ('gram', 'kilogram', 'millilitre', 'litre', 'piece')
  ),
  CONSTRAINT invoice_line_link_pack_whole CHECK (
    (link_pack_size_numerator IS NULL) = (link_pack_size_denominator IS NULL)
    AND (link_pack_size_numerator IS NULL) = (link_pack_size_unit IS NULL)
  ),
  CONSTRAINT invoice_line_link_whole CHECK (
    (
      link = 'to_link'
      AND linked_by IS NULL AND left_by IS NULL AND offer_id IS NULL AND article_id IS NULL
      AND article_name IS NULL AND article_type IS NULL AND article_unit IS NULL
      AND link_pack_size_numerator IS NULL AND link_pack_name IS NULL
    )
    OR (
      link = 'offer'
      AND linked_by IN ('label', 'article_proposed', 'person') AND offer_id IS NOT NULL
      AND left_by IS NULL AND article_id IS NULL
      AND article_name IS NULL AND article_type IS NULL AND article_unit IS NULL
      AND link_pack_size_numerator IS NULL AND link_pack_name IS NULL
    )
    OR (
      link = 'article'
      AND article_id IS NOT NULL AND link_pack_size_numerator IS NOT NULL
      AND linked_by IS NULL AND left_by IS NULL AND offer_id IS NULL
      AND article_name IS NULL AND article_type IS NULL AND article_unit IS NULL
    )
    OR (
      link = 'to_create'
      AND article_name IS NOT NULL
      AND article_type IN ('ingredient', 'packaging', 'resold_as_it_is')
      AND article_unit IN ('gram', 'kilogram', 'millilitre', 'litre', 'piece')
      AND link_pack_size_numerator IS NOT NULL
      AND linked_by IS NULL AND left_by IS NULL AND offer_id IS NULL AND article_id IS NULL
    )
    OR (
      link = 'left'
      AND left_by IN ('label', 'discount', 'person')
      AND linked_by IS NULL AND offer_id IS NULL AND article_id IS NULL
      AND article_name IS NULL AND article_type IS NULL AND article_unit IS NULL
      AND link_pack_size_numerator IS NULL AND link_pack_name IS NULL
    )
  ),
  CONSTRAINT invoice_line_offer_id_a_uuid CHECK (
    length(offer_id) = 36
    AND substr(offer_id, 9, 1) = '-'
    AND substr(offer_id, 14, 1) = '-'
    AND substr(offer_id, 19, 1) = '-'
    AND substr(offer_id, 24, 1) = '-'
    AND replace(offer_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT invoice_line_position_not_below_zero CHECK (position >= 0),
  CONSTRAINT invoice_line_quantity_a_ratio CHECK (
    (quantity_numerator IS NULL) = (quantity_denominator IS NULL)
    AND length(ltrim(quantity_numerator, '-')) BETWEEN 1 AND 40
    AND length(quantity_numerator) - length(ltrim(quantity_numerator, '-')) <= 1
    AND ltrim(quantity_numerator, '-') NOT GLOB '*[^0-9]*'
    AND length(quantity_denominator) BETWEEN 1 AND 40
    AND quantity_denominator NOT GLOB '*[^0-9]*'
    AND quantity_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT invoice_line_texts_one_line CHECK (
    length(label) <= 200
    AND instr(label, char(10)) = 0
    AND instr(label, char(13)) = 0
    AND length(pack_name) BETWEEN 1 AND 200
    AND instr(pack_name, char(10)) = 0
    AND instr(pack_name, char(13)) = 0
    AND length(article_proposed) BETWEEN 1 AND 200
    AND instr(article_proposed, char(10)) = 0
    AND instr(article_proposed, char(13)) = 0
    AND length(article_name) BETWEEN 1 AND 200
    AND instr(article_name, char(10)) = 0
    AND instr(article_name, char(13)) = 0
    AND length(link_pack_name) BETWEEN 1 AND 200
    AND instr(link_pack_name, char(10)) = 0
    AND instr(link_pack_name, char(13)) = 0
  ),
  CONSTRAINT invoice_line_unit_price_a_ratio CHECK (
    (unit_price_numerator IS NULL) = (unit_price_denominator IS NULL)
    AND length(ltrim(unit_price_numerator, '-')) BETWEEN 1 AND 40
    AND length(unit_price_numerator) - length(ltrim(unit_price_numerator, '-')) <= 1
    AND ltrim(unit_price_numerator, '-') NOT GLOB '*[^0-9]*'
    AND length(unit_price_denominator) BETWEEN 1 AND 40
    AND unit_price_denominator NOT GLOB '*[^0-9]*'
    AND unit_price_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT invoice_line_vat_rate_a_ratio CHECK (
    (vat_rate_numerator IS NULL) = (vat_rate_denominator IS NULL)
    AND length(vat_rate_numerator) BETWEEN 1 AND 40
    AND vat_rate_numerator NOT GLOB '*[^0-9]*'
    AND length(vat_rate_denominator) BETWEEN 1 AND 40
    AND vat_rate_denominator NOT GLOB '*[^0-9]*'
    AND vat_rate_denominator GLOB '*[1-9]*'
  )
) STRICT;

-- The labels confirmed of each supplier by the invoices recorded (CPT-29.3, CPT-29.4): the label as
-- printed, compared character for character, and the offer its line was linked to, none for a line
-- left. A supplier has one per label, the latest recording replacing what it links under the same
-- identifier. Journaled with the recording that writes it (object kind `invoice-label`).
CREATE TABLE invoice_label (
  id TEXT PRIMARY KEY NOT NULL,
  supplier_id TEXT NOT NULL,
  label TEXT NOT NULL,
  offer_id TEXT,
  CONSTRAINT invoice_label_one_per_supplier_and_label UNIQUE (supplier_id, label),
  CONSTRAINT invoice_label_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT invoice_label_label_one_line CHECK (
    length(label) BETWEEN 1 AND 200
    AND instr(label, char(10)) = 0
    AND instr(label, char(13)) = 0
  ),
  CONSTRAINT invoice_label_offer_id_a_uuid CHECK (
    length(offer_id) = 36
    AND substr(offer_id, 9, 1) = '-'
    AND substr(offer_id, 14, 1) = '-'
    AND substr(offer_id, 19, 1) = '-'
    AND substr(offer_id, 24, 1) = '-'
    AND replace(offer_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT invoice_label_supplier_id_a_uuid CHECK (
    length(supplier_id) = 36
    AND substr(supplier_id, 9, 1) = '-'
    AND substr(supplier_id, 14, 1) = '-'
    AND substr(supplier_id, 19, 1) = '-'
    AND substr(supplier_id, 24, 1) = '-'
    AND replace(supplier_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  )
) STRICT;

-- The source of a purchase price (CPT-29.4): the invoice whose recording wrote or corrected it, none
-- for a price typed by hand and for every price kept before this column. A recorded invoice is
-- never deleted, only undone, and the undo gives each price it touched back its source.
ALTER TABLE purchase_price ADD COLUMN invoice_id TEXT
  CONSTRAINT purchase_price_invoice_known REFERENCES invoice (id);

-- The prices of an invoice, which a deletion of an invoice looks up.
CREATE INDEX purchase_price_by_invoice ON purchase_price (invoice_id);
