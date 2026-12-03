-- Events waiting to reach the server (REQ-08). Removed once the server has them.
CREATE TABLE outbox (
    client_event_id TEXT PRIMARY KEY,
    body            TEXT NOT NULL, -- the EventReq as JSON, ready to send
    created_at      INTEGER NOT NULL DEFAULT (unixepoch())
);

-- Last server answer for each GET path, read when offline (REQ-10 stories, cards, routine…).
-- Also holds the device-only PIN hash and offline lock state.
CREATE TABLE cache (
    key  TEXT PRIMARY KEY,
    json TEXT NOT NULL
);
