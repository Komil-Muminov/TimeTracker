import { Drawer, Spin, Tag, Timeline } from 'antd';
import React, { useMemo } from 'react';
import { AuditActionColors, AuditActionLabels, AuditChangeList, getActorLabel } from '@/entities/audit';
import { formatDateTime } from '@/shared/lib';
import { EmptyState, If } from '@/shared/ui';
import { DRAWER_WIDTH, IAuditHistoryDrawerProps } from './model';

export const AuditHistoryDrawer: React.FC<IAuditHistoryDrawerProps> = ({ target, records, isLoading, onClose }) => {
  const items = useMemo(
    () =>
      records.map((record) => ({
        key: record.id,
        color: AuditActionColors[record.action],
        children: (
          <div className="audit-history__item flex! flex-col! gap-1.5! pb-2!">
            <div className="audit-history__head flex! flex-wrap! items-center! gap-2!">
              <Tag color={AuditActionColors[record.action]} className="m-0! text-xs! font-medium!">
                {AuditActionLabels[record.action]}
              </Tag>
              <span className="audit-history__actor text-xs! font-semibold! text-slate-700!">
                {getActorLabel(record)}
              </span>
              <span className="audit-history__time text-xs! text-slate-400! font-mono!">
                {formatDateTime(record.createdAt)}
              </span>
            </div>
            <AuditChangeList record={record} />
          </div>
        )
      })),
    [records]
  );

  return (
    <Drawer
      open={Boolean(target)}
      onClose={onClose}
      width={DRAWER_WIDTH}
      title={<span className="audit-history__title font-bold! text-slate-900!">История: {target?.title ?? ''}</span>}
      destroyOnClose
    >
      <If condition={isLoading}>
        <div className="audit-history__loader flex! justify-center! py-12!">
          <Spin />
        </div>
      </If>
      <If condition={!isLoading && records.length === 0}>
        <EmptyState title="Изменений нет" description="По этому объекту ещё не зафиксировано ни одного действия" />
      </If>
      <If condition={!isLoading && records.length > 0}>
        <Timeline items={items} className="audit-history__timeline pt-2!" />
      </If>
    </Drawer>
  );
};
