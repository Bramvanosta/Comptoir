-- An example, fictional from end to end: an export of a pastry shop written at the eighth
-- migration, the first schema of M1 (articles, a supplier, offers and their prices, two recipes,
-- one nesting the other, and the entries of the change journal, before categories and steps
-- existed). Made once by `sqlite3 <file> .dump` and kept as text; `tests/import_older_schema.rs`
-- builds the file from it. Never regenerate it: it stands for a file written in the past.
PRAGMA foreign_keys=OFF;
BEGIN TRANSACTION;
CREATE TABLE _sqlx_migrations (
    version BIGINT PRIMARY KEY,
    description TEXT NOT NULL,
    installed_on TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    success BOOLEAN NOT NULL,
    checksum BLOB NOT NULL,
    execution_time BIGINT NOT NULL
);
INSERT INTO _sqlx_migrations VALUES(1,'create change entry','2026-12-03 00:19:09',1,X'6fdb1ef237427a3706ada16471aadb884b03d0d3df2ae74bd1aa479b38d7c723c23feb80053637d612a760fadb1bc640',1304625);
INSERT INTO _sqlx_migrations VALUES(2,'create station','2026-12-03 00:19:09',1,X'd2d499160ac5dd40d232babab57220bbcccca4bed0cba07450f814b2743d21b2f3c587c2fe4223a1cbe2912c8f04707f',767250);
INSERT INTO _sqlx_migrations VALUES(3,'create article','2026-12-03 00:19:09',1,X'32206359ccabf02a6670846ddca3a69d261f8694d299fd7174ccf37b68f3cca66134ebd1ddab9ea7ff2fb91c536a5147',1160125);
INSERT INTO _sqlx_migrations VALUES(4,'create supplier','2026-12-03 00:19:09',1,X'5bf10e0b8d2891f66a3448aa7bfbf60b7284541fd955981a3ff0f868fc00fb1ecf5ec7f82beb3c2118db32ac1632b20d',1134708);
INSERT INTO _sqlx_migrations VALUES(5,'create offer','2026-12-03 00:19:09',1,X'478ac3f74488b35d34e26696ea98f6ddf77cf9511740f52af83a9a28ca0378234003397eca9526f2f20c22d75e481463',1696750);
INSERT INTO _sqlx_migrations VALUES(6,'create purchase price','2026-12-03 00:19:09',1,X'6bd293e94a8ae7f144e75ea9eab55693b85e6ea20786f24841c25c781181879901bff112971a114a453f30d80dd4c278',1275291);
INSERT INTO _sqlx_migrations VALUES(7,'create recipe','2026-12-03 00:19:09',1,X'f42724c81129e24935e4580a270ef1a10f6330875fe19a75a6801489b327116df143d1e7a69a6885ff26a671eeaeb67e',1107125);
INSERT INTO _sqlx_migrations VALUES(8,'create recipe component','2026-12-03 00:19:09',1,X'bcccfdd5e1e2153818676a6cf7aecd9e92da54863a3605170e99e3464f44dcfa2b8678d20816e66264c9b6423b4ecb6f',1443750);
CREATE TABLE change_entry (
  recording_number INTEGER PRIMARY KEY AUTOINCREMENT,
  id TEXT NOT NULL UNIQUE,
  happened_at TEXT NOT NULL,
  station_id TEXT NOT NULL,
  actor_kind TEXT NOT NULL,
  actor_name TEXT,
  object_kind TEXT NOT NULL,
  object_id TEXT NOT NULL,
  action TEXT NOT NULL,
  fields TEXT NOT NULL,
  CONSTRAINT change_entry_action_known CHECK (action IN ('created', 'changed', 'deleted')),
  CONSTRAINT change_entry_actor_whole CHECK (
    (actor_kind = 'person' AND actor_name IS NULL)
    OR (actor_kind IN ('assistant', 'system') AND actor_name IS NOT NULL)
  ),
  CONSTRAINT change_entry_fields_a_list CHECK (json_valid(fields) AND json_type(fields) = 'array')
) STRICT;
INSERT INTO change_entry VALUES(1,'00000000-0000-4000-8000-000000000002','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'supplier','00000000-0000-4000-8000-000000000001','created','[{"after":"Grossiste exemple","name":"name"},{"after":null,"name":"note"}]');
INSERT INTO change_entry VALUES(2,'00000000-0000-4000-8000-000000000004','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'article','00000000-0000-4000-8000-000000000003','created','[{"after":"Farine exemple","name":"name"},{"after":"ingredient","name":"type"},{"after":"gram","name":"unit"},{"after":null,"name":"pieceWeight"},{"after":null,"name":"litreWeight"}]');
INSERT INTO change_entry VALUES(3,'00000000-0000-4000-8000-000000000006','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'offer','00000000-0000-4000-8000-000000000005','created','[{"after":"00000000-0000-4000-8000-000000000003","name":"articleId"},{"after":"00000000-0000-4000-8000-000000000001","name":"supplierId"},{"after":{"unit":"kilogram","value":{"denominator":"1","numerator":"1"}},"name":"packSize"},{"after":null,"name":"packName"},{"after":true,"name":"isPreferred"}]');
INSERT INTO change_entry VALUES(4,'00000000-0000-4000-8000-000000000008','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'purchase-price','00000000-0000-4000-8000-000000000007','created','[{"after":"00000000-0000-4000-8000-000000000005","name":"offerId"},{"after":"2026-03-01","name":"date"},{"after":{"denominator":"5","numerator":"6"},"name":"amount"}]');
INSERT INTO change_entry VALUES(5,'00000000-0000-4000-8000-00000000000a','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'article','00000000-0000-4000-8000-000000000009','created','[{"after":"Beurre exemple","name":"name"},{"after":"ingredient","name":"type"},{"after":"gram","name":"unit"},{"after":null,"name":"pieceWeight"},{"after":null,"name":"litreWeight"}]');
INSERT INTO change_entry VALUES(6,'00000000-0000-4000-8000-00000000000c','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'offer','00000000-0000-4000-8000-00000000000b','created','[{"after":"00000000-0000-4000-8000-000000000009","name":"articleId"},{"after":"00000000-0000-4000-8000-000000000001","name":"supplierId"},{"after":{"unit":"kilogram","value":{"denominator":"1","numerator":"1"}},"name":"packSize"},{"after":null,"name":"packName"},{"after":true,"name":"isPreferred"}]');
INSERT INTO change_entry VALUES(7,'00000000-0000-4000-8000-00000000000e','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'purchase-price','00000000-0000-4000-8000-00000000000d','created','[{"after":"00000000-0000-4000-8000-00000000000b","name":"offerId"},{"after":"2026-03-01","name":"date"},{"after":{"denominator":"5","numerator":"49"},"name":"amount"}]');
INSERT INTO change_entry VALUES(8,'00000000-0000-4000-8000-000000000010','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'article','00000000-0000-4000-8000-00000000000f','created','[{"after":"Sucre exemple","name":"name"},{"after":"ingredient","name":"type"},{"after":"gram","name":"unit"},{"after":null,"name":"pieceWeight"},{"after":null,"name":"litreWeight"}]');
INSERT INTO change_entry VALUES(9,'00000000-0000-4000-8000-000000000012','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'offer','00000000-0000-4000-8000-000000000011','created','[{"after":"00000000-0000-4000-8000-00000000000f","name":"articleId"},{"after":"00000000-0000-4000-8000-000000000001","name":"supplierId"},{"after":{"unit":"kilogram","value":{"denominator":"1","numerator":"1"}},"name":"packSize"},{"after":null,"name":"packName"},{"after":true,"name":"isPreferred"}]');
INSERT INTO change_entry VALUES(10,'00000000-0000-4000-8000-000000000014','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'purchase-price','00000000-0000-4000-8000-000000000013','created','[{"after":"00000000-0000-4000-8000-000000000011","name":"offerId"},{"after":"2026-03-01","name":"date"},{"after":{"denominator":"2","numerator":"3"},"name":"amount"}]');
INSERT INTO change_entry VALUES(11,'00000000-0000-4000-8000-000000000016','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'recipe','00000000-0000-4000-8000-000000000015','created','[{"after":"Pâte exemple","name":"name"},{"after":{"unit":"kilogram","value":{"denominator":"1","numerator":"1"}},"name":"yield"},{"after":null,"name":"yieldNoun"}]');
INSERT INTO change_entry VALUES(12,'00000000-0000-4000-8000-000000000018','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'recipe-component','00000000-0000-4000-8000-000000000017','created','[{"after":"00000000-0000-4000-8000-000000000015","name":"recipeId"},{"after":"00000000-0000-4000-8000-000000000003","name":"articleId"},{"after":null,"name":"nestedRecipeId"},{"after":{"unit":"gram","value":{"denominator":"1","numerator":"600"}},"name":"quantity"},{"after":null,"name":"note"},{"after":null,"name":"loss"},{"after":1,"name":"position"}]');
INSERT INTO change_entry VALUES(13,'00000000-0000-4000-8000-00000000001a','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'recipe-component','00000000-0000-4000-8000-000000000019','created','[{"after":"00000000-0000-4000-8000-000000000015","name":"recipeId"},{"after":"00000000-0000-4000-8000-000000000009","name":"articleId"},{"after":null,"name":"nestedRecipeId"},{"after":{"unit":"gram","value":{"denominator":"1","numerator":"400"}},"name":"quantity"},{"after":null,"name":"note"},{"after":null,"name":"loss"},{"after":2,"name":"position"}]');
INSERT INTO change_entry VALUES(14,'00000000-0000-4000-8000-00000000001c','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'recipe','00000000-0000-4000-8000-00000000001b','created','[{"after":"Tarte exemple","name":"name"},{"after":{"unit":"piece","value":{"denominator":"1","numerator":"8"}},"name":"yield"},{"after":"parts","name":"yieldNoun"}]');
INSERT INTO change_entry VALUES(15,'00000000-0000-4000-8000-00000000001e','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'recipe-component','00000000-0000-4000-8000-00000000001d','created','[{"after":"00000000-0000-4000-8000-00000000001b","name":"recipeId"},{"after":null,"name":"articleId"},{"after":"00000000-0000-4000-8000-000000000015","name":"nestedRecipeId"},{"after":{"unit":"gram","value":{"denominator":"1","numerator":"500"}},"name":"quantity"},{"after":null,"name":"note"},{"after":null,"name":"loss"},{"after":1,"name":"position"}]');
INSERT INTO change_entry VALUES(16,'00000000-0000-4000-8000-000000000020','2026-03-02T08:30:00.000000000Z','01930000-0000-7000-8000-000000002290','person',NULL,'recipe-component','00000000-0000-4000-8000-00000000001f','created','[{"after":"00000000-0000-4000-8000-00000000001b","name":"recipeId"},{"after":"00000000-0000-4000-8000-00000000000f","name":"articleId"},{"after":null,"name":"nestedRecipeId"},{"after":{"unit":"gram","value":{"denominator":"1","numerator":"100"}},"name":"quantity"},{"after":null,"name":"note"},{"after":null,"name":"loss"},{"after":2,"name":"position"}]');
CREATE TABLE station (
  only_row INTEGER PRIMARY KEY CHECK (only_row = 1),
  id TEXT NOT NULL
) STRICT;
INSERT INTO station VALUES(1,'01930000-0000-7000-8000-000000002290');
CREATE TABLE article (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT article_folded_name_unique UNIQUE,
  type TEXT NOT NULL,
  unit TEXT NOT NULL,
  piece_weight_numerator TEXT,
  piece_weight_denominator TEXT,
  piece_weight_unit TEXT,
  litre_weight_numerator TEXT,
  litre_weight_denominator TEXT,
  litre_weight_unit TEXT,
  CONSTRAINT article_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT article_type_known CHECK (type IN ('ingredient', 'packaging', 'resold_as_it_is')),
  CONSTRAINT article_unit_known CHECK (
    unit IN ('gram', 'kilogram', 'millilitre', 'litre', 'piece')
  ),
  CONSTRAINT article_piece_weight_whole CHECK (
    (piece_weight_numerator IS NULL) = (piece_weight_denominator IS NULL)
    AND (piece_weight_numerator IS NULL) = (piece_weight_unit IS NULL)
  ),
  CONSTRAINT article_piece_weight_denominator_above_zero CHECK (
    length(piece_weight_denominator) BETWEEN 1 AND 40
    AND piece_weight_denominator NOT GLOB '*[^0-9]*'
    AND piece_weight_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_piece_weight_above_zero CHECK (
    length(piece_weight_numerator) BETWEEN 1 AND 40
    AND piece_weight_numerator NOT GLOB '*[^0-9]*'
    AND piece_weight_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_piece_weight_unit_of_mass CHECK (piece_weight_unit IN ('gram', 'kilogram')),
  CONSTRAINT article_litre_weight_whole CHECK (
    (litre_weight_numerator IS NULL) = (litre_weight_denominator IS NULL)
    AND (litre_weight_numerator IS NULL) = (litre_weight_unit IS NULL)
  ),
  CONSTRAINT article_litre_weight_denominator_above_zero CHECK (
    length(litre_weight_denominator) BETWEEN 1 AND 40
    AND litre_weight_denominator NOT GLOB '*[^0-9]*'
    AND litre_weight_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_litre_weight_above_zero CHECK (
    length(litre_weight_numerator) BETWEEN 1 AND 40
    AND litre_weight_numerator NOT GLOB '*[^0-9]*'
    AND litre_weight_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT article_litre_weight_unit_of_mass CHECK (litre_weight_unit IN ('gram', 'kilogram'))
) STRICT;
INSERT INTO article VALUES('00000000-0000-4000-8000-000000000003','Farine exemple','farine exemple','ingredient','gram',NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO article VALUES('00000000-0000-4000-8000-000000000009','Beurre exemple','beurre exemple','ingredient','gram',NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO article VALUES('00000000-0000-4000-8000-00000000000f','Sucre exemple','sucre exemple','ingredient','gram',NULL,NULL,NULL,NULL,NULL,NULL);
CREATE TABLE supplier (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT supplier_folded_name_unique UNIQUE,
  note TEXT,
  CONSTRAINT supplier_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT supplier_note_not_empty CHECK (note <> '')
) STRICT;
INSERT INTO supplier VALUES('00000000-0000-4000-8000-000000000001','Grossiste exemple','grossiste exemple',NULL);
CREATE TABLE offer (
  id TEXT PRIMARY KEY NOT NULL,
  article_id TEXT NOT NULL CONSTRAINT offer_article_known REFERENCES article (id),
  supplier_id TEXT NOT NULL CONSTRAINT offer_supplier_known REFERENCES supplier (id),
  pack_size_numerator TEXT NOT NULL,
  pack_size_denominator TEXT NOT NULL,
  pack_size_unit TEXT NOT NULL,
  pack_name TEXT,
  is_preferred INTEGER NOT NULL,
  CONSTRAINT offer_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT offer_article_id_a_uuid CHECK (
    length(article_id) = 36
    AND substr(article_id, 9, 1) = '-'
    AND substr(article_id, 14, 1) = '-'
    AND substr(article_id, 19, 1) = '-'
    AND substr(article_id, 24, 1) = '-'
    AND replace(article_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT offer_supplier_id_a_uuid CHECK (
    length(supplier_id) = 36
    AND substr(supplier_id, 9, 1) = '-'
    AND substr(supplier_id, 14, 1) = '-'
    AND substr(supplier_id, 19, 1) = '-'
    AND substr(supplier_id, 24, 1) = '-'
    AND replace(supplier_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT offer_pack_size_denominator_above_zero CHECK (
    length(pack_size_denominator) BETWEEN 1 AND 40
    AND pack_size_denominator NOT GLOB '*[^0-9]*'
    AND pack_size_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT offer_pack_size_above_zero CHECK (
    length(pack_size_numerator) BETWEEN 1 AND 40
    AND pack_size_numerator NOT GLOB '*[^0-9]*'
    AND pack_size_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT offer_pack_size_unit_known CHECK (
    pack_size_unit IN ('gram', 'kilogram', 'millilitre', 'litre', 'piece')
  ),
  CONSTRAINT offer_pack_name_not_empty CHECK (pack_name <> ''),
  CONSTRAINT offer_is_preferred_a_boolean CHECK (is_preferred IN (0, 1))
) STRICT;
INSERT INTO offer VALUES('00000000-0000-4000-8000-000000000005','00000000-0000-4000-8000-000000000003','00000000-0000-4000-8000-000000000001','1','1','kilogram',NULL,1);
INSERT INTO offer VALUES('00000000-0000-4000-8000-00000000000b','00000000-0000-4000-8000-000000000009','00000000-0000-4000-8000-000000000001','1','1','kilogram',NULL,1);
INSERT INTO offer VALUES('00000000-0000-4000-8000-000000000011','00000000-0000-4000-8000-00000000000f','00000000-0000-4000-8000-000000000001','1','1','kilogram',NULL,1);
CREATE TABLE purchase_price (
  id TEXT PRIMARY KEY NOT NULL,
  offer_id TEXT NOT NULL CONSTRAINT purchase_price_offer_known REFERENCES offer (id),
  date TEXT NOT NULL,
  amount_numerator TEXT NOT NULL,
  amount_denominator TEXT NOT NULL,
  CONSTRAINT purchase_price_one_per_offer_and_date UNIQUE (offer_id, date),
  CONSTRAINT purchase_price_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT purchase_price_offer_id_a_uuid CHECK (
    length(offer_id) = 36
    AND substr(offer_id, 9, 1) = '-'
    AND substr(offer_id, 14, 1) = '-'
    AND substr(offer_id, 19, 1) = '-'
    AND substr(offer_id, 24, 1) = '-'
    AND replace(offer_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT purchase_price_date_a_calendar_day CHECK (date(date) IS date),
  CONSTRAINT purchase_price_date_not_before_2000 CHECK (date >= '2000-01-01'),
  CONSTRAINT purchase_price_amount_denominator_above_zero CHECK (
    length(amount_denominator) BETWEEN 1 AND 40
    AND amount_denominator NOT GLOB '*[^0-9]*'
    AND amount_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT purchase_price_amount_not_below_zero CHECK (
    length(amount_numerator) BETWEEN 1 AND 40
    AND amount_numerator NOT GLOB '*[^0-9]*'
  )
) STRICT;
INSERT INTO purchase_price VALUES('00000000-0000-4000-8000-000000000007','00000000-0000-4000-8000-000000000005','2026-03-01','6','5');
INSERT INTO purchase_price VALUES('00000000-0000-4000-8000-00000000000d','00000000-0000-4000-8000-00000000000b','2026-03-01','49','5');
INSERT INTO purchase_price VALUES('00000000-0000-4000-8000-000000000013','00000000-0000-4000-8000-000000000011','2026-03-01','3','2');
CREATE TABLE recipe (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT recipe_folded_name_unique UNIQUE,
  yield_numerator TEXT NOT NULL,
  yield_denominator TEXT NOT NULL,
  yield_unit TEXT NOT NULL,
  yield_noun TEXT,
  CONSTRAINT recipe_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT recipe_yield_denominator_above_zero CHECK (
    length(yield_denominator) BETWEEN 1 AND 40
    AND yield_denominator NOT GLOB '*[^0-9]*'
    AND yield_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT recipe_yield_above_zero CHECK (
    length(yield_numerator) BETWEEN 1 AND 40
    AND yield_numerator NOT GLOB '*[^0-9]*'
    AND yield_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT recipe_yield_unit_known CHECK (
    yield_unit IN ('gram', 'kilogram', 'millilitre', 'litre', 'piece')
  ),
  CONSTRAINT recipe_yield_noun_for_pieces_alone CHECK (
    (yield_unit = 'piece') = (yield_noun IS NOT NULL)
  ),
  CONSTRAINT recipe_yield_noun_length CHECK (length(yield_noun) BETWEEN 1 AND 40)
) STRICT;
INSERT INTO recipe VALUES('00000000-0000-4000-8000-000000000015','Pâte exemple','pâte exemple','1','1','kilogram',NULL);
INSERT INTO recipe VALUES('00000000-0000-4000-8000-00000000001b','Tarte exemple','tarte exemple','8','1','piece','parts');
CREATE TABLE recipe_component (
  id TEXT PRIMARY KEY NOT NULL,
  recipe_id TEXT NOT NULL CONSTRAINT recipe_component_recipe_known REFERENCES recipe (id),
  article_id TEXT CONSTRAINT recipe_component_article_known REFERENCES article (id),
  nested_recipe_id TEXT CONSTRAINT recipe_component_nested_recipe_known REFERENCES recipe (id),
  position INTEGER NOT NULL,
  quantity_numerator TEXT NOT NULL,
  quantity_denominator TEXT NOT NULL,
  quantity_unit TEXT NOT NULL,
  note TEXT,
  loss_numerator TEXT,
  loss_denominator TEXT,
  CONSTRAINT recipe_component_position_unique UNIQUE (recipe_id, position),
  CONSTRAINT recipe_component_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT recipe_component_recipe_id_a_uuid CHECK (
    length(recipe_id) = 36
    AND substr(recipe_id, 9, 1) = '-'
    AND substr(recipe_id, 14, 1) = '-'
    AND substr(recipe_id, 19, 1) = '-'
    AND substr(recipe_id, 24, 1) = '-'
    AND replace(recipe_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT recipe_component_article_id_a_uuid CHECK (
    length(article_id) = 36
    AND substr(article_id, 9, 1) = '-'
    AND substr(article_id, 14, 1) = '-'
    AND substr(article_id, 19, 1) = '-'
    AND substr(article_id, 24, 1) = '-'
    AND replace(article_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT recipe_component_nested_recipe_id_a_uuid CHECK (
    length(nested_recipe_id) = 36
    AND substr(nested_recipe_id, 9, 1) = '-'
    AND substr(nested_recipe_id, 14, 1) = '-'
    AND substr(nested_recipe_id, 19, 1) = '-'
    AND substr(nested_recipe_id, 24, 1) = '-'
    AND replace(nested_recipe_id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT recipe_component_ingredient_or_nested_recipe CHECK (
    (article_id IS NULL) <> (nested_recipe_id IS NULL)
  ),
  CONSTRAINT recipe_component_nests_another_recipe CHECK (nested_recipe_id <> recipe_id),
  CONSTRAINT recipe_component_position_above_zero CHECK (position > 0),
  CONSTRAINT recipe_component_quantity_denominator_above_zero CHECK (
    length(quantity_denominator) BETWEEN 1 AND 40
    AND quantity_denominator NOT GLOB '*[^0-9]*'
    AND quantity_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT recipe_component_quantity_above_zero CHECK (
    length(quantity_numerator) BETWEEN 1 AND 40
    AND quantity_numerator NOT GLOB '*[^0-9]*'
    AND quantity_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT recipe_component_quantity_unit_known CHECK (
    quantity_unit IN ('gram', 'kilogram', 'millilitre', 'litre', 'piece')
  ),
  CONSTRAINT recipe_component_note_length CHECK (length(note) BETWEEN 1 AND 120),
  CONSTRAINT recipe_component_loss_whole CHECK (
    (loss_numerator IS NULL) = (loss_denominator IS NULL)
  ),
  CONSTRAINT recipe_component_loss_denominator_above_zero CHECK (
    length(loss_denominator) BETWEEN 1 AND 40
    AND loss_denominator NOT GLOB '*[^0-9]*'
    AND loss_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT recipe_component_loss_in_bounds CHECK (
    length(loss_numerator) BETWEEN 1 AND 40
    AND loss_numerator NOT GLOB '*[^0-9]*'
    AND (
      length(ltrim(loss_numerator, '0')) < length(ltrim(loss_denominator, '0') || '00')
      OR (
        length(ltrim(loss_numerator, '0')) = length(ltrim(loss_denominator, '0') || '00')
        AND ltrim(loss_numerator, '0') < ltrim(loss_denominator, '0') || '00'
      )
    )
  ),
  CONSTRAINT recipe_component_loss_of_an_ingredient CHECK (
    nested_recipe_id IS NULL OR loss_numerator IS NULL
  )
) STRICT;
INSERT INTO recipe_component VALUES('00000000-0000-4000-8000-000000000017','00000000-0000-4000-8000-000000000015','00000000-0000-4000-8000-000000000003',NULL,1,'600','1','gram',NULL,NULL,NULL);
INSERT INTO recipe_component VALUES('00000000-0000-4000-8000-000000000019','00000000-0000-4000-8000-000000000015','00000000-0000-4000-8000-000000000009',NULL,2,'400','1','gram',NULL,NULL,NULL);
INSERT INTO recipe_component VALUES('00000000-0000-4000-8000-00000000001d','00000000-0000-4000-8000-00000000001b',NULL,'00000000-0000-4000-8000-000000000015',1,'500','1','gram',NULL,NULL,NULL);
INSERT INTO recipe_component VALUES('00000000-0000-4000-8000-00000000001f','00000000-0000-4000-8000-00000000001b','00000000-0000-4000-8000-00000000000f',NULL,2,'100','1','gram',NULL,NULL,NULL);
CREATE TABLE export (
  only_row INTEGER PRIMARY KEY CHECK (only_row = 1),
  format INTEGER NOT NULL,
  application_version TEXT NOT NULL,
  exported_at TEXT NOT NULL,
  station_id TEXT
) STRICT;
INSERT INTO export VALUES(1,1,'0.0.0','2026-03-02T09:00:00.000000000Z','01930000-0000-7000-8000-000000002290');
INSERT INTO sqlite_sequence VALUES('change_entry',16);
CREATE TRIGGER change_entry_never_changed
BEFORE UPDATE ON change_entry
BEGIN
  SELECT RAISE(ABORT, 'An entry of the change journal is never changed or removed.');
END;
CREATE TRIGGER change_entry_never_removed
BEFORE DELETE ON change_entry
BEGIN
  SELECT RAISE(ABORT, 'An entry of the change journal is never changed or removed.');
END;
CREATE TRIGGER change_entry_never_replaced
BEFORE INSERT ON change_entry
WHEN EXISTS (
  SELECT 1 FROM change_entry
  WHERE id = NEW.id OR recording_number = NEW.recording_number
)
BEGIN
  SELECT RAISE(ABORT, 'An entry of the change journal is never changed or removed.');
END;
CREATE UNIQUE INDEX offer_one_preferred_per_article ON offer (article_id) WHERE is_preferred = 1;
CREATE INDEX offer_article ON offer (article_id);
CREATE INDEX offer_supplier ON offer (supplier_id);
CREATE INDEX recipe_component_article ON recipe_component (article_id);
CREATE INDEX recipe_component_nested_recipe ON recipe_component (nested_recipe_id);
COMMIT;
