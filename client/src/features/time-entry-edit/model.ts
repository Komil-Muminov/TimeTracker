import type { Dayjs } from 'dayjs';
import { ITimeEntry, IUpdateTimeEntryDto } from '@/entities/time-entry';

export interface ITimeEntryEditProps {
  entry: ITimeEntry | null;
  isSubmitting: boolean;
  onClose: () => void;
  onSubmit: (dto: IUpdateTimeEntryDto) => void;
}

export interface ITimeEntryEditFormValues {
  taskDescription: string;
  timeRange?: [Dayjs, Dayjs];
}
