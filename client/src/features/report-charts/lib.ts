import { IEmployeeReportSummary, ITimelinePoint } from '@/entities/report';
import { IChartDatum, SECONDS_IN_HOUR } from './model';

const SHORT_DAY = new Intl.DateTimeFormat('ru-RU', { day: '2-digit', month: '2-digit' });
const LONG_DAY = new Intl.DateTimeFormat('ru-RU', { day: 'numeric', month: 'long', weekday: 'short' });

const parseDay = (day: string): Date | null => {
  const [year, month, date] = day.split('-').map(Number);
  return year && month && date ? new Date(year, month - 1, date) : null;
};

export const toHours = (seconds: number): number => Math.round((seconds / SECONDS_IN_HOUR) * 10) / 10;

export const formatHoursTick = (value: number): string => `${value} ч`;

export const toTimelineData = (points: ITimelinePoint[]): IChartDatum[] =>
  points.map((point) => {
    const date = parseDay(point.day);
    return {
      key: point.day,
      label: date ? SHORT_DAY.format(date) : point.day,
      hint: date ? LONG_DAY.format(date) : point.day,
      hours: toHours(point.totalDurationSeconds),
      seconds: point.totalDurationSeconds,
      count: point.entriesCount
    };
  });

export const toTopEmployeesData = (rows: IEmployeeReportSummary[], limit: number): IChartDatum[] =>
  rows
    .filter((row) => row.totalDurationSeconds > 0)
    .slice(0, limit)
    .map((row) => ({
      key: row.employeeId,
      label: row.employeeName,
      hint: row.position,
      hours: toHours(row.totalDurationSeconds),
      seconds: row.totalDurationSeconds,
      count: row.completedTasksCount
    }));
