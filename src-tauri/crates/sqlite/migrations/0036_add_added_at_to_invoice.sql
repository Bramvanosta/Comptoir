-- When the file of an invoice came to the station (CPT-29.13): a file not read yet is shown by the
-- day it came, "Photo du 2 déc.". A time as the tables keep it, RFC 3339 in UTC with nine digits.
-- The default only gives the rows kept before this column a value the check accepts; they are then
-- given the time their identifier was made, a UUIDv7 holding it in its first 48 bits as the
-- milliseconds since 1970, else the time of their recording, else the time of this migration. An
-- invoice added since is always written with its time.
ALTER TABLE invoice ADD COLUMN added_at TEXT NOT NULL DEFAULT '1970-01-01T00:00:00.000000000Z'
  CONSTRAINT invoice_added_at_a_time CHECK (
    added_at GLOB
      '[0-9][0-9][0-9][0-9]-[0-1][0-9]-[0-3][0-9]T[0-2][0-9]:[0-5][0-9]:[0-6][0-9].[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]Z'
    AND julianday(added_at) IS NOT NULL
  );

-- The milliseconds of a UUIDv7 read from its first twelve hexadecimal digits, twice: once for
-- the second, once for the millisecond.
UPDATE invoice SET added_at = CASE
  WHEN substr(id, 15, 1) = '7' THEN
    strftime('%Y-%m-%dT%H:%M:%S', (
      (instr('0123456789abcdef', substr(id, 1, 1)) - 1) * 17592186044416
      + (instr('0123456789abcdef', substr(id, 2, 1)) - 1) * 1099511627776
      + (instr('0123456789abcdef', substr(id, 3, 1)) - 1) * 68719476736
      + (instr('0123456789abcdef', substr(id, 4, 1)) - 1) * 4294967296
      + (instr('0123456789abcdef', substr(id, 5, 1)) - 1) * 268435456
      + (instr('0123456789abcdef', substr(id, 6, 1)) - 1) * 16777216
      + (instr('0123456789abcdef', substr(id, 7, 1)) - 1) * 1048576
      + (instr('0123456789abcdef', substr(id, 8, 1)) - 1) * 65536
      + (instr('0123456789abcdef', substr(id, 10, 1)) - 1) * 4096
      + (instr('0123456789abcdef', substr(id, 11, 1)) - 1) * 256
      + (instr('0123456789abcdef', substr(id, 12, 1)) - 1) * 16
      + (instr('0123456789abcdef', substr(id, 13, 1)) - 1) * 1
    ) / 1000, 'unixepoch')
    || '.' || printf('%03d', (
      (instr('0123456789abcdef', substr(id, 1, 1)) - 1) * 17592186044416
      + (instr('0123456789abcdef', substr(id, 2, 1)) - 1) * 1099511627776
      + (instr('0123456789abcdef', substr(id, 3, 1)) - 1) * 68719476736
      + (instr('0123456789abcdef', substr(id, 4, 1)) - 1) * 4294967296
      + (instr('0123456789abcdef', substr(id, 5, 1)) - 1) * 268435456
      + (instr('0123456789abcdef', substr(id, 6, 1)) - 1) * 16777216
      + (instr('0123456789abcdef', substr(id, 7, 1)) - 1) * 1048576
      + (instr('0123456789abcdef', substr(id, 8, 1)) - 1) * 65536
      + (instr('0123456789abcdef', substr(id, 10, 1)) - 1) * 4096
      + (instr('0123456789abcdef', substr(id, 11, 1)) - 1) * 256
      + (instr('0123456789abcdef', substr(id, 12, 1)) - 1) * 16
      + (instr('0123456789abcdef', substr(id, 13, 1)) - 1) * 1
    ) % 1000) || '000000Z'
  WHEN recorded_at IS NOT NULL THEN recorded_at
  ELSE strftime('%Y-%m-%dT%H:%M:%S', 'now') || '.' || substr(strftime('%f', 'now'), 4, 3)
    || '000000Z'
END;
