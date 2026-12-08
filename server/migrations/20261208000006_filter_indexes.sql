CREATE EXTENSION IF NOT EXISTS pg_trgm;

CREATE INDEX idx_time_entries_task_trgm ON time_entries USING gin (task_description gin_trgm_ops);
CREATE INDEX idx_time_entries_status_start ON time_entries (status, start_time DESC);

CREATE INDEX idx_employees_name_trgm ON employees USING gin (name gin_trgm_ops);
CREATE INDEX idx_employees_department_trgm ON employees USING gin (department gin_trgm_ops);
CREATE INDEX idx_employees_position_trgm ON employees USING gin (position gin_trgm_ops);

CREATE INDEX idx_users_login_trgm ON users USING gin (login gin_trgm_ops);

CREATE INDEX idx_audit_log_action_created_at ON audit_log (action, created_at DESC);
CREATE INDEX idx_audit_log_actor_login_trgm ON audit_log USING gin (actor_login gin_trgm_ops);
