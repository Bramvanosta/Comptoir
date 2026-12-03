-- An example of a hostile export: the table of the migrations made again otherwise, its checksum
-- answered by a generated column, so that read before its definition is checked it would name the
-- first migration as another one.
ALTER TABLE _sqlx_migrations RENAME TO example_migrations;
CREATE TABLE _sqlx_migrations (
    version BIGINT PRIMARY KEY,
    description TEXT NOT NULL,
    installed_on TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    success BOOLEAN NOT NULL,
    checksum BLOB AS (X'00'),
    execution_time BIGINT NOT NULL
);
INSERT INTO _sqlx_migrations (version, description, installed_on, success, execution_time)
  SELECT version, description, installed_on, success, execution_time FROM example_migrations;
DROP TABLE example_migrations;
