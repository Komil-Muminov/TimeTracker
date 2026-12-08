import { Table } from 'antd';
import React from 'react';
import { dailyReportColumns, getDailyRowKey } from './lib';
import { IReportDailyTableProps } from './model';

export const ReportDailyTable: React.FC<IReportDailyTableProps> = React.memo(({ rows, isLoading, pagination }) => {
  return (
    <Table
      dataSource={rows}
      columns={dailyReportColumns}
      rowKey={getDailyRowKey}
      loading={isLoading}
      pagination={pagination}
      scroll={{ x: 600 }}
      className="report-daily-table__table"
    />
  );
});
