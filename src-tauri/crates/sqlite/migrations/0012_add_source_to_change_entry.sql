-- Where the write of an entry started, beside its actor (CPT-24.5): a word of a closed list, `photo`
-- for a write that started as a draft read from a photo, null for every other write and for every
-- entry written before this column. The list is checked here as the application reads it, so that a
-- row outside it is refused rather than read as corrupted later.
ALTER TABLE change_entry ADD COLUMN source TEXT
  CONSTRAINT change_entry_source_known CHECK (source IS NULL OR source IN ('photo'));
