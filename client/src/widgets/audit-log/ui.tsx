import { Table } from 'antd';
import React, { useCallback, useMemo, useState } from 'react';
import { IAuditRecord } from '@/entities/audit';
import { AuditFilter, IAuditFilterValue } from '@/features/audit-filter';
import { useGetQuery } from '@/shared/api';
import { ApiRoutes, CacheKeys } from '@/shared/config';
import { EmptyState, If } from '@/shared/ui';
import { auditColumns } from './lib';
import { AUDIT_PAGE_LIMIT, IAuditLogWidgetProps, TABLE_PAGE_SIZE } from './model';

export const AuditLogWidget: React.FC<IAuditLogWidgetProps> = ({ className = '' }) => {
  const [filter, setFilter] = useState<IAuditFilterValue>({});

  const params = useMemo(() => ({ ...filter, limit: AUDIT_PAGE_LIMIT }), [filter]);

  const { data: records = [], isLoading, isError, error } = useGetQuery<IAuditRecord[]>({
    key: CacheKeys.AUDIT,
    url: ApiRoutes.AUDIT_SEARCH,
    params
  });

  const handleFilterChange = useCallback((value: IAuditFilterValue) => setFilter(value), []);

  const isEmpty = !isLoading && !isError && records.length === 0;

  return (
    <div className={`audit-log__container flex! flex-col! gap-6! ${className}`}>
      <div className="audit-log__header">
        <h2 className="audit-log__title text-2xl! font-bold! text-slate-900! m-0!">Журнал изменений</h2>
        <p className="audit-log__subtitle text-sm! text-slate-500! mt-1! mb-0!">
          Кто, когда и что поменял в сотрудниках и записях времени. Показаны последние {AUDIT_PAGE_LIMIT} событий.
        </p>
      </div>

      <AuditFilter value={filter} onChange={handleFilterChange} />

      <div className="audit-log__table-box bg-white! rounded-2xl! border! border-slate-200/80! shadow-xs! overflow-hidden!">
        <If condition={isError}>
          <EmptyState title="Не удалось загрузить журнал" description={error?.message ?? ''} />
        </If>
        <If condition={isEmpty}>
          <EmptyState title="Событий нет" description="За выбранный период изменений не найдено. Попробуйте сбросить фильтры." />
        </If>
        <If condition={!isError && !isEmpty}>
          <Table
            dataSource={records}
            columns={auditColumns}
            rowKey="id"
            loading={isLoading}
            pagination={{ pageSize: TABLE_PAGE_SIZE, showSizeChanger: true }}
            scroll={{ x: 900 }}
            className="audit-log__table"
          />
        </If>
      </div>
    </div>
  );
};
