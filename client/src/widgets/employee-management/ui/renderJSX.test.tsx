import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { buildEmployee } from '@/test/fixtures';
import { RenderEmployeesGrid } from './renderJSX';

const renderGrid = (isActive: boolean) => {
  const handlers = { onEdit: vi.fn(), onHistory: vi.fn(), onDeactivate: vi.fn(), onActivate: vi.fn() };
  render(<RenderEmployeesGrid employees={[buildEmployee({ isActive })]} {...handlers} />);
  return handlers;
};

describe('RenderEmployeesGrid', () => {
  it('деактивирует активного сотрудника только после подтверждения', async () => {
    const handlers = renderGrid(true);

    fireEvent.click(screen.getByRole('img', { name: 'stop' }).closest('button') as HTMLElement);
    expect(handlers.onDeactivate).not.toHaveBeenCalled();

    fireEvent.click(await screen.findByRole('button', { name: 'Деактивировать' }));
    await waitFor(() => expect(handlers.onDeactivate).toHaveBeenCalledWith('employee-1'));
    expect(screen.queryByRole('img', { name: 'check-circle' })).not.toBeInTheDocument();
  });

  it('возвращает неактивного сотрудника в работу одним кликом', () => {
    const handlers = renderGrid(false);

    fireEvent.click(screen.getByRole('img', { name: 'check-circle' }).closest('button') as HTMLElement);

    expect(handlers.onActivate).toHaveBeenCalledWith('employee-1');
    expect(screen.queryByRole('img', { name: 'stop' })).not.toBeInTheDocument();
  });

  it('открывает историю изменений сотрудника', () => {
    const handlers = renderGrid(true);

    fireEvent.click(screen.getByRole('img', { name: 'history' }).closest('button') as HTMLElement);

    expect(handlers.onHistory).toHaveBeenCalledWith(expect.objectContaining({ id: 'employee-1' }));
  });

  it('открывает редактирование с данными сотрудника', () => {
    const handlers = renderGrid(true);

    fireEvent.click(screen.getByRole('img', { name: 'edit' }).closest('button') as HTMLElement);

    expect(handlers.onEdit).toHaveBeenCalledWith(expect.objectContaining({ id: 'employee-1' }));
  });
});
