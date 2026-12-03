-- Offline-first sync (REQ-08): the app gives each event an id, so a batch sent twice is stored once.
ALTER TABLE events ADD COLUMN client_event_id TEXT;
-- NULLs never collide, so events from older clients without an id are unaffected.
CREATE UNIQUE INDEX events_client_id ON events(user_id, client_event_id);
