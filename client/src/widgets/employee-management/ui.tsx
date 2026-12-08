import { UserAddOutlined } from '@ant-design/icons';
import { App, Button, Spin } from 'antd';
import React, { useCallback, useState } from 'react';
import { ICreateEmployeeDto, IEmployee, IUpdateEmployeeDto } from '@/entities/employee';
import { EmployeeFormModal, IEmployeeFormValues } from '@/features/employee-form';
import { useGetQuery, useMutationQuery } from '@/shared/api';
import { ApiRoutes, CacheKeys } from '@/shared/config';
import { EmptyState, If } from '@/shared/ui';
import { toCreateEmployeeDto, toUpdateEmployeeDto } from './lib';
import { IEmployeeManagementProps, TUpdateEmployeeVariables } from './model';
import { RenderEmployeesGrid, RenderEmployeesHeader } from './ui/renderJSX';

export const EmployeeManagementWidget: React.FC<IEmployeeManagementProps> = ({ className = '' }) => {
  const { message } = App.useApp();
  const [isModalOpen, setIsModalOpen] = useState(false);
  const [editingEmployee, setEditingEmployee] = useState<IEmployee | null>(null);

  const { data: employees = [], isLoading } = useGetQuery<IEmployee[]>({
    key: CacheKeys.EMPLOYEES,
    url: ApiRoutes.EMPLOYEES_SEARCH
  });

  const { mutate: createEmployee, isPending: isCreating } = useMutationQuery<IEmployee, ICreateEmployeeDto>({
    url: ApiRoutes.EMPLOYEES_CREATE,
    method: 'POST',
    invalidateKeys: [CacheKeys.EMPLOYEES, CacheKeys.REPORTS_SUMMARY],
    onSuccess: (data) => {
      message.success(`Сотрудник ${data.name} успешно добавлен!`);
      setIsModalOpen(false);
    },
    onError: (err) => message.error(err.message || 'Ошибка добавления сотрудника')
  });

  const { mutate: updateEmployee, isPending: isUpdating } = useMutationQuery<IEmployee, TUpdateEmployeeVariables>({
    url: ({ id }) => ApiRoutes.EMPLOYEES_UPDATE(id),
    method: 'PATCH',
    invalidateKeys: [CacheKeys.EMPLOYEES, CacheKeys.TIME_ENTRIES, CacheKeys.ACTIVE_TIMERS, CacheKeys.REPORTS_SUMMARY],
    onSuccess: (data) => {
      message.success(`Данные сотрудника ${data.name} сохранены`);
      setIsModalOpen(false);
    },
    onError: (err) => message.error(err.message || 'Ошибка сохранения сотрудника')
  });

  const { mutate: deleteEmployee } = useMutationQuery<void, string>({
    url: (id) => ApiRoutes.EMPLOYEES_DELETE(id),
    method: 'DELETE',
    invalidateKeys: [CacheKeys.EMPLOYEES, CacheKeys.ACTIVE_TIMERS, CacheKeys.TIME_ENTRIES, CacheKeys.REPORTS_SUMMARY],
    onSuccess: () => message.success('Сотрудник удален'),
    onError: (err) => message.error(err.message || 'Ошибка удаления сотрудника')
  });

  const handleOpenCreate = useCallback(() => {
    setEditingEmployee(null);
    setIsModalOpen(true);
  }, []);

  const handleOpenEdit = useCallback((employee: IEmployee) => {
    setEditingEmployee(employee);
    setIsModalOpen(true);
  }, []);

  const handleCloseModal = useCallback(() => {
    setIsModalOpen(false);
  }, []);

  const handleDelete = useCallback((id: string) => deleteEmployee(id), [deleteEmployee]);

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
      <RenderEmployeesHeader count={employees.length} onAdd={handleOpenCreate} />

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
        <RenderEmployeesGrid employees={employees} onEdit={handleOpenEdit} onDelete={handleDelete} />
      </If>

      <EmployeeFormModal
        isOpen={isModalOpen}
        isSubmitting={isCreating || isUpdating}
        employee={editingEmployee}
        onClose={handleCloseModal}
        onSubmit={handleSubmit}
      />
    </div>
  );
};
