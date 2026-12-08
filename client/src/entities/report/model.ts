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

export interface IReportFilter {
  startDate?: string;
  endDate?: string;
  employeeId?: string;
}
