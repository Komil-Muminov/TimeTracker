CREATE TYPE user_role AS ENUM ('admin', 'employee');

CREATE TABLE users (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    login          TEXT NOT NULL CHECK (btrim(login) <> ''),
    password_hash  TEXT NOT NULL,
    role           user_role NOT NULL,
    employee_id    UUID UNIQUE REFERENCES employees (id) ON DELETE CASCADE,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT users_employee_matches_role CHECK ((role = 'employee') = (employee_id IS NOT NULL))
);

CREATE UNIQUE INDEX uq_users_login ON users (lower(login));
