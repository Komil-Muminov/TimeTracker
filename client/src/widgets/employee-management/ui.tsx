import { UserAddOutlined } from '@ant-design/icons';
import { App, Button, Spin } from 'antd';
import React, { Suspense, useCallback, useState } from 'react';
import { AuditEntities, IAuditRecord, IAuditTarget } from '@/entities/audit';
import { ICreateEmployeeDto, IEmployee, IUpdateEmployeeDto } from '@/entities/employee';
import { EmployeeFormModal, IEmployeeFormValues } from '@/features/employee-form';
import { useGetQuery, useMutationQuery } from '@/shared/api';
import { ApiRoutes, CacheKeys } from '@/shared/config';
import { EmptyState, If } from '@/shared/ui';
import { toCreateEmployeeDto, toUpdateEmployeeDto } from './lib';
import {
  EmployeeVisibility,
  IEmployeeManagementProps,
  STATUS_CACHE_KEYS,
  TEmployeeVisibility,
  TUpdateEmployeeVariables
} from './model';
import { RenderEmployeesGrid, RenderEmployeesHeader } from './ui/renderJSX';

const AuditHistoryDrawer = React.lazy(() =>
  import('@/features/audit-history-drawer').then((module) => ({ default: module.AuditHistoryDrawer }))
);

export const EmployeeManagementWidget: React.FC<IEmployeeManagementProps> = ({ className = '' }) => {
  const { message } = App.useApp();
  const [isModalOpen, setIsModalOpen] = useState(false);
  const [editingEmployee, setEditingEmployee] = useState<IEmployee | null>(null);
  const [historyTarget, setHistoryTarget] = useState<IAuditTarget | null>(null);
  const [visibility, setVisibility] = useState<TEmployeeVisibility>(EmployeeVisibility.ACTIVE);

  const { data: employees = [], isLoading } = useGetQuery<IEmployee[]>({
    key: CacheKeys.EMPLOYEES,
    url: ApiRoutes.EMPLOYEES_SEARCH,
    params: { includeInactive: visibility === EmployeeVisibility.ALL }
  });

  const { data: history = [], isLoading: isHistoryLoading } = useGetQuery<IAuditRecord[]>({
    key: CacheKeys.AUDIT,
    url: ApiRoutes.AUDIT_SEARCH,
    params: { entityType: historyTarget?.entityType, entityId: historyTarget?.entityId },
    enabled: Boolean(historyTarget)
  });

  const { mutate: createEmployee, isPending: isCreating } = useMutationQuery<IEmployee, ICreateEmployeeDto>({
    url: ApiRoutes.EMPLOYEES_CREATE,
    method: 'POST',
    invalidateKeys: [CacheKeys.EMPLOYEES, CacheKeys.REPORTS_SUMMARY, CacheKeys.REPORTS_DAILY, CacheKeys.AUDIT],
    onSuccess: (data) => {
      message.success(`Сотрудник ${data.name} успешно добавлен!`);
      setIsModalOpen(false);
    },
    onError: (err) => message.error(err.message || 'Ошибка добавления сотрудника')
  });

  const { mutate: updateEmployee, isPending: isUpdating } = useMutationQuery<IEmployee, TUpdateEmployeeVariables>({
    url: ({ id }) => ApiRoutes.EMPLOYEES_UPDATE(id),
    method: 'PATCH',
    invalidateKeys: [CacheKeys.EMPLOYEES, CacheKeys.TIME_ENTRIES, CacheKeys.ACTIVE_TIMERS, CacheKeys.REPORTS_SUMMARY, CacheKeys.REPORTS_DAILY, CacheKeys.AUDIT],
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

  const handleVisibilityChange = useCallback((value: TEmployeeVisibility) => setVisibility(value), []);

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
        count={employees.length}
        visibility={visibility}
        onVisibilityChange={handleVisibilityChange}
        onAdd={handleOpenCreate}
      />

      <If condition={isLoading}>
        <div className="employee-management__loader flex! justify-center! py-16!">
          <Spin size="large" />
        </div>
      </If>

      <If condition={!isLoading && employees.length === 0}>
        <EmptyState
          title="Сотрудников пока нет"
          description="Добавьте первого сотрудника, чтобы начать отслеживание рабочего времени"
          action={
            <Button type="primary" icon={<UserAddOutlined />} onClick={handleOpenCreate} className="bg-sky-600! mt-3!">
              Добавить первого сотрудника
            </Button>
          }
        />
      </If>

      <If condition={!isLoading && employees.length > 0}>
        <RenderEmployeesGrid
          employees={employees}
          onEdit={handleOpenEdit}
          onHistory={handleHistory}
          onDeactivate={handleDeactivate}
          onActivate={handleActivate}
        />
      </If>

      <EmployeeFormModal
        isOpen={isModalOpen}
        isSubmitting={isCreating || isUpdating}
        employee={editingEmployee}
        onClose={handleCloseModal}
        onSubmit={handleSubmit}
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
