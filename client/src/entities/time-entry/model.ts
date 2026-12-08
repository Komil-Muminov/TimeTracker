export const TimeEntryStatuses = {
  RUNNING: 'running',
  COMPLETED: 'completed'
} as const;

export type TTimeEntryStatus = (typeof TimeEntryStatuses)[keyof typeof TimeEntryStatuses];

export interface ITimeEntry {
  id: string;
  employeeId: string;
  employeeName?: string;
  taskDescription: string;
  startTime: string;
  endTime: string | null;
  durationSeconds: number;
  status: TTimeEntryStatus;
  createdAt: string;
  autoStopped: boolean;
}

export interface IStartTimerDto {
  employeeId: string;
  taskDescription: string;
}

export interface ICreateManualEntryDto {
  employeeId: string;
  taskDescription: string;
  startTime: string;
  endTime: string;
}

export interface ITimeEntryFilter {
  employeeId?: string;
  startDate?: string;
  endDate?: string;
}

export interface IUpdateTimeEntryDto {
  taskDescription: string;
  startTime?: string;
  endTime?: string;
}
