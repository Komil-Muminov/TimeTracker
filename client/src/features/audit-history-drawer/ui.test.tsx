import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { AuditActions, AuditEntities } from '@/entities/audit';
import { buildAuditRecord } from '@/test/fixtures';
import { AuditHistoryDrawer } from './ui';

const target = { entityType: AuditEntities.EMPLOYEE, entityId: 'employee-1', title: 'Иван Петров' };

describe('AuditHistoryDrawer', () => {
  it('показывает ленту событий с авторами', async () => {
    const records = [
      buildAuditRecord({ id: 'a2', action: AuditActions.DEACTIVATE, actorLogin: null, changes: { isActive: { from: true, to: false } } }),
      buildAuditRecord({ id: 'a1' })
    ];
    render(<AuditHistoryDrawer target={target} records={records} isLoading={false} onClose={vi.fn()} />);

    expect(await screen.findByText('История: Иван Петров')).toBeInTheDocument();
    expect(screen.getByText('Деактивация')).toBeInTheDocument();
    expect(screen.getByText('Система')).toBeInTheDocument();
    expect(screen.getByText('Неактивен')).toBeInTheDocument();
  });

  it('сообщает, если изменений нет', async () => {
    render(<AuditHistoryDrawer target={target} records={[]} isLoading={false} onClose={vi.fn()} />);

    expect(await screen.findByText('Изменений нет')).toBeInTheDocument();
  });

  it('закрыт без выбранного объекта', () => {
    render(<AuditHistoryDrawer target={null} records={[]} isLoading={false} onClose={vi.fn()} />);

    expect(screen.queryByText(/История:/)).not.toBeInTheDocument();
  });
});
