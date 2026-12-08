import { App, Table } from 'antd';
import React, { Suspense, useCallback, useMemo, useState } from 'react';
import { AuditEntities, IAuditRecord, IAuditTarget } from '@/entities/audit';
import { IEmployee } from '@/entities/employee';
import { ICreateManualEntryDto, ITimeEntry, IUpdateTimeEntryDto } from '@/entities/time-entry';
import { isAdminUser, useCurrentUser } from '@/entities/user';
import { IPeriodFilterValue, PeriodFilter } from '@/features/period-filter';
import { TimeEntryEditModal } from '@/features/time-entry-edit';
import { TimeEntryManualModal } from '@/features/time-entry-manual';
import { useGetQuery, useMutationQuery } from '@/shared/api';
import { ApiRoutes, CacheKeys } from '@/shared/config';
import { EmptyState, If } from '@/shared/ui';
import { createTimeEntryColumns } from './lib';
import { ITimeEntriesWidgetProps, TEntriesFilterState, TUpdateEntryVariables } from './model';
import { RenderEntriesTopBar } from './ui/renderJSX';

const AuditHistoryDrawer = React.lazy(() =>
  import('@/features/audit-history-drawer').then((module) => ({ default: module.AuditHistoryDrawer }))
);

const ENTRY_CACHE_KEYS = [CacheKeys.TIME_ENTRIES, CacheKeys.ACTIVE_TIMERS, CacheKeys.REPORTS_SUMMARY, CacheKeys.REPORTS_DAILY, CacheKeys.AUDIT];

export const TimeEntriesWidget: React.FC<ITimeEntriesWidgetProps> = ({ className = '' }) => {
  const { message } = App.useApp();
  const isAdmin = isAdminUser(useCurrentUser());
  const [filter, setFilter] = useState<TEntriesFilterState>({});
  const [isManualModalOpen, setIsManualModalOpen] = useState(false);
  const [editingEntry, setEditingEntry] = useState<ITimeEntry | null>(null);
  const [historyTarget, setHistoryTarget] = useState<IAuditTarget | null>(null);

  const { data: history = [], isLoading: isHistoryLoading } = useGetQuery<IAuditRecord[]>({
    key: CacheKeys.AUDIT,
    url: ApiRoutes.AUDIT_SEARCH,
    params: { entityType: historyTarget?.entityType, entityId: historyTarget?.entityId },
    enabled: Boolean(historyTarget)
  });

  const { data: employees = [] } = useGetQuery<IEmployee[]>({
    key: CacheKeys.EMPLOYEES,
    url: ApiRoutes.EMPLOYEES_SEARCH,
    params: { includeInactive: true }
  });

  const activeEmployees = useMemo(() => employees.filter((employee) => employee.isActive), [employees]);

  const searchParams = useMemo(
    () => ({ employeeId: filter.employeeId, startDate: filter.startDate, endDate: filter.endDate }),
    [filter]
  );

  const { data: entries = [], isLoading } = useGetQuery<ITimeEntry[]>({
    key: [CacheKeys.TIME_ENTRIES, filter],
    url: ApiRoutes.TIME_ENTRIES_SEARCH,
    params: searchParams
  });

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

  const handleFilterChange = useCallback((value: IPeriodFilterValue) => setFilter(value), []);

  const handleResetFilter = useCallback(() => setFilter({}), []);

  const columns = useMemo(
    () => createTimeEntryColumns({ isAdmin, onEdit: handleEdit, onHistory: handleHistory, onDelete: handleDelete }),
    [isAdmin, handleEdit, handleHistory, handleDelete]
  );

  return (
    <div className={`time-entries-widget__wrapper flex! flex-col! gap-5! ${className}`}>
      <RenderEntriesTopBar
        count={entries.length}
        exportParams={searchParams}
        isAddDisabled={activeEmployees.length === 0}
        onAdd={handleOpenManual}
      />

      <PeriodFilter employees={employees} value={filter} onChange={handleFilterChange} onReset={handleResetFilter} />

      <div className="time-entries-widget__table-box bg-white! rounded-2xl! border! border-slate-200/80! shadow-xs! overflow-hidden!">
        <If condition={!isLoading && entries.length === 0}>
          <EmptyState
            title="Записи не найдены"
            description="За выбранный период или сотрудника нет зафиксированных записей времени"
          />
        </If>

        <If condition={isLoading || entries.length > 0}>
          <Table
            dataSource={entries}
            columns={columns}
            rowKey="id"
            loading={isLoading}
            pagination={{ pageSize: 8, showSizeChanger: true }}
            className="time-entries-widget__table"
            scroll={{ x: 700 }}
          />
        </If>
      </div>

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

      <If condition={historyTarget}>
        <Suspense>
          <AuditHistoryDrawer
            target={historyTarget}
            records={history}
            isLoading={isHistoryLoading}
            onClose={handleCloseHistory}
          />
        </Suspense>
      </If>
    </div>
  );
};
