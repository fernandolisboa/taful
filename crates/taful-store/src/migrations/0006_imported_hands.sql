-- D31 (#106): hands imported from a site's hand history. NULL source = a
-- hand played in the app.
ALTER TABLE hands ADD COLUMN source TEXT;        -- pokerstars | gg
ALTER TABLE hands ADD COLUMN external_id TEXT;   -- the site's hand id
ALTER TABLE hands ADD COLUMN played_at INTEGER;  -- when the site says it was played

-- An import skips hands it already has.
CREATE UNIQUE INDEX hands_source ON hands (source, external_id)
    WHERE external_id IS NOT NULL;
