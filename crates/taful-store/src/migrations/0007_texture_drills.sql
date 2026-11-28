-- D30: texture drills feed the review queue as `texture_drill` items.
-- SQLite cannot change a CHECK constraint, so `review_items` is rebuilt with
-- the new kind. `review_log` references it, so it is rebuilt too: both new
-- tables are filled, the old ones dropped (the log first, so no reference
-- dangles while foreign keys are on), and the renames point the log's
-- reference at the new `review_items`.

CREATE TABLE review_items_v6 (
    id               TEXT PRIMARY KEY,
    created_at       INTEGER NOT NULL,
    updated_at       INTEGER NOT NULL,
    deleted_at       INTEGER,
    kind             TEXT NOT NULL CHECK (kind IN ('spot_template', 'calc_exercise', 'lesson_quiz', 'texture_drill')),
    item_key         TEXT NOT NULL,      -- template key / exercise key / quiz question key / drill key
    content_version  INTEGER,            -- lesson/quiz version the item points at (§12.4)
    stability        REAL,               -- FSRS memory state; NULL before the first review
    difficulty       REAL,
    due              INTEGER NOT NULL,
    last_review      INTEGER,
    reps             INTEGER NOT NULL DEFAULT 0,
    lapses           INTEGER NOT NULL DEFAULT 0,
    UNIQUE (kind, item_key)
);
INSERT INTO review_items_v6
    (id, created_at, updated_at, deleted_at, kind, item_key, content_version,
     stability, difficulty, due, last_review, reps, lapses)
SELECT id, created_at, updated_at, deleted_at, kind, item_key, content_version,
       stability, difficulty, due, last_review, reps, lapses
FROM review_items;

CREATE TABLE review_log_v6 (
    id            TEXT PRIMARY KEY,
    created_at    INTEGER NOT NULL,
    updated_at    INTEGER NOT NULL,
    deleted_at    INTEGER,
    item_id       TEXT NOT NULL REFERENCES review_items_v6 (id),
    reviewed_at   INTEGER NOT NULL,
    rating        TEXT NOT NULL,
    elapsed_days  REAL NOT NULL,
    source_kind   TEXT,                  -- decision | calc_attempt | quiz_attempt
    source_id     TEXT
);
INSERT INTO review_log_v6
    (id, created_at, updated_at, deleted_at, item_id, reviewed_at, rating,
     elapsed_days, source_kind, source_id)
SELECT id, created_at, updated_at, deleted_at, item_id, reviewed_at, rating,
       elapsed_days, source_kind, source_id
FROM review_log;

DROP TABLE review_log;
DROP TABLE review_items;
ALTER TABLE review_items_v6 RENAME TO review_items;
ALTER TABLE review_log_v6 RENAME TO review_log;

CREATE INDEX review_items_due ON review_items (due) WHERE deleted_at IS NULL;
CREATE INDEX review_log_item ON review_log (item_id, reviewed_at);
