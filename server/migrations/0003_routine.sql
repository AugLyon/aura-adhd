CREATE TABLE activities (
    id         INTEGER PRIMARY KEY,
    user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    period     TEXT NOT NULL,
    position   INTEGER NOT NULL,
    name       TEXT NOT NULL,
    start_time TEXT NOT NULL,
    icon       TEXT NOT NULL,
    note       TEXT NOT NULL DEFAULT ''
);
CREATE INDEX activities_by_user_period ON activities(user_id, period, position);

CREATE TABLE steps (
    id            INTEGER PRIMARY KEY,
    activity_id   INTEGER NOT NULL REFERENCES activities(id) ON DELETE CASCADE,
    position      INTEGER NOT NULL,
    title         TEXT NOT NULL,
    description   TEXT NOT NULL DEFAULT '',
    duration_secs INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX steps_by_activity ON steps(activity_id, position);
