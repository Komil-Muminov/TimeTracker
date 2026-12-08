export interface IEmployeeReportSummary {
  employeeId: string;
  employeeName: string;
  position: string;
  department: string;
  totalDurationSeconds: number;
  completedTasksCount: number;
  hasActiveTimer: boolean;
  isActive: boolean;
}

export interface IDailyReportRow {
  employeeId: string;
  employeeName: string;
  day: string;
  totalDurationSeconds: number;
  entriesCount: number;
}

export interface IReportTotals {
  employeesCount: number;
  totalSeconds: number;
  totalTasks: number;
  activeCount: number;
  maxDurationSeconds: number;
}

export interface ISummaryReport {
  items: IEmployeeReportSummary[];
  total: number;
  page: number;
  pageSize: number;
  totals: IReportTotals;
}

export interface ITimelinePoint {
  day: string;
  totalDurationSeconds: number;
  entriesCount: number;
}

export interface IReportFilter {
  startDate?: string;
  endDate?: string;
  employeeId?: string;
}
