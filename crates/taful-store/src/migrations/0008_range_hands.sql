-- #103: range trainer mistakes feed the review queue as `range_hand` items
-- (key `<spot template key>|<hand class>`). Same rebuild as 0007: SQLite
-- cannot change a CHECK constraint, and `review_log` references the table.

CREATE TABLE review_items_v8 (
    id               TEXT PRIMARY KEY,
    created_at       INTEGER NOT NULL,
    updated_at       INTEGER NOT NULL,
    deleted_at       INTEGER,
    kind             TEXT NOT NULL CHECK (kind IN ('spot_template', 'calc_exercise', 'lesson_quiz', 'texture_drill', 'range_hand')),
    item_key         TEXT NOT NULL,      -- template key / exercise key / quiz question key / drill key / template key|hand
    content_version  INTEGER,            -- lesson/quiz version the item points at (§12.4)
    stability        REAL,               -- FSRS memory state; NULL before the first review
    difficulty       REAL,
    due              INTEGER NOT NULL,
    last_review      INTEGER,
    reps             INTEGER NOT NULL DEFAULT 0,
    lapses           INTEGER NOT NULL DEFAULT 0,
    UNIQUE (kind, item_key)
);
INSERT INTO review_items_v8
    (id, created_at, updated_at, deleted_at, kind, item_key, content_version,
     stability, difficulty, due, last_review, reps, lapses)
SELECT id, created_at, updated_at, deleted_at, kind, item_key, content_version,
       stability, difficulty, due, last_review, reps, lapses
FROM review_items;

CREATE TABLE review_log_v8 (
    id            TEXT PRIMARY KEY,
    created_at    INTEGER NOT NULL,
    updated_at    INTEGER NOT NULL,
    deleted_at    INTEGER,
    item_id       TEXT NOT NULL REFERENCES review_items_v8 (id),
    reviewed_at   INTEGER NOT NULL,
    rating        TEXT NOT NULL,
    elapsed_days  REAL NOT NULL,
    source_kind   TEXT,                  -- decision | calc_attempt | quiz_attempt
    source_id     TEXT
);
INSERT INTO review_log_v8
    (id, created_at, updated_at, deleted_at, item_id, reviewed_at, rating,
     elapsed_days, source_kind, source_id)
SELECT id, created_at, updated_at, deleted_at, item_id, reviewed_at, rating,
       elapsed_days, source_kind, source_id
FROM review_log;

DROP TABLE review_log;
DROP TABLE review_items;
ALTER TABLE review_items_v8 RENAME TO review_items;
ALTER TABLE review_log_v8 RENAME TO review_log;

CREATE INDEX review_items_due ON review_items (due) WHERE deleted_at IS NULL;
CREATE INDEX review_log_item ON review_log (item_id, reviewed_at);
