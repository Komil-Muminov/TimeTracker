import { IDailyReportRow } from '@/entities/report';

export interface IReportDailyTableProps {
  rows: IDailyReportRow[];
  isLoading: boolean;
}
