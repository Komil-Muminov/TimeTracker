import { IEmployeeOption } from '@/entities/employee';
import { IStartTimerDto } from '@/entities/time-entry';

export interface ITimerLaunchProps {
  employees: IEmployeeOption[];
  activeEmployeeIds: string[];
  isLoading: boolean;
  onStart: (dto: IStartTimerDto) => void;
}

export type TTimerLaunchFormState = IStartTimerDto;
