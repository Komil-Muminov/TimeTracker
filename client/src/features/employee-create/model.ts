import { ICreateEmployeeDto } from '@/entities/employee';

export interface IEmployeeCreateProps {
  isOpen: boolean;
  isSubmitting: boolean;
  onClose: () => void;
  onSubmit: (dto: ICreateEmployeeDto) => void;
}

export type TEmployeeFormState = ICreateEmployeeDto;

export const LOGIN_PATTERN = /^[A-Za-z0-9._-]{3,50}$/;

export const PASSWORD_MIN_LENGTH = 8;
