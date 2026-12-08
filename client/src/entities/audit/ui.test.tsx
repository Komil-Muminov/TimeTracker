import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { buildAuditRecord } from '@/test/fixtures';
import { AuditActions } from './model';
import { AuditChangeList } from './ui';

describe('AuditChangeList', () => {
  it('для изменения показывает было и стало', () => {
    render(<AuditChangeList record={buildAuditRecord()} />);

    expect(screen.getByText('Должность:')).toBeInTheDocument();
    expect(screen.getByText('Разработчик')).toHaveClass('line-through!');
    expect(screen.getByText('Lead')).toBeInTheDocument();
  });

  it('для создания показывает только новые значения', () => {
    const record = buildAuditRecord({ action: AuditActions.CREATE, changes: { name: { from: null, to: 'Иван' } } });
    render(<AuditChangeList record={record} />);

    expect(screen.getByText('Иван')).toBeInTheDocument();
    expect(screen.queryByText('—')).not.toBeInTheDocument();
  });

  it('для удаления показывает последнее состояние зачёркнутым', () => {
    const record = buildAuditRecord({ action: AuditActions.DELETE, changes: { name: { from: 'Иван', to: null } } });
    render(<AuditChangeList record={record} />);

    expect(screen.getByText('Иван')).toHaveClass('line-through!');
  });
});
