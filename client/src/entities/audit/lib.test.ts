import { describe, expect, it } from 'vitest';
import { buildAuditRecord } from '@/test/fixtures';
import { formatAuditValue, getActorLabel, isSnapshotAction, toChangeRows } from './lib';
import { AuditActions } from './model';

describe('formatAuditValue', () => {
  it('показывает прочерк для пустых значений', () => {
    expect(formatAuditValue('login', null)).toBe('—');
    expect(formatAuditValue('name', '')).toBe('—');
  });

  it('переводит служебные значения в человеческие', () => {
    expect(formatAuditValue('isActive', false)).toBe('Неактивен');
    expect(formatAuditValue('autoStopped', true)).toBe('да');
    expect(formatAuditValue('status', 'running')).toBe('В процессе');
    expect(formatAuditValue('durationSeconds', 5_400)).toBe('1 ч 30 мин');
    expect(formatAuditValue('startTime', '2026-11-10T08:05:00Z')).toMatch(/\d{2}\.\d{2}\.2026/);
    expect(formatAuditValue('password', 'изменён')).toBe('изменён');
  });
});

describe('toChangeRows', () => {
  it('сортирует поля в логичном порядке и подписывает их', () => {
    const record = buildAuditRecord({
      changes: {
        department: { from: 'IT', to: 'QA' },
        name: { from: 'Иван', to: 'Иван Петров' },
        unknownField: { from: 1, to: 2 }
      }
    });

    expect(toChangeRows(record).map((row) => row.label)).toEqual(['ФИО', 'Отдел', 'unknownField']);
    expect(toChangeRows(record)[0]).toMatchObject({ from: 'Иван', to: 'Иван Петров' });
  });

  it('выдерживает пустые изменения', () => {
    expect(toChangeRows(buildAuditRecord({ changes: {} }))).toEqual([]);
  });
});

describe('автор и тип действия', () => {
  it('без логина автором считается система', () => {
    expect(getActorLabel(buildAuditRecord())).toBe('admin');
    expect(getActorLabel(buildAuditRecord({ actorLogin: null }))).toBe('Система');
  });

  it('создание, запуск и удаление показываются снимком', () => {
    expect(isSnapshotAction(AuditActions.CREATE)).toBe(true);
    expect(isSnapshotAction(AuditActions.DELETE)).toBe(true);
    expect(isSnapshotAction(AuditActions.UPDATE)).toBe(false);
  });
});
