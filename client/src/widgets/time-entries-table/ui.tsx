import { App } from 'antd';
import React, { useCallback, useEffect, useMemo, useState } from 'react';
import { AuditEntities, IAuditRecord, IAuditTarget } from '@/entities/audit';
import { IEmployeeOption } from '@/entities/employee';
import { ICreateManualEntryDto, ITimeEntry, IUpdateTimeEntryDto } from '@/entities/time-entry';
import { isAdminUser, useCurrentUser } from '@/entities/user';
import { IPeriodFilterValue, PeriodFilter } from '@/features/period-filter';
import { TimeEntryEditModal } from '@/features/time-entry-edit';
import { TimeEntryManualModal } from '@/features/time-entry-manual';
import { LazyAuditHistoryDrawer } from '@/features/audit-history-drawer';
import { IPage, useGetQuery, useMutationQuery } from '@/shared/api';
import { ApiRoutes, CacheKeys } from '@/shared/config';
import { clampPage, INITIAL_PAGINATION, IPaginationState, MAX_PAGE_SIZE, toTablePagination } from '@/shared/lib';
import { createTimeEntryColumns } from './lib';
import { ENTRY_CACHE_KEYS, ITimeEntriesWidgetProps, TEntriesFilterState, TUpdateEntryVariables } from './model';
import { RenderEntriesTopBar } from './ui/renderJSX';
import { RenderEntriesTable } from './ui/renderTable';

export const TimeEntriesWidget: React.FC<ITimeEntriesWidgetProps> = ({ className = '' }) => {
  const { message } = App.useApp();
  const isAdmin = isAdminUser(useCurrentUser());
  const [filter, setFilter] = useState<TEntriesFilterState>({});
  const [isManualModalOpen, setIsManualModalOpen] = useState(false);
  const [editingEntry, setEditingEntry] = useState<ITimeEntry | null>(null);
  const [historyTarget, setHistoryTarget] = useState<IAuditTarget | null>(null);
  const [pagination, setPagination] = useState<IPaginationState>(INITIAL_PAGINATION);

  const { data: history, isLoading: isHistoryLoading } = useGetQuery<IPage<IAuditRecord>>({
    key: CacheKeys.AUDIT,
    url: ApiRoutes.AUDIT_SEARCH,
    params: { entityType: historyTarget?.entityType, entityId: historyTarget?.entityId, pageSize: MAX_PAGE_SIZE },
    enabled: Boolean(historyTarget)
  });

  const { data: employees = [] } = useGetQuery<IEmployeeOption[]>({
    key: CacheKeys.EMPLOYEE_OPTIONS,
    url: ApiRoutes.EMPLOYEES_OPTIONS,
    params: { includeInactive: true }
  });

  const activeEmployees = useMemo(() => employees.filter((employee) => employee.isActive), [employees]);

  const searchParams = useMemo(
    () => ({ employeeId: filter.employeeId, startDate: filter.startDate, endDate: filter.endDate, q: filter.q }),
    [filter]
  );

  const { data: entriesPage, isLoading, isFetching } = useGetQuery<IPage<ITimeEntry>>({
    key: CacheKeys.TIME_ENTRIES,
    url: ApiRoutes.TIME_ENTRIES_SEARCH,
    params: { ...searchParams, page: pagination.page, pageSize: pagination.pageSize },
    options: { placeholderData: (previous) => previous }
  });

  const entries = entriesPage?.items ?? [];
  const total = entriesPage?.total ?? 0;

  useEffect(() => {
    setPagination((current) => clampPage(current, entriesPage?.total));
  }, [entriesPage?.total]);

  const { mutate: createManual, isPending: isCreatingManual } = useMutationQuery<ITimeEntry, ICreateManualEntryDto>({
    url: ApiRoutes.TIME_ENTRIES_MANUAL_CREATE,
    method: 'POST',
    invalidateKeys: ENTRY_CACHE_KEYS,
    onSuccess: () => {
      message.success('Запись времени успешно сохранена');
      setIsManualModalOpen(false);
    },
    onError: (err) => message.error(err.message || 'Ошибка сохранения записи')
  });

  const { mutate: updateEntry, isPending: isUpdating } = useMutationQuery<ITimeEntry, TUpdateEntryVariables>({
    url: ({ id }) => ApiRoutes.TIME_ENTRIES_UPDATE(id),
    method: 'PATCH',
    invalidateKeys: ENTRY_CACHE_KEYS,
    onSuccess: () => {
      message.success('Запись обновлена');
      setEditingEntry(null);
    },
    onError: (err) => message.error(err.message || 'Ошибка обновления записи')
  });

  const { mutate: deleteEntry } = useMutationQuery<void, string>({
    url: (id) => ApiRoutes.TIME_ENTRIES_DELETE(id),
    method: 'DELETE',
    invalidateKeys: ENTRY_CACHE_KEYS,
    onSuccess: () => message.success('Запись успешно удалена'),
    onError: (err) => message.error(err.message || 'Ошибка удаления записи')
  });

  const handleDelete = useCallback((id: string) => deleteEntry(id), [deleteEntry]);

  const handleEdit = useCallback((entry: ITimeEntry) => setEditingEntry(entry), []);

  const handleHistory = useCallback(
    (entry: ITimeEntry) =>
      setHistoryTarget({ entityType: AuditEntities.TIME_ENTRY, entityId: entry.id, title: entry.taskDescription }),
    []
  );

  const handleCloseHistory = useCallback(() => setHistoryTarget(null), []);

  const handleCloseEdit = useCallback(() => setEditingEntry(null), []);

  const handleSubmitEdit = useCallback(
    (dto: IUpdateTimeEntryDto) => {
      if (editingEntry) {
        updateEntry({ id: editingEntry.id, ...dto });
      }
    },
    [editingEntry, updateEntry]
  );

  const handleOpenManual = useCallback(() => setIsManualModalOpen(true), []);

  const handleCloseManual = useCallback(() => setIsManualModalOpen(false), []);

  const handleFilterChange = useCallback((value: IPeriodFilterValue) => {
    setFilter((current) => ({ ...value, q: current.q }));
    setPagination((current) => ({ ...current, page: 1 }));
  }, []);

  const handleSearch = useCallback((q: string) => {
    setFilter((current) => ({ ...current, q }));
    setPagination((current) => ({ ...current, page: 1 }));
  }, []);

  const handleResetFilter = useCallback(() => {
    setFilter({});
    setPagination((current) => ({ ...current, page: 1 }));
  }, []);

  const columns = useMemo(
    () => createTimeEntryColumns({ isAdmin, onEdit: handleEdit, onHistory: handleHistory, onDelete: handleDelete }),
    [isAdmin, handleEdit, handleHistory, handleDelete]
  );

  return (
    <div className={`time-entries-widget__wrapper flex! flex-col! gap-5! ${className}`}>
      <RenderEntriesTopBar
        count={total}
        exportParams={searchParams}
        isAddDisabled={activeEmployees.length === 0}
        onAdd={handleOpenManual}
      />

      <PeriodFilter employees={employees} value={filter} onChange={handleFilterChange} onReset={handleResetFilter} />

      <RenderEntriesTable
        entries={entries}
        columns={columns}
        isLoading={isLoading || isFetching}
        search={filter.q ?? ''}
        pagination={toTablePagination(pagination, total, setPagination)}
        onSearch={handleSearch}
      />

      <TimeEntryManualModal
        isOpen={isManualModalOpen}
        employees={activeEmployees}
        isSubmitting={isCreatingManual}
        onClose={handleCloseManual}
        onSubmit={createManual}
      />

      <TimeEntryEditModal
        entry={editingEntry}
        isSubmitting={isUpdating}
        onClose={handleCloseEdit}
        onSubmit={handleSubmitEdit}
      />

      <LazyAuditHistoryDrawer
        target={historyTarget}
        records={history?.items ?? []}
        isLoading={isHistoryLoading}
        onClose={handleCloseHistory}
      />
    </div>
  );
};
