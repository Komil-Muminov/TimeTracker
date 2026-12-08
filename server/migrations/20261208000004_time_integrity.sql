CREATE EXTENSION IF NOT EXISTS btree_gist;

ALTER TABLE employees ADD COLUMN deactivated_at TIMESTAMPTZ;

ALTER TABLE time_entries ADD COLUMN auto_stopped BOOLEAN NOT NULL DEFAULT false;

ALTER TABLE time_entries
    ADD CONSTRAINT time_entries_no_overlap
    EXCLUDE USING gist (employee_id WITH =, tstzrange(start_time, end_time, '[)') WITH &&);
