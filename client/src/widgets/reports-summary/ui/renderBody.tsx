import { Table, TablePaginationConfig, TableProps } from 'antd';
import type { ColumnsType } from 'antd/es/table';
import React from 'react';
import { IDailyReportRow, IEmployeeReportSummary } from '@/entities/report';
import { ReportDailyTable } from '@/features/report-daily-table';
import { ISortState } from '@/shared/lib';
import { EmptyState, If, SearchInput } from '@/shared/ui';

interface IProps {
  isDailyView: boolean;
  hasPeriod: boolean;
  department: string;
  sorting: ISortState;
  reports: IEmployeeReportSummary[];
  columns: ColumnsType<IEmployeeReportSummary>;
  isReportLoading: boolean;
  isReportEmpty: boolean;
  reportPagination: TablePaginationConfig;
  dailyRows: IDailyReportRow[];
  isDailyLoading: boolean;
  isDailyEmpty: boolean;
  dailyPagination: TablePaginationConfig;
  onSearch: (value: string) => void;
  onTableChange: NonNullable<TableProps<object>['onChange']>;
}

export const RenderReportsBody: React.FC<IProps> = ({
  isDailyView,
  hasPeriod,
  department,
  sorting,
  reports,
  columns,
  isReportLoading,
  isReportEmpty,
  reportPagination,
  dailyRows,
  isDailyLoading,
  isDailyEmpty,
  dailyPagination,
  onSearch,
  onTableChange
}) => {
  return (
    <div className="reports-widget__body flex! flex-col! gap-4!">
      <SearchInput
        value={department}
        placeholder="Отдел"
        onChange={onSearch}
        className="max-w-md!"
      />

      <div className="reports-widget__table-box bg-white! rounded-2xl! border! border-slate-200/80! shadow-xs! overflow-hidden!">
        <If condition={!isDailyView && isReportEmpty}>
          <EmptyState
            title="Пустой отчёт"
            description="По выбранным условиям нет данных об отработанных часах. Попробуйте изменить период, поиск или сбросить фильтр."
          />
        </If>

        <If condition={!isDailyView && !isReportEmpty}>
          <Table
            dataSource={reports}
            columns={columns}
            rowKey="employeeId"
            loading={isReportLoading}
            pagination={reportPagination}
            onChange={onTableChange}
            scroll={{ x: 700 }}
          />
        </If>

        <If condition={isDailyView && !hasPeriod}>
          <EmptyState
            title="Выберите период"
            description="Детализация по дням строится для конкретного диапазона дат — укажите начало и конец периода в фильтре."
          />
        </If>

        <If condition={isDailyView && hasPeriod && isDailyEmpty}>
          <EmptyState title="Нет данных по дням" description="За выбранный период нет завершённых записей времени." />
        </If>

        <If condition={isDailyView && hasPeriod && !isDailyEmpty}>
          <ReportDailyTable
            rows={dailyRows}
            isLoading={isDailyLoading}
            pagination={dailyPagination}
            sorting={sorting}
            onTableChange={onTableChange}
          />
        </If>
      </div>
    </div>
  );
};
