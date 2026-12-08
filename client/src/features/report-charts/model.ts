import { IEmployeeReportSummary, ITimelinePoint } from '@/entities/report';

export const ChartKinds = {
  TIMELINE: 'timeline',
  TOP_EMPLOYEES: 'topEmployees'
} as const;

export type TChartKind = (typeof ChartKinds)[keyof typeof ChartKinds];

export interface IReportChartProps {
  kind: TChartKind;
  timeline: ITimelinePoint[];
  topEmployees: IEmployeeReportSummary[];
  isLoading: boolean;
}

export interface IChartDatum {
  key: string;
  label: string;
  hint: string;
  hours: number;
  seconds: number;
  count: number;
}

export const ChartPalette = {
  SERIES: '#0284c7',
  GRID: '#e2e8f0',
  AXIS_TEXT: '#64748b'
} as const;

export const TOP_EMPLOYEES_LIMIT = 10;
export const TIMELINE_HEIGHT = 280;
export const TOP_ROW_HEIGHT = 36;
export const TOP_MIN_HEIGHT = 160;
export const BAR_MAX_SIZE = 24;
export const BAR_RADIUS_VERTICAL: [number, number, number, number] = [4, 4, 0, 0];
export const BAR_RADIUS_HORIZONTAL: [number, number, number, number] = [0, 4, 4, 0];
export const Y_AXIS_WIDTH = 40;
export const NAME_AXIS_WIDTH = 160;
export const SECONDS_IN_HOUR = 3600;

export const ChartTitles: Record<TChartKind, { title: string; description: string }> = {
  [ChartKinds.TIMELINE]: {
    title: 'Отработанные часы по дням',
    description: 'Сумма завершённых записей за каждый день периода'
  },
  [ChartKinds.TOP_EMPLOYEES]: {
    title: `Топ-${TOP_EMPLOYEES_LIMIT} сотрудников по времени`,
    description: 'Часы за выбранный период, по убыванию'
  }
};
