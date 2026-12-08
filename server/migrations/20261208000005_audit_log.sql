CREATE TYPE audit_entity AS ENUM ('employee', 'time_entry');

CREATE TYPE audit_action AS ENUM (
    'create', 'update', 'delete', 'start', 'stop', 'auto_stop', 'deactivate', 'activate'
);

CREATE TABLE audit_log (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    entity_type audit_entity NOT NULL,
    entity_id UUID NOT NULL,
    entity_label TEXT NOT NULL,
    action audit_action NOT NULL,
    actor_user_id UUID REFERENCES users (id) ON DELETE SET NULL,
    actor_login TEXT,
    changes JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT audit_log_changes_object CHECK (jsonb_typeof(changes) = 'object')
);

CREATE INDEX idx_audit_log_entity ON audit_log (entity_type, entity_id, created_at DESC);
CREATE INDEX idx_audit_log_created_at ON audit_log (created_at DESC);
