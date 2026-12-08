import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { buildDailyRow } from '@/test/fixtures';
import { formatReportDay, getDailyRowKey } from './lib';
import { ReportDailyTable } from './ui';

describe('ReportDailyTable', () => {
  it('выводит строки по дням с часами и числом записей', () => {
    const rows = [buildDailyRow(), buildDailyRow({ day: '2026-11-11', employeeName: 'Анна Смирнова', totalDurationSeconds: 1_800, entriesCount: 1 })];
    render(<ReportDailyTable rows={rows} isLoading={false} pagination={false} sorting={{}} />);

    expect(screen.getByText('Анна Смирнова')).toBeInTheDocument();
    expect(screen.getByText('3 ч 0 мин')).toBeInTheDocument();
    expect(screen.getByText('30 мин')).toBeInTheDocument();
    expect(screen.getByText(formatReportDay('2026-11-10'))).toBeInTheDocument();
  });
});

describe('утилиты таблицы по дням', () => {
  it('форматирует день без сдвига часового пояса', () => {
    expect(formatReportDay('2026-11-10')).toMatch(/10 ноября 2026/);
    expect(formatReportDay('битая-дата')).toBe('битая-дата');
  });

  it('строит уникальный ключ строки', () => {
    expect(getDailyRowKey(buildDailyRow())).toBe('2026-11-10_employee-1');
  });
});
