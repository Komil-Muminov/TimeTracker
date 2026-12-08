import { IUpdateEmployeeDto } from '@/entities/employee';

export interface IEmployeeManagementProps {
  className?: string;
}

export type TUpdateEmployeeVariables = IUpdateEmployeeDto & { id: string };
