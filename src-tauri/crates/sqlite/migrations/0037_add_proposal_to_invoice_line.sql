-- What the reading by AI proposes to create of a line of an invoice (CPT-2 of the acceptance of
-- 0.3.0-rc.1; decisions.md, "The article a line proposes"), each value read alone by the core,
-- none where it gave none: whether the line is an article, a charge or a discount
-- (`proposed_kind`); of an article, its name, its type, the unit it is dosed in, the size of one
-- pack with its unit, the container of that pack and the reference of the supplier. A line kept
-- before this column, or read by a reading that proposed nothing, has none. And the note of the
-- offer a line to create gives its article (`link_note`), `Réf. 12345`, which the table `offer`
-- keeps as one line of 120 characters at most.
--
-- A text is one line, never empty: a name or a reference of 200 characters at most as the other
-- texts of a line, a container of 60 as the name of a pack. A size is above zero, kept as the
-- table keeps the size of a pack. Each kept as nullable columns of its own, so that the rows kept
-- before stay as they are.
ALTER TABLE invoice_line ADD COLUMN proposed_kind TEXT
  CONSTRAINT invoice_line_proposed_kind_known CHECK (
    proposed_kind IN ('article', 'charge', 'discount')
  );
ALTER TABLE invoice_line ADD COLUMN proposed_name TEXT
  CONSTRAINT invoice_line_proposed_name_one_line CHECK (
    length(proposed_name) BETWEEN 1 AND 200
    AND instr(proposed_name, char(10)) = 0
    AND instr(proposed_name, char(13)) = 0
  );
ALTER TABLE invoice_line ADD COLUMN proposed_type TEXT
  CONSTRAINT invoice_line_proposed_type_known CHECK (
    proposed_type IN ('ingredient', 'packaging', 'resold_as_it_is')
  );
ALTER TABLE invoice_line ADD COLUMN proposed_unit TEXT
  CONSTRAINT invoice_line_proposed_unit_known CHECK (proposed_unit IN ('gram', 'piece', 'litre'));
ALTER TABLE invoice_line ADD COLUMN proposed_pack_size_numerator TEXT
  CONSTRAINT invoice_line_proposed_pack_size_numerator_above_zero CHECK (
    length(proposed_pack_size_numerator) BETWEEN 1 AND 40
    AND proposed_pack_size_numerator NOT GLOB '*[^0-9]*'
    AND proposed_pack_size_numerator GLOB '*[1-9]*'
  );
ALTER TABLE invoice_line ADD COLUMN proposed_pack_size_denominator TEXT
  CONSTRAINT invoice_line_proposed_pack_size_denominator_above_zero CHECK (
    length(proposed_pack_size_denominator) BETWEEN 1 AND 40
    AND proposed_pack_size_denominator NOT GLOB '*[^0-9]*'
    AND proposed_pack_size_denominator GLOB '*[1-9]*'
  );
ALTER TABLE invoice_line ADD COLUMN proposed_pack_size_unit TEXT
  CONSTRAINT invoice_line_proposed_pack_size_unit_known CHECK (
    proposed_pack_size_unit IN ('gram', 'kilogram', 'millilitre', 'litre', 'piece')
  );
ALTER TABLE invoice_line ADD COLUMN proposed_pack_name TEXT
  CONSTRAINT invoice_line_proposed_pack_name_one_line CHECK (
    length(proposed_pack_name) BETWEEN 1 AND 60
    AND instr(proposed_pack_name, char(10)) = 0
    AND instr(proposed_pack_name, char(13)) = 0
  );
ALTER TABLE invoice_line ADD COLUMN proposed_reference TEXT
  CONSTRAINT invoice_line_proposed_reference_one_line CHECK (
    length(proposed_reference) BETWEEN 1 AND 200
    AND instr(proposed_reference, char(10)) = 0
    AND instr(proposed_reference, char(13)) = 0
  );
ALTER TABLE invoice_line ADD COLUMN link_note TEXT
  CONSTRAINT invoice_line_link_note_one_line CHECK (
    length(link_note) BETWEEN 1 AND 120
    AND instr(link_note, char(10)) = 0
    AND instr(link_note, char(13)) = 0
  );
