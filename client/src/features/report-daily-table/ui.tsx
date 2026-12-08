import { Table } from 'antd';
import React, { useMemo } from 'react';
import { createDailyReportColumns, getDailyRowKey } from './lib';
import { IReportDailyTableProps } from './model';

export const ReportDailyTable: React.FC<IReportDailyTableProps> = React.memo(({ rows, isLoading, pagination, sorting, onTableChange }) => {
  const columns = useMemo(() => createDailyReportColumns(sorting), [sorting]);

  return (
    <Table
      dataSource={rows}
      columns={columns}
      rowKey={getDailyRowKey}
      loading={isLoading}
      pagination={pagination}
      onChange={onTableChange}
      scroll={{ x: 600 }}
      className="report-daily-table__table"
    />
  );
});
