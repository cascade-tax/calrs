-- Cascade: Microsoft 365 and published calendar feeds are read-only, never a
-- write-back destination. Marks the calendars the 1.20.6 fork had cached,
-- which upstream's 20261108100217 left writable, and has the next sync read
-- them in full.
UPDATE calendars SET read_only = 1, sync_token = NULL, ctag = NULL
 WHERE source_id IN (SELECT id FROM caldav_sources WHERE provider_type IN ('microsoft', 'published_ics'));
UPDATE caldav_sources SET write_calendar_href = NULL
 WHERE provider_type IN ('microsoft', 'published_ics');
