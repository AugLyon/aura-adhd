CREATE TABLE stories (
    id         INTEGER PRIMARY KEY,
    user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title      TEXT NOT NULL,
    topic      TEXT NOT NULL,
    context    TEXT NOT NULL DEFAULT '',
    status     TEXT NOT NULL DEFAULT 'pending',
    created_at INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE INDEX stories_by_user ON stories(user_id, id);

CREATE TABLE story_pages (
    story_id      INTEGER NOT NULL REFERENCES stories(id) ON DELETE CASCADE,
    position      INTEGER NOT NULL,
    sentence_type TEXT NOT NULL,
    text          TEXT NOT NULL,
    PRIMARY KEY (story_id, position)
);
