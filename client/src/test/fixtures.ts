import { AuditActions, AuditEntities, IAuditRecord } from '@/entities/audit';
import { IEmployee } from '@/entities/employee';
import { IDailyReportRow, IEmployeeReportSummary } from '@/entities/report';
import { ITimeEntry, TimeEntryStatuses } from '@/entities/time-entry';

export const buildEmployee = (overrides: Partial<IEmployee> = {}): IEmployee => ({
  id: 'employee-1',
  name: 'Иван Петров',
  position: 'Разработчик',
  department: 'Разработка',
  login: 'ivan',
  isActive: true,
  createdAt: '2026-11-01T09:00:00Z',
  ...overrides
});

export const buildTimeEntry = (overrides: Partial<ITimeEntry> = {}): ITimeEntry => ({
  id: 'entry-1',
  employeeId: 'employee-1',
  employeeName: 'Иван Петров',
  taskDescription: 'Разработка API',
  startTime: '2026-11-10T06:00:00Z',
  endTime: '2026-11-10T08:00:00Z',
  durationSeconds: 7_200,
  status: TimeEntryStatuses.COMPLETED,
  createdAt: '2026-11-10T08:00:00Z',
  autoStopped: false,
  ...overrides
});

export const buildDailyRow = (overrides: Partial<IDailyReportRow> = {}): IDailyReportRow => ({
  employeeId: 'employee-1',
  employeeName: 'Иван Петров',
  day: '2026-11-10',
  totalDurationSeconds: 10_800,
  entriesCount: 2,
  ...overrides
});

export const buildAuditRecord = (overrides: Partial<IAuditRecord> = {}): IAuditRecord => ({
  id: 'audit-1',
  entityType: AuditEntities.EMPLOYEE,
  entityId: 'employee-1',
  entityLabel: 'Иван Петров',
  action: AuditActions.UPDATE,
  actorLogin: 'admin',
  changes: { position: { from: 'Разработчик', to: 'Lead' } },
  createdAt: '2026-11-10T08:00:00Z',
  ...overrides
});

export const buildReportSummary = (overrides: Partial<IEmployeeReportSummary> = {}): IEmployeeReportSummary => ({
  employeeId: 'employee-1',
  employeeName: 'Иван Петров',
  position: 'Разработчик',
  department: 'Разработка',
  totalDurationSeconds: 7_200,
  completedTasksCount: 2,
  hasActiveTimer: false,
  isActive: true,
  ...overrides
});
