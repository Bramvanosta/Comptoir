-- An example of a hostile export: its table `export` replaced by a virtual table, whose module
-- answers `SELECT format FROM export` even with `trusted_schema` off.
DROP TABLE export;
CREATE VIRTUAL TABLE export USING rtree(format, low, high);
INSERT INTO export (format, low, high) VALUES (1, 0, 1);
