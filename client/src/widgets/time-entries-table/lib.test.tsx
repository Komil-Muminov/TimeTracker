import { render, screen } from '@testing-library/react';
import { Table } from 'antd';
import { describe, expect, it, vi } from 'vitest';
import { TimeEntryStatuses } from '@/entities/time-entry';
import { buildTimeEntry } from '@/test/fixtures';
import { createTimeEntryColumns } from './lib';

const renderTable = (canDelete: boolean, entries = [buildTimeEntry()]) => {
  const columns = createTimeEntryColumns({ canDelete, onEdit: vi.fn(), onDelete: vi.fn() });
  render(<Table dataSource={entries} columns={columns} rowKey="id" pagination={false} />);
};

describe('колонки журнала записей', () => {
  it('помечает автоматически остановленные таймеры', () => {
    renderTable(false, [buildTimeEntry({ autoStopped: true })]);
    expect(screen.getByText('Автостоп')).toBeInTheDocument();
  });

  it('не показывает метку для обычных записей', () => {
    renderTable(false);
    expect(screen.queryByText('Автостоп')).not.toBeInTheDocument();
    expect(screen.getByText('2 ч 0 мин')).toBeInTheDocument();
  });

  it('для активного таймера показывает отсчёт вместо длительности', () => {
    renderTable(false, [buildTimeEntry({ status: TimeEntryStatuses.RUNNING, endTime: null, durationSeconds: 0 })]);
    expect(screen.getByText('идёт отсчет...')).toBeInTheDocument();
  });

  it('кнопка удаления есть только у админа', () => {
    renderTable(false);
    expect(screen.queryByRole('img', { name: 'delete' })).not.toBeInTheDocument();
    renderTable(true);
    expect(screen.getByRole('img', { name: 'delete' })).toBeInTheDocument();
  });
});
