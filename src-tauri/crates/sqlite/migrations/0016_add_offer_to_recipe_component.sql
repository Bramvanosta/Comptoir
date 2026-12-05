-- The offer of its article an ingredient of a recipe is costed at, in place of the preferred offer
-- of the article (docs/decisions.md, "The trial of the assistant on real recipes"): null for the
-- preferred offer, which every component kept before this column has. The foreign key has no
-- cascade, so it refuses the deletion of an offer a component is pinned on, whatever the
-- application checked before; that the offer is one of the article of the component is held by
-- the application, which reads it under the lock of writing when the component is changed. A
-- nested recipe never has one. SQLite adds a column with a reference and a check, not a table
-- constraint: the shape of the identifier is checked on the column.
ALTER TABLE recipe_component ADD COLUMN offer_id TEXT
  CONSTRAINT recipe_component_offer_known REFERENCES offer (id)
  CONSTRAINT recipe_component_offer_id_a_uuid CHECK (
    offer_id IS NULL
    OR (
      length(offer_id) = 36
      AND substr(offer_id, 9, 1) = '-'
      AND substr(offer_id, 14, 1) = '-'
      AND substr(offer_id, 19, 1) = '-'
      AND substr(offer_id, 24, 1) = '-'
      AND replace(offer_id, '-', '') NOT GLOB '*[^0-9a-f]*'
    )
  )
  CONSTRAINT recipe_component_offer_of_an_ingredient CHECK (
    offer_id IS NULL OR article_id IS NOT NULL
  );

-- What the components pinned on an offer are read by, and what the foreign key looks through when
-- an offer is deleted.
CREATE INDEX recipe_component_offer ON recipe_component (offer_id);
