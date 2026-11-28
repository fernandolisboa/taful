-- #103: review items of kind `range_hand`, one hand in one spot of the range
-- trainer (key: `<spot template key>|<hand class>`).
--
-- SQLite cannot change a CHECK constraint in place, so the table is rebuilt
-- (SQLite's "other kinds of table schema changes" procedure; foreign keys
-- are off while migrations run, see `schema::migrate_to`). Rows keep their
-- ids, so `review_log.item_id` still points at them.

CREATE TABLE review_items_new (
    id               TEXT PRIMARY KEY,
    created_at       INTEGER NOT NULL,
    updated_at       INTEGER NOT NULL,
    deleted_at       INTEGER,
    kind             TEXT NOT NULL CHECK (kind IN ('spot_template', 'calc_exercise', 'lesson_quiz', 'range_hand')),
    item_key         TEXT NOT NULL,      -- template key / exercise key / quiz question key / template key|hand
    content_version  INTEGER,            -- lesson/quiz version the item points at (§12.4)
    stability        REAL,               -- FSRS memory state; NULL before the first review
    difficulty       REAL,
    due              INTEGER NOT NULL,
    last_review      INTEGER,
    reps             INTEGER NOT NULL DEFAULT 0,
    lapses           INTEGER NOT NULL DEFAULT 0,
    UNIQUE (kind, item_key)
);

INSERT INTO review_items_new (id, created_at, updated_at, deleted_at, kind, item_key,
    content_version, stability, difficulty, due, last_review, reps, lapses)
SELECT id, created_at, updated_at, deleted_at, kind, item_key,
    content_version, stability, difficulty, due, last_review, reps, lapses
FROM review_items;

DROP TABLE review_items;
ALTER TABLE review_items_new RENAME TO review_items;
CREATE INDEX review_items_due ON review_items (due) WHERE deleted_at IS NULL;
