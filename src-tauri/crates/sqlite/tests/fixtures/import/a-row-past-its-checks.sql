-- An example of an export written past the application: an article of a type the table refuses,
-- written with the CHECK constraints ignored.
PRAGMA ignore_check_constraints = ON;
UPDATE article SET type = 'example_unknown' WHERE name = 'Miel exemple';
