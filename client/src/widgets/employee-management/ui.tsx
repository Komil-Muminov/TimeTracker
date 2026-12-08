import { App } from 'antd';
import React, { useCallback, useEffect, useState } from 'react';
import { AuditEntities, IAuditRecord, IAuditTarget } from '@/entities/audit';
import { ICreateEmployeeDto, IEmployee, IUpdateEmployeeDto } from '@/entities/employee';
import { EmployeeFormModal, IEmployeeFormValues } from '@/features/employee-form';
import { LazyAuditHistoryDrawer } from '@/features/audit-history-drawer';
import { IPage, useGetQuery, useMutationQuery } from '@/shared/api';
import { ApiRoutes, CacheKeys } from '@/shared/config';
import { clampPage, INITIAL_PAGINATION, IPaginationState, MAX_PAGE_SIZE } from '@/shared/lib';
import { toCreateEmployeeDto, toUpdateEmployeeDto } from './lib';
import {
  CREATE_CACHE_KEYS,
  EmployeeVisibility,
  IEmployeeManagementProps,
  STATUS_CACHE_KEYS,
  TEmployeeVisibility,
  TUpdateEmployeeVariables,
  UPDATE_CACHE_KEYS
} from './model';
import { RenderEmployeesBody } from './ui/renderBody';
import { RenderEmployeesHeader } from './ui/renderJSX';

export const EmployeeManagementWidget: React.FC<IEmployeeManagementProps> = ({ className = '' }) => {
  const { message } = App.useApp();
  const [isModalOpen, setIsModalOpen] = useState(false);
  const [editingEmployee, setEditingEmployee] = useState<IEmployee | null>(null);
  const [historyTarget, setHistoryTarget] = useState<IAuditTarget | null>(null);
  const [visibility, setVisibility] = useState<TEmployeeVisibility>(EmployeeVisibility.ACTIVE);
  const [search, setSearch] = useState('');
  const [pagination, setPagination] = useState<IPaginationState>(INITIAL_PAGINATION);

  const { data: employeesPage, isLoading, isFetching } = useGetQuery<IPage<IEmployee>>({
    key: CacheKeys.EMPLOYEES,
    url: ApiRoutes.EMPLOYEES_SEARCH,
    params: {
      includeInactive: visibility === EmployeeVisibility.ALL,
      q: search,
      page: pagination.page,
      pageSize: pagination.pageSize
    },
    options: { placeholderData: (previous) => previous }
  });

  const employees = employeesPage?.items ?? [];
  const total = employeesPage?.total ?? 0;

  useEffect(() => {
    setPagination((current) => clampPage(current, employeesPage?.total));
  }, [employeesPage?.total]);

  const { data: history, isLoading: isHistoryLoading } = useGetQuery<IPage<IAuditRecord>>({
    key: CacheKeys.AUDIT,
    url: ApiRoutes.AUDIT_SEARCH,
    params: { entityType: historyTarget?.entityType, entityId: historyTarget?.entityId, pageSize: MAX_PAGE_SIZE },
    enabled: Boolean(historyTarget)
  });

  const { mutate: createEmployee, isPending: isCreating } = useMutationQuery<IEmployee, ICreateEmployeeDto>({
    url: ApiRoutes.EMPLOYEES_CREATE,
    method: 'POST',
    invalidateKeys: CREATE_CACHE_KEYS,
    onSuccess: (data) => {
      message.success(`Сотрудник ${data.name} успешно добавлен!`);
      setIsModalOpen(false);
    },
    onError: (err) => message.error(err.message || 'Ошибка добавления сотрудника')
  });

  const { mutate: updateEmployee, isPending: isUpdating } = useMutationQuery<IEmployee, TUpdateEmployeeVariables>({
    url: ({ id }) => ApiRoutes.EMPLOYEES_UPDATE(id),
    method: 'PATCH',
    invalidateKeys: UPDATE_CACHE_KEYS,
    onSuccess: (data) => {
      message.success(`Данные сотрудника ${data.name} сохранены`);
      setIsModalOpen(false);
    },
    onError: (err) => message.error(err.message || 'Ошибка сохранения сотрудника')
  });

  const { mutate: deactivateEmployee } = useMutationQuery<IEmployee, string>({
    url: (id) => ApiRoutes.EMPLOYEES_DEACTIVATE(id),
    method: 'PATCH',
    invalidateKeys: STATUS_CACHE_KEYS,
    onSuccess: (data) => message.success(`Сотрудник ${data.name} деактивирован`),
    onError: (err) => message.error(err.message || 'Ошибка деактивации сотрудника')
  });

  const { mutate: activateEmployee } = useMutationQuery<IEmployee, string>({
    url: (id) => ApiRoutes.EMPLOYEES_ACTIVATE(id),
    method: 'PATCH',
    invalidateKeys: STATUS_CACHE_KEYS,
    onSuccess: (data) => message.success(`Сотрудник ${data.name} снова активен`),
    onError: (err) => message.error(err.message || 'Ошибка активации сотрудника')
  });

  const handleOpenCreate = useCallback(() => {
    setEditingEmployee(null);
    setIsModalOpen(true);
  }, []);

  const handleOpenEdit = useCallback((employee: IEmployee) => {
    setEditingEmployee(employee);
    setIsModalOpen(true);
  }, []);

  const handleHistory = useCallback(
    (employee: IEmployee) =>
      setHistoryTarget({ entityType: AuditEntities.EMPLOYEE, entityId: employee.id, title: employee.name }),
    []
  );

  const handleCloseHistory = useCallback(() => setHistoryTarget(null), []);

  const handleCloseModal = useCallback(() => {
    setIsModalOpen(false);
  }, []);

  const handleDeactivate = useCallback((id: string) => deactivateEmployee(id), [deactivateEmployee]);

  const handleActivate = useCallback((id: string) => activateEmployee(id), [activateEmployee]);

  const handleVisibilityChange = useCallback((value: TEmployeeVisibility) => {
    setVisibility(value);
    setPagination((current) => ({ ...current, page: 1 }));
  }, []);

  const handleSearch = useCallback((value: string) => {
    setSearch(value);
    setPagination((current) => ({ ...current, page: 1 }));
  }, []);

  const handlePageChange = useCallback(
    (page: number, pageSize: number) =>
      setPagination((current) => ({ page: pageSize === current.pageSize ? page : 1, pageSize })),
    []
  );

  const handleSubmit = useCallback(
    (values: IEmployeeFormValues) => {
      if (editingEmployee) {
        const dto: IUpdateEmployeeDto = toUpdateEmployeeDto(values);
        updateEmployee({ id: editingEmployee.id, ...dto });
        return;
      }
      createEmployee(toCreateEmployeeDto(values));
    },
    [editingEmployee, updateEmployee, createEmployee]
  );

  return (
    <div className={`employee-management__container flex! flex-col! gap-6! ${className}`}>
      <RenderEmployeesHeader
        count={total}
        visibility={visibility}
        onVisibilityChange={handleVisibilityChange}
        onAdd={handleOpenCreate}
      />

      <RenderEmployeesBody
        employees={employees}
        total={total}
        isLoading={isLoading || isFetching}
        search={search}
        pagination={pagination}
        onSearch={handleSearch}
        onPageChange={handlePageChange}
        onAdd={handleOpenCreate}
        onEdit={handleOpenEdit}
        onHistory={handleHistory}
        onDeactivate={handleDeactivate}
        onActivate={handleActivate}
      />

      <EmployeeFormModal
        isOpen={isModalOpen}
        isSubmitting={isCreating || isUpdating}
        employee={editingEmployee}
        onClose={handleCloseModal}
        onSubmit={handleSubmit}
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
