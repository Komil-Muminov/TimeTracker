import { useCallback, useMemo, useState } from 'react';
import { ITimeEntry, TTimeEntryStatus } from '@/entities/time-entry';
import { IPeriodFilterValue } from '@/features/period-filter';
import { createTableSortHandler, INITIAL_PAGINATION, IPaginationState, ISortState } from '@/shared/lib';
import { TEntriesFilterState } from './model';

export const useEntriesFilters = () => {
  const [filter, setFilter] = useState<TEntriesFilterState>({});
  const [pagination, setPagination] = useState<IPaginationState>(INITIAL_PAGINATION);
  const [sorting, setSorting] = useState<ISortState>({});

  const resetPage = useCallback(() => setPagination((current) => ({ ...current, page: 1 })), []);

  const updateFilter = useCallback(
    (patch: Partial<TEntriesFilterState>) => {
      setFilter((current) => ({ ...current, ...patch }));
      resetPage();
    },
    [resetPage]
  );

  const handleFilterChange = useCallback(
    (value: IPeriodFilterValue) =>
      updateFilter({ employeeId: value.employeeId, startDate: value.startDate, endDate: value.endDate }),
    [updateFilter]
  );

  const handleTaskChange = useCallback((task: string) => updateFilter({ task }), [updateFilter]);

  const handleStatusChange = useCallback((status?: TTimeEntryStatus) => updateFilter({ status }), [updateFilter]);

  const handleResetFilter = useCallback(() => {
    setFilter({});
    resetPage();
  }, [resetPage]);

  const handleTableChange = useMemo(
    () =>
      createTableSortHandler<ITimeEntry>((next) => {
        setSorting(next);
        resetPage();
      }),
    [resetPage]
  );

  const keyParams = useMemo(
    () => ({
      employeeId: filter.employeeId,
      startDate: filter.startDate,
      endDate: filter.endDate,
      task: filter.task,
      status: filter.status
    }),
    [filter]
  );

  return {
    filter,
    pagination,
    sorting,
    keyParams,
    setPagination,
    handleFilterChange,
    handleTaskChange,
    handleStatusChange,
    handleResetFilter,
    handleTableChange
  };
};
