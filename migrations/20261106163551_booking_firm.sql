-- Cascade: the optional firm a guest enters on the booking form. When set,
-- the calendar invitation is titled "Cascade <> {firm}" instead of the
-- event type name. Recorded as 074_booking_firm before the 2.0 port
-- (src/db/cascade.rs).
ALTER TABLE bookings ADD COLUMN firm TEXT;
