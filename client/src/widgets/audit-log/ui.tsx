import { Table } from 'antd';
import React, { useCallback, useEffect, useMemo, useState } from 'react';
import { IAuditRecord } from '@/entities/audit';
import { AuditFilter, IAuditFilterValue } from '@/features/audit-filter';
import { IPage, useGetQuery } from '@/shared/api';
import { ApiRoutes, CacheKeys } from '@/shared/config';
import {
  clampPage,
  createTableSortHandler,
  INITIAL_PAGINATION,
  IPaginationState,
  ISortState,
  toTablePagination
} from '@/shared/lib';
import { EmptyState, If } from '@/shared/ui';
import { createAuditColumns } from './lib';
import { IAuditLogWidgetProps } from './model';

export const AuditLogWidget: React.FC<IAuditLogWidgetProps> = ({ className = '' }) => {
  const [filter, setFilter] = useState<IAuditFilterValue>({});
  const [pagination, setPagination] = useState<IPaginationState>(INITIAL_PAGINATION);
  const [sorting, setSorting] = useState<ISortState>({});

  const params = useMemo(
    () => ({ ...filter, ...sorting, page: pagination.page, pageSize: pagination.pageSize }),
    [filter, sorting, pagination]
  );

  const { data, isLoading, isFetching, isError, error } = useGetQuery<IPage<IAuditRecord>>({
    key: CacheKeys.AUDIT,
    url: ApiRoutes.AUDIT_SEARCH,
    params,
    options: { placeholderData: (previous) => previous }
  });

  const records = data?.items ?? [];
  const total = data?.total ?? 0;

  useEffect(() => {
    setPagination((current) => clampPage(current, data?.total));
  }, [data?.total]);

  const handleFilterChange = useCallback((value: IAuditFilterValue) => {
    setFilter(value);
    setPagination((current) => ({ ...current, page: 1 }));
  }, []);

  const handleTableChange = useMemo(
    () =>
      createTableSortHandler<IAuditRecord>((next) => {
        setSorting(next);
        setPagination((current) => ({ ...current, page: 1 }));
      }),
    []
  );

  const columns = useMemo(() => createAuditColumns(sorting), [sorting]);

  const isEmpty = !isLoading && !isError && records.length === 0;

  return (
    <div className={`audit-log__container flex! flex-col! gap-6! ${className}`}>
      <div className="audit-log__header">
        <h2 className="audit-log__title text-2xl! font-bold! text-slate-900! m-0!">Журнал изменений</h2>
        <p className="audit-log__subtitle text-sm! text-slate-500! mt-1! mb-0!">
          Кто, когда и что поменял в сотрудниках и записях времени.
        </p>
      </div>

      <AuditFilter value={filter} onChange={handleFilterChange} />

      <div className="audit-log__table-box bg-white! rounded-2xl! border! border-slate-200/80! shadow-xs! overflow-hidden!">
        <If condition={isError}>
          <EmptyState title="Не удалось загрузить журнал" description={error?.message ?? ''} />
        </If>
        <If condition={isEmpty}>
          <EmptyState title="Событий нет" description="По выбранным условиям изменений не найдено. Попробуйте сбросить фильтры." />
        </If>
        <If condition={!isError && !isEmpty}>
          <Table
            dataSource={records}
            columns={columns}
            rowKey="id"
            loading={isLoading || isFetching}
            pagination={toTablePagination(pagination, total, setPagination)}
            onChange={handleTableChange}
            scroll={{ x: 900 }}
            className="audit-log__table"
          />
        </If>
      </div>
    </div>
  );
};
