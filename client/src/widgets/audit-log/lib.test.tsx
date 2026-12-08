import { render, screen } from '@testing-library/react';
import { Table } from 'antd';
import { describe, expect, it } from 'vitest';
import { AuditActions, AuditEntities } from '@/entities/audit';
import { buildAuditRecord } from '@/test/fixtures';
import { createAuditColumns } from './lib';

describe('колонки журнала изменений', () => {
  it('показывают объект, действие, автора и изменения', () => {
    const records = [
      buildAuditRecord(),
      buildAuditRecord({
        id: 'audit-2',
        entityType: AuditEntities.TIME_ENTRY,
        entityLabel: 'Анна Смирнова — Забытый',
        action: AuditActions.AUTO_STOP,
        actorLogin: null,
        changes: { autoStopped: { from: false, to: true } }
      })
    ];
    render(<Table dataSource={records} columns={createAuditColumns({})} rowKey="id" pagination={false} />);

    expect(screen.getByText('Иван Петров')).toBeInTheDocument();
    expect(screen.getByText('Запись времени')).toBeInTheDocument();
    expect(screen.getByText('Анна Смирнова — Забытый')).toBeInTheDocument();
    expect(screen.getByText('Автостоп:')).toBeInTheDocument();
    expect(screen.getByText('Система')).toBeInTheDocument();
    expect(screen.getByText('Изменение')).toBeInTheDocument();
  });
});
