import { IPeriodFilterValue } from '@/features/period-filter';

export interface IReportsWidgetProps {
  className?: string;
}

export type TReportFilterState = IPeriodFilterValue;

export interface IReportTotals {
  totalSeconds: number;
  totalTasks: number;
  activeCount: number;
}

export const ReportViews = {
  SUMMARY: 'summary',
  DAILY: 'daily'
} as const;

export type TReportView = (typeof ReportViews)[keyof typeof ReportViews];

export const ReportViewOptions = [
  { label: 'По сотрудникам', value: ReportViews.SUMMARY },
  { label: 'По дням', value: ReportViews.DAILY }
];
