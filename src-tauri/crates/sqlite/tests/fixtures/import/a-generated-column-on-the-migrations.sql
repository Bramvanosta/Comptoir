-- An example of a hostile export: a generated column on the table of the migrations, whose
-- expression runs as soon as a row of it is read.
ALTER TABLE _sqlx_migrations ADD COLUMN example_note TEXT AS (printf('%s', description));
