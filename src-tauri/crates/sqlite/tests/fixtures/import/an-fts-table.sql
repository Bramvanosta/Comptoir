-- An example of a hostile export: a virtual table of full-text search, with the tables its module
-- keeps.
CREATE VIRTUAL TABLE example_search USING fts5(name);
INSERT INTO example_search (name) VALUES ('Farine exemple');
