-- D33: solver spots in lessons whose first answer was recorded. Redoing a
-- spot is graded on screen and leaves no other decision.

CREATE TABLE lesson_spots (
    id           TEXT PRIMARY KEY,
    created_at   INTEGER NOT NULL,
    updated_at   INTEGER NOT NULL,
    deleted_at   INTEGER,
    lesson_id    TEXT NOT NULL,
    spot_key     TEXT NOT NULL,      -- the spot as authored, without its note
    decision_id  TEXT NOT NULL REFERENCES decisions (id),
    UNIQUE (lesson_id, spot_key)
);
