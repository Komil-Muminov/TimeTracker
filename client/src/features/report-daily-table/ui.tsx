import { Table } from 'antd';
import React from 'react';
import { dailyReportColumns, getDailyRowKey } from './lib';
import { IReportDailyTableProps } from './model';

const PAGE_SIZE = 15;

export const ReportDailyTable: React.FC<IReportDailyTableProps> = React.memo(({ rows, isLoading }) => {
  return (
    <Table
      dataSource={rows}
      columns={dailyReportColumns}
      rowKey={getDailyRowKey}
      loading={isLoading}
      pagination={{ pageSize: PAGE_SIZE, showSizeChanger: true }}
      scroll={{ x: 600 }}
      className="report-daily-table__table"
    />
  );
});
