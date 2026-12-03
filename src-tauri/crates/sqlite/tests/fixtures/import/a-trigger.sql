-- An example of a hostile export: a trigger that would empty the suppliers at the first article
-- inserted.
CREATE TRIGGER example_suppliers_emptied AFTER INSERT ON article
BEGIN
  DELETE FROM supplier;
END;
