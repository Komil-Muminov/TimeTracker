import { Select, Table, TablePaginationConfig, TableProps } from 'antd';
import type { ColumnsType } from 'antd/es/table';
import React from 'react';
import { ITimeEntry, TTimeEntryStatus } from '@/entities/time-entry';
import { EmptyState, If, SearchInput } from '@/shared/ui';
import { EntryStatusOptions } from '../model';

interface IProps {
  entries: ITimeEntry[];
  columns: ColumnsType<ITimeEntry>;
  isLoading: boolean;
  task: string;
  status?: TTimeEntryStatus;
  pagination: TablePaginationConfig;
  onTaskChange: (value: string) => void;
  onStatusChange: (value?: TTimeEntryStatus) => void;
  onTableChange: NonNullable<TableProps<ITimeEntry>['onChange']>;
}

export const RenderEntriesTable: React.FC<IProps> = ({
  entries,
  columns,
  isLoading,
  task,
  status,
  pagination,
  onTaskChange,
  onStatusChange,
  onTableChange
}) => {
  const isEmpty = !isLoading && entries.length === 0;

  return (
    <div className="time-entries-widget__table-box bg-white! rounded-2xl! border! border-slate-200/80! shadow-xs! overflow-hidden!">
      <div className="time-entries-widget__keys flex! flex-col! sm:flex-row! gap-3! p-4! border-b! border-slate-100!">
        <SearchInput value={task} placeholder="Задача" onChange={onTaskChange} className="sm:max-w-sm!" />
        <Select<TTimeEntryStatus>
          allowClear
          placeholder="Статус"
          value={status}
          options={EntryStatusOptions}
          onChange={onStatusChange}
          className="time-entries-widget__status w-full! sm:w-44!"
        />
      </div>

      <If condition={isEmpty}>
        <EmptyState
          title="Записи не найдены"
          description="По выбранным фильтрам нет зафиксированных записей времени"
        />
      </If>

      <If condition={!isEmpty}>
        <Table
          dataSource={entries}
          columns={columns}
          rowKey="id"
          loading={isLoading}
          pagination={pagination}
          onChange={onTableChange}
          className="time-entries-widget__table"
          scroll={{ x: 700 }}
        />
      </If>
    </div>
  );
};
