import type { TablePaginationConfig } from 'antd';
import { IDailyReportRow } from '@/entities/report';

export interface IReportDailyTableProps {
  rows: IDailyReportRow[];
  isLoading: boolean;
  pagination: TablePaginationConfig | false;
}
