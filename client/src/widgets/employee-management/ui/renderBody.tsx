import { UserAddOutlined } from '@ant-design/icons';
import { Button, Pagination, Select, Spin } from 'antd';
import React from 'react';
import { IEmployee } from '@/entities/employee';
import { IPaginationState, PAGE_SIZE_OPTIONS } from '@/shared/lib';
import { EmptyState, If, SearchInput } from '@/shared/ui';
import { EmployeeKeyFields, EmployeeSortOptions, IEmployeeKeys, TEmployeeKey } from '../model';
import { RenderEmployeesGrid } from './renderJSX';

interface IProps {
  employees: IEmployee[];
  total: number;
  isLoading: boolean;
  keys: IEmployeeKeys;
  sortValue: string;
  pagination: IPaginationState;
  onKeyChange: (key: TEmployeeKey, value: string) => void;
  onSortChange: (value: string) => void;
  onPageChange: (page: number, pageSize: number) => void;
  onAdd: () => void;
  onEdit: (employee: IEmployee) => void;
  onHistory: (employee: IEmployee) => void;
  onDeactivate: (id: string) => void;
  onActivate: (id: string) => void;
}

export const RenderEmployeesBody: React.FC<IProps> = ({
  employees,
  total,
  isLoading,
  keys,
  sortValue,
  pagination,
  onKeyChange,
  onSortChange,
  onPageChange,
  onAdd,
  ...gridHandlers
}) => {
  const isEmpty = !isLoading && employees.length === 0;
  const isSearching = Object.values(keys).some((value) => Boolean(value));

  return (
    <div className="employee-management__body flex! flex-col! gap-4!">
      <div className="employee-management__keys grid! grid-cols-1! sm:grid-cols-2! xl:grid-cols-5! gap-3!">
        {EmployeeKeyFields.map((field) => (
          <SearchInput
            key={field.key}
            value={keys[field.key] ?? ''}
            placeholder={field.placeholder}
            onChange={(value) => onKeyChange(field.key, value)}
          />
        ))}
        <Select
          value={sortValue}
          options={EmployeeSortOptions}
          onChange={onSortChange}
          className="employee-management__sort w-full!"
        />
      </div>

      <If condition={isLoading}>
        <div className="employee-management__loader flex! justify-center! py-16!">
          <Spin size="large" />
        </div>
      </If>

      <If condition={isEmpty && isSearching}>
        <EmptyState title="Никого не нашли" description="Попробуйте изменить фильтры или показать всех сотрудников" />
      </If>

      <If condition={isEmpty && !isSearching}>
        <EmptyState
          title="Сотрудников пока нет"
          description="Добавьте первого сотрудника, чтобы начать отслеживание рабочего времени"
          action={
            <Button type="primary" icon={<UserAddOutlined />} onClick={onAdd} className="bg-sky-600! mt-3!">
              Добавить первого сотрудника
            </Button>
          }
        />
      </If>

      <If condition={!isLoading && !isEmpty}>
        <RenderEmployeesGrid employees={employees} {...gridHandlers} />
        <div className="employee-management__pagination flex! justify-end!">
          <Pagination
            current={pagination.page}
            pageSize={pagination.pageSize}
            total={total}
            showSizeChanger
            pageSizeOptions={PAGE_SIZE_OPTIONS}
            showTotal={(count) => `Всего: ${count}`}
            onChange={onPageChange}
          />
        </div>
      </If>
    </div>
  );
};
