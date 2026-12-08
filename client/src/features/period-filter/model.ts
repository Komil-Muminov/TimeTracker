import { IEmployeeOption } from '@/entities/employee';

export interface IPeriodFilterValue {
  employeeId?: string;
  startDate?: string;
  endDate?: string;
}

export interface IPeriodFilterProps {
  employees: IEmployeeOption[];
  value: IPeriodFilterValue;
  onChange: (newValue: IPeriodFilterValue) => void;
  onReset: () => void;
}
