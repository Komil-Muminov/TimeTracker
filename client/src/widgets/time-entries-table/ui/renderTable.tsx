import { Table, TablePaginationConfig } from 'antd';
import type { ColumnsType } from 'antd/es/table';
import React from 'react';
import { ITimeEntry } from '@/entities/time-entry';
import { EmptyState, If, SearchInput } from '@/shared/ui';

interface IProps {
  entries: ITimeEntry[];
  columns: ColumnsType<ITimeEntry>;
  isLoading: boolean;
  search: string;
  pagination: TablePaginationConfig;
  onSearch: (value: string) => void;
}

export const RenderEntriesTable: React.FC<IProps> = ({ entries, columns, isLoading, search, pagination, onSearch }) => {
  const isEmpty = !isLoading && entries.length === 0;

  return (
    <div className="time-entries-widget__table-box bg-white! rounded-2xl! border! border-slate-200/80! shadow-xs! overflow-hidden!">
      <div className="time-entries-widget__search p-4! border-b! border-slate-100!">
        <SearchInput
          value={search}
          placeholder="Поиск по задаче или сотруднику"
          onChange={onSearch}
          className="max-w-md!"
        />
      </div>

      <If condition={isEmpty}>
        <EmptyState
          title="Записи не найдены"
          description="По выбранному периоду, сотруднику или запросу нет зафиксированных записей времени"
        />
      </If>

      <If condition={!isEmpty}>
        <Table
          dataSource={entries}
          columns={columns}
          rowKey="id"
          loading={isLoading}
          pagination={pagination}
          className="time-entries-widget__table"
          scroll={{ x: 700 }}
        />
      </If>
    </div>
  );
};
