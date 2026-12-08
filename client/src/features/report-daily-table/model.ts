import type { TablePaginationConfig, TableProps } from 'antd';
import { IDailyReportRow } from '@/entities/report';
import { ISortState } from '@/shared/lib';

export interface IReportDailyTableProps {
  rows: IDailyReportRow[];
  isLoading: boolean;
  pagination: TablePaginationConfig | false;
  sorting: ISortState;
  onTableChange?: TableProps<IDailyReportRow>['onChange'];
}
