import { describe, expect, it } from 'vitest';
import { buildReportSummary } from '@/test/fixtures';
import { formatHoursTick, toHours, toTimelineData, toTopEmployeesData } from './lib';

describe('утилиты графиков отчётов', () => {
  it('переводит секунды в часы с одним знаком', () => {
    expect(toHours(5_400)).toBe(1.5);
    expect(toHours(0)).toBe(0);
    expect(formatHoursTick(8)).toBe('8 ч');
  });

  it('строит точки по дням без сдвига часового пояса', () => {
    const [point] = toTimelineData([{ day: '2026-11-10', totalDurationSeconds: 7_200, entriesCount: 3 }]);
    expect(point).toMatchObject({ key: '2026-11-10', label: '10.11', hours: 2, count: 3 });
    expect(point?.hint).toMatch(/10 ноября/);
  });

  it('берёт топ сотрудников с ненулевыми часами и режет по лимиту', () => {
    const rows = [
      buildReportSummary({ employeeId: 'a', totalDurationSeconds: 7_200 }),
      buildReportSummary({ employeeId: 'b', totalDurationSeconds: 3_600 }),
      buildReportSummary({ employeeId: 'c', totalDurationSeconds: 0 })
    ];
    expect(toTopEmployeesData(rows, 1).map((datum) => datum.key)).toEqual(['a']);
    expect(toTopEmployeesData(rows, 10).map((datum) => datum.key)).toEqual(['a', 'b']);
  });
});
