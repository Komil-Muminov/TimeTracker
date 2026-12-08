import { formatDateTime, formatDurationHuman } from '@/shared/lib';
import { AuditActions, IAuditChangeRow, IAuditRecord, TAuditAction, TAuditEntity, TAuditValue } from './model';

const EMPTY_VALUE = '—';
const SYSTEM_ACTOR = 'Система';

export const AuditActionLabels: Record<TAuditAction, string> = {
  create: 'Создание',
  update: 'Изменение',
  delete: 'Удаление',
  start: 'Запуск таймера',
  stop: 'Остановка таймера',
  auto_stop: 'Автостоп',
  deactivate: 'Деактивация',
  activate: 'Активация'
};

export const AuditActionColors: Record<TAuditAction, string> = {
  create: 'green',
  update: 'blue',
  delete: 'red',
  start: 'cyan',
  stop: 'geekblue',
  auto_stop: 'orange',
  deactivate: 'volcano',
  activate: 'lime'
};

export const AuditEntityLabels: Record<TAuditEntity, string> = {
  employee: 'Сотрудник',
  time_entry: 'Запись времени'
};

const FIELD_LABELS: Record<string, string> = {
  name: 'ФИО',
  position: 'Должность',
  department: 'Отдел',
  login: 'Логин',
  password: 'Пароль',
  isActive: 'Статус',
  taskDescription: 'Задача',
  startTime: 'Начало',
  endTime: 'Окончание',
  durationSeconds: 'Длительность',
  status: 'Статус таймера',
  autoStopped: 'Автостоп'
};

const FIELD_ORDER = Object.keys(FIELD_LABELS);

const STATUS_LABELS: Record<string, string> = {
  running: 'В процессе',
  completed: 'Завершён'
};

export const formatAuditValue = (field: string, value: TAuditValue): string => {
  if (value === null || value === undefined || value === '') {
    return EMPTY_VALUE;
  }
  if (field === 'isActive') {
    return value ? 'Активен' : 'Неактивен';
  }
  if (typeof value === 'boolean') {
    return value ? 'да' : 'нет';
  }
  if (field === 'startTime' || field === 'endTime') {
    return formatDateTime(String(value));
  }
  if (field === 'durationSeconds') {
    return formatDurationHuman(Number(value));
  }
  if (field === 'status') {
    return STATUS_LABELS[String(value)] ?? String(value);
  }
  return String(value);
};

const fieldRank = (field: string): number => {
  const index = FIELD_ORDER.indexOf(field);
  return index === -1 ? FIELD_ORDER.length : index;
};

export const toChangeRows = (record: IAuditRecord): IAuditChangeRow[] =>
  Object.entries(record.changes ?? {})
    .sort(([left], [right]) => fieldRank(left) - fieldRank(right))
    .map(([field, change]) => ({
      field,
      label: FIELD_LABELS[field] ?? field,
      from: formatAuditValue(field, change?.from ?? null),
      to: formatAuditValue(field, change?.to ?? null)
    }));

export const getActorLabel = (record: IAuditRecord): string => record.actorLogin ?? SYSTEM_ACTOR;

export const isSnapshotAction = (action: TAuditAction): boolean =>
  action === AuditActions.CREATE || action === AuditActions.START || action === AuditActions.DELETE;
