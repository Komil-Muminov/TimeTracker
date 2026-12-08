import { useCallback, useMemo, useState } from 'react';
import { INITIAL_PAGINATION, IPaginationState } from '@/shared/lib';
import {
  DEFAULT_EMPLOYEE_SORT,
  EmployeeSortOptions,
  EmployeeVisibility,
  IEmployeeKeys,
  TEmployeeKey,
  TEmployeeVisibility
} from './model';

export const useEmployeeFilters = () => {
  const [visibility, setVisibility] = useState<TEmployeeVisibility>(EmployeeVisibility.ACTIVE);
  const [keys, setKeys] = useState<IEmployeeKeys>({});
  const [sortValue, setSortValue] = useState(DEFAULT_EMPLOYEE_SORT);
  const [pagination, setPagination] = useState<IPaginationState>(INITIAL_PAGINATION);

  const resetPage = useCallback(() => setPagination((current) => ({ ...current, page: 1 })), []);

  const handleVisibilityChange = useCallback(
    (value: TEmployeeVisibility) => {
      setVisibility(value);
      resetPage();
    },
    [resetPage]
  );

  const handleKeyChange = useCallback(
    (key: TEmployeeKey, value: string) => {
      setKeys((current) => ({ ...current, [key]: value }));
      resetPage();
    },
    [resetPage]
  );

  const handleSortChange = useCallback(
    (value: string) => {
      setSortValue(value);
      resetPage();
    },
    [resetPage]
  );

  const handlePageChange = useCallback(
    (page: number, pageSize: number) =>
      setPagination((current) => ({ page: pageSize === current.pageSize ? page : 1, pageSize })),
    []
  );

  const params = useMemo(
    () => ({
      ...keys,
      ...EmployeeSortOptions.find((option) => option.value === sortValue)?.sort,
      includeInactive: visibility === EmployeeVisibility.ALL,
      page: pagination.page,
      pageSize: pagination.pageSize
    }),
    [keys, sortValue, visibility, pagination]
  );

  return {
    visibility,
    keys,
    sortValue,
    pagination,
    params,
    setPagination,
    handleVisibilityChange,
    handleKeyChange,
    handleSortChange,
    handlePageChange
  };
};
