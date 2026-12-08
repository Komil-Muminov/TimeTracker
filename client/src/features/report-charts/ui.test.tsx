import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { ChartKinds } from './model';
import { ReportChart } from './ui';

describe('ReportChart', () => {
  it('показывает заголовок и пустое состояние, если часов нет', () => {
    render(<ReportChart kind={ChartKinds.TIMELINE} timeline={[{ day: '2026-11-10', totalDurationSeconds: 0, entriesCount: 0 }]} topEmployees={[]} isLoading={false} />);
    expect(screen.getByText('Отработанные часы по дням')).toBeInTheDocument();
    expect(screen.getByText('Нет часов для графика')).toBeInTheDocument();
  });

  it('для топа сотрудников выводит свой заголовок', () => {
    render(<ReportChart kind={ChartKinds.TOP_EMPLOYEES} timeline={[]} topEmployees={[]} isLoading={false} />);
    expect(screen.getByText(/Топ-10 сотрудников/)).toBeInTheDocument();
  });
});
