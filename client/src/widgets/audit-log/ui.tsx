import { Table } from 'antd';
import React, { useCallback, useEffect, useMemo, useState } from 'react';
import { IAuditRecord } from '@/entities/audit';
import { AuditFilter, IAuditFilterValue } from '@/features/audit-filter';
import { IPage, useGetQuery } from '@/shared/api';
import { ApiRoutes, CacheKeys } from '@/shared/config';
import { clampPage, INITIAL_PAGINATION, IPaginationState, toTablePagination } from '@/shared/lib';
import { EmptyState, If, SearchInput } from '@/shared/ui';
import { auditColumns } from './lib';
import { IAuditLogWidgetProps, TAuditFilterState } from './model';

export const AuditLogWidget: React.FC<IAuditLogWidgetProps> = ({ className = '' }) => {
  const [filter, setFilter] = useState<TAuditFilterState>({});
  const [pagination, setPagination] = useState<IPaginationState>(INITIAL_PAGINATION);

  const params = useMemo(
    () => ({ ...filter, page: pagination.page, pageSize: pagination.pageSize }),
    [filter, pagination]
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
    setFilter((current) => ({ ...value, q: current.q }));
    setPagination((current) => ({ ...current, page: 1 }));
  }, []);

  const handleSearch = useCallback((q: string) => {
    setFilter((current) => ({ ...current, q }));
    setPagination((current) => ({ ...current, page: 1 }));
  }, []);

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

      <SearchInput
        value={filter.q ?? ''}
        placeholder="Поиск по объекту или автору изменения"
        onChange={handleSearch}
        className="max-w-md!"
      />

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
            columns={auditColumns}
            rowKey="id"
            loading={isLoading || isFetching}
            pagination={toTablePagination(pagination, total, setPagination)}
            scroll={{ x: 900 }}
            className="audit-log__table"
          />
        </If>
      </div>
    </div>
  );
};
