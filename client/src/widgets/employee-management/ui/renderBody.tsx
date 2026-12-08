import { UserAddOutlined } from '@ant-design/icons';
import { Button, Pagination, Spin } from 'antd';
import React from 'react';
import { IEmployee } from '@/entities/employee';
import { IPaginationState, PAGE_SIZE_OPTIONS } from '@/shared/lib';
import { EmptyState, If, SearchInput } from '@/shared/ui';
import { RenderEmployeesGrid } from './renderJSX';

interface IProps {
  employees: IEmployee[];
  total: number;
  isLoading: boolean;
  search: string;
  pagination: IPaginationState;
  onSearch: (value: string) => void;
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
  search,
  pagination,
  onSearch,
  onPageChange,
  onAdd,
  ...gridHandlers
}) => {
  const isEmpty = !isLoading && employees.length === 0;
  const isSearching = search.length > 0;

  return (
    <div className="employee-management__body flex! flex-col! gap-4!">
      <SearchInput
        value={search}
        placeholder="Поиск по ФИО, должности, отделу или логину"
        onChange={onSearch}
        className="max-w-md!"
      />

      <If condition={isLoading}>
        <div className="employee-management__loader flex! justify-center! py-16!">
          <Spin size="large" />
        </div>
      </If>

      <If condition={isEmpty && isSearching}>
        <EmptyState title="Никого не нашли" description="Попробуйте изменить запрос или показать всех сотрудников" />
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
