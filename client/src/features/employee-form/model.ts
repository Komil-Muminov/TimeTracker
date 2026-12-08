import { IEmployee } from '@/entities/employee';

export interface IEmployeeFormValues {
  name: string;
  position: string;
  department: string;
  login?: string;
  password?: string;
}

export interface IEmployeeFormProps {
  isOpen: boolean;
  isSubmitting: boolean;
  employee: IEmployee | null;
  onClose: () => void;
  onSubmit: (values: IEmployeeFormValues) => void;
}

export const LOGIN_PATTERN = /^[A-Za-z0-9._-]{3,50}$/;

export const PASSWORD_MIN_LENGTH = 8;
