-- The icon of an article (CPT-25.7): the key of an icon of the catalogue of `packages/icons`,
-- which the application checks against the catalogue it was built with, as it does a type or a
-- unit. Null only for an article kept before this column: the lexicon that suggests an icon from a
-- name is the application's, not SQL's, so the application gives each such article the icon its
-- name suggests, or its type's, as it opens the database after its migrations and as it imports an
-- export (`purchasing::articles::give_each_article_its_icon`).
ALTER TABLE article ADD COLUMN icon TEXT;
