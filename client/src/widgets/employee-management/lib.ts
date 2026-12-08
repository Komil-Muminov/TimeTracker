import { ICreateEmployeeDto, IUpdateEmployeeDto } from '@/entities/employee';
import { IEmployeeFormValues } from '@/features/employee-form';

const toOptionalText = (value?: string): string | undefined => {
  const trimmed = value?.trim();
  return trimmed ? trimmed : undefined;
};

export const toCreateEmployeeDto = (values: IEmployeeFormValues): ICreateEmployeeDto => ({
  name: values.name.trim(),
  position: values.position.trim(),
  department: values.department.trim(),
  login: values.login?.trim() ?? '',
  password: values.password ?? ''
});

export const toUpdateEmployeeDto = (values: IEmployeeFormValues): IUpdateEmployeeDto => ({
  name: values.name.trim(),
  position: values.position.trim(),
  department: values.department.trim(),
  login: toOptionalText(values.login),
  password: values.password ? values.password : undefined
});
