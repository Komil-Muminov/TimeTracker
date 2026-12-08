import { IUpdateTimeEntryDto, TimeEntryStatuses, TTimeEntryStatus } from '@/entities/time-entry';
import { IPeriodFilterValue } from '@/features/period-filter';
import { CacheKeys } from '@/shared/config';

export interface ITimeEntriesWidgetProps {
  className?: string;
}

export type TEntriesFilterState = IPeriodFilterValue & { task?: string; status?: TTimeEntryStatus };

export const EntryStatusOptions = [
  { label: 'Идёт', value: TimeEntryStatuses.RUNNING },
  { label: 'Завершена', value: TimeEntryStatuses.COMPLETED }
];

export type TUpdateEntryVariables = IUpdateTimeEntryDto & { id: string };

export const ENTRY_CACHE_KEYS = [
  CacheKeys.TIME_ENTRIES,
  CacheKeys.ACTIVE_TIMERS,
  CacheKeys.REPORTS_SUMMARY,
  CacheKeys.REPORTS_DAILY,
  CacheKeys.REPORTS_TIMELINE,
  CacheKeys.AUDIT
];
