-- An example of a hostile export: a trigger on the table of the migrations, which would run when
-- the copy is brought to the current schema.
CREATE TRIGGER example_on_migrating AFTER INSERT ON _sqlx_migrations
BEGIN
  DELETE FROM article;
END;
