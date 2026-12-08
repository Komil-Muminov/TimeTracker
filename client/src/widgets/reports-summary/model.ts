import { IReportTotals } from '@/entities/report';
import { IPeriodFilterValue } from '@/features/period-filter';

export interface IReportsWidgetProps {
  className?: string;
}

export type TReportFilterState = IPeriodFilterValue & { department?: string };

export const EMPTY_TOTALS: IReportTotals = {
  employeesCount: 0,
  totalSeconds: 0,
  totalTasks: 0,
  activeCount: 0,
  maxDurationSeconds: 0
};

export const ReportViews = {
  SUMMARY: 'summary',
  DAILY: 'daily'
} as const;

export type TReportView = (typeof ReportViews)[keyof typeof ReportViews];

export const ReportViewOptions = [
  { label: 'По сотрудникам', value: ReportViews.SUMMARY },
  { label: 'По дням', value: ReportViews.DAILY }
];
