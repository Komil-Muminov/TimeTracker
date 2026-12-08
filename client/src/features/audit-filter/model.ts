import { AuditEntities, TAuditEntity } from '@/entities/audit';

export const ALL_ENTITIES = 'all';

export type TAuditEntityOption = TAuditEntity | typeof ALL_ENTITIES;

export interface IAuditFilterValue {
  entityType?: TAuditEntity;
  startDate?: string;
  endDate?: string;
}

export interface IAuditFilterProps {
  value: IAuditFilterValue;
  onChange: (value: IAuditFilterValue) => void;
}

export const AuditEntityOptions: { label: string; value: TAuditEntityOption }[] = [
  { label: 'Все', value: ALL_ENTITIES },
  { label: 'Сотрудники', value: AuditEntities.EMPLOYEE },
  { label: 'Записи времени', value: AuditEntities.TIME_ENTRY }
];
