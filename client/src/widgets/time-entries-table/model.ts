import { IUpdateTimeEntryDto } from '@/entities/time-entry';
import { IPeriodFilterValue } from '@/features/period-filter';

export interface ITimeEntriesWidgetProps {
  className?: string;
}

export type TEntriesFilterState = IPeriodFilterValue;

export type TUpdateEntryVariables = IUpdateTimeEntryDto & { id: string };
