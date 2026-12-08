import { Tag } from 'antd';
import type { ColumnsType } from 'antd/es/table';
import {
  AuditActionColors,
  AuditActionLabels,
  AuditChangeList,
  AuditEntityLabels,
  IAuditRecord,
  getActorLabel
} from '@/entities/audit';
import { formatDateTime, ISortState, sortableColumn } from '@/shared/lib';

export const createAuditColumns = (sorting: ISortState): ColumnsType<IAuditRecord> => [
  {
    title: 'Когда',
    dataIndex: 'createdAt',
    key: 'createdAt',
    ...sortableColumn(sorting, 'createdAt'),
    width: 170,
    render: (value: string) => <span className="text-slate-500! text-xs! font-mono!">{formatDateTime(value)}</span>
  },
  {
    title: 'Кто',
    key: 'actor',
    width: 120,
    render: (_: unknown, record: IAuditRecord) => (
      <span className={record.actorLogin ? 'font-semibold! text-slate-800!' : 'italic! text-slate-500!'}>
        {getActorLabel(record)}
      </span>
    )
  },
  {
    title: 'Объект',
    key: 'entity',
    render: (_: unknown, record: IAuditRecord) => (
      <div className="flex! flex-col! gap-1!">
        <span className="text-[11px]! uppercase! tracking-wide! text-slate-400! font-semibold!">
          {AuditEntityLabels[record.entityType]}
        </span>
        <span className="text-sm! text-slate-800! font-medium!">{record.entityLabel}</span>
      </div>
    )
  },
  {
    title: 'Действие',
    dataIndex: 'action',
    key: 'action',
    width: 160,
    render: (action: IAuditRecord['action']) => (
      <Tag color={AuditActionColors[action]} className="m-0! text-xs! font-medium!">
        {AuditActionLabels[action]}
      </Tag>
    )
  },
  {
    title: 'Изменения',
    key: 'changes',
    render: (_: unknown, record: IAuditRecord) => <AuditChangeList record={record} />
  }
];
