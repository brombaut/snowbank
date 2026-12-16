-- Room starting points no longer record where they were copied from.
ALTER TABLE room_starts DROP COLUMN source;
