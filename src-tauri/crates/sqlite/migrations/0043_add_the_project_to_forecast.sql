-- What the PDF dossier says of the project (CPT-27.16, decisions.md, "The choices of the tickets of
-- M4", 23): the presentation the person writes and the four facts of its page "Le projet", the
-- activity, the place, the opening and the status. Each is null until written; the application
-- keeps none blank, which the table checks, and none with spaces at either end.
ALTER TABLE forecast ADD COLUMN presentation TEXT CONSTRAINT forecast_presentation_not_blank CHECK (trim(presentation) <> '');
ALTER TABLE forecast ADD COLUMN activity TEXT CONSTRAINT forecast_activity_not_blank CHECK (trim(activity) <> '');
ALTER TABLE forecast ADD COLUMN place TEXT CONSTRAINT forecast_place_not_blank CHECK (trim(place) <> '');
ALTER TABLE forecast ADD COLUMN opening TEXT CONSTRAINT forecast_opening_not_blank CHECK (trim(opening) <> '');
ALTER TABLE forecast ADD COLUMN status TEXT CONSTRAINT forecast_status_not_blank CHECK (trim(status) <> '');
