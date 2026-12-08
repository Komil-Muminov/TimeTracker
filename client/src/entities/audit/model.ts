export const AuditEntities = {
  EMPLOYEE: 'employee',
  TIME_ENTRY: 'time_entry'
} as const;

export type TAuditEntity = (typeof AuditEntities)[keyof typeof AuditEntities];

export const AuditActions = {
  CREATE: 'create',
  UPDATE: 'update',
  DELETE: 'delete',
  START: 'start',
  STOP: 'stop',
  AUTO_STOP: 'auto_stop',
  DEACTIVATE: 'deactivate',
  ACTIVATE: 'activate'
} as const;

export type TAuditAction = (typeof AuditActions)[keyof typeof AuditActions];

export type TAuditValue = string | number | boolean | null;

export interface IAuditChange {
  from: TAuditValue;
  to: TAuditValue;
}

export interface IAuditRecord {
  id: string;
  entityType: TAuditEntity;
  entityId: string;
  entityLabel: string;
  action: TAuditAction;
  actorLogin: string | null;
  changes: Record<string, IAuditChange>;
  createdAt: string;
}

export interface IAuditTarget {
  entityType: TAuditEntity;
  entityId: string;
  title: string;
}

export interface IAuditChangeRow {
  field: string;
  label: string;
  from: string;
  to: string;
}
