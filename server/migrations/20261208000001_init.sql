CREATE TYPE time_entry_status AS ENUM ('running', 'completed');

CREATE TABLE employees (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name        TEXT NOT NULL CHECK (btrim(name) <> ''),
    position    TEXT NOT NULL CHECK (btrim(position) <> ''),
    department  TEXT NOT NULL CHECK (btrim(department) <> ''),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE time_entries (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    employee_id       UUID NOT NULL REFERENCES employees (id) ON DELETE CASCADE,
    task_description  TEXT NOT NULL CHECK (btrim(task_description) <> ''),
    start_time        TIMESTAMPTZ NOT NULL,
    end_time          TIMESTAMPTZ,
    status            time_entry_status NOT NULL,
    duration_seconds  BIGINT NOT NULL GENERATED ALWAYS AS (
        COALESCE(round(extract(EPOCH FROM (end_time - start_time)))::BIGINT, 0)
    ) STORED,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT time_entries_end_after_start CHECK (end_time IS NULL OR end_time >= start_time),
    CONSTRAINT time_entries_status_matches_end CHECK ((status = 'running') = (end_time IS NULL))
);

CREATE UNIQUE INDEX uq_time_entries_one_running_per_employee
    ON time_entries (employee_id)
    WHERE status = 'running';

CREATE INDEX idx_time_entries_employee_start ON time_entries (employee_id, start_time DESC);
CREATE INDEX idx_time_entries_start ON time_entries (start_time DESC);
