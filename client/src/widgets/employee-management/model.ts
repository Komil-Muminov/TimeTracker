import { IUpdateEmployeeDto } from '@/entities/employee';
import { CacheKeys } from '@/shared/config';

export interface IEmployeeManagementProps {
  className?: string;
}

export type TUpdateEmployeeVariables = IUpdateEmployeeDto & { id: string };

export const EmployeeVisibility = {
  ACTIVE: 'active',
  ALL: 'all'
} as const;

export type TEmployeeVisibility = (typeof EmployeeVisibility)[keyof typeof EmployeeVisibility];

export const EmployeeVisibilityOptions = [
  { label: 'Активные', value: EmployeeVisibility.ACTIVE },
  { label: 'Все', value: EmployeeVisibility.ALL }
];

export const STATUS_CACHE_KEYS = [
  CacheKeys.EMPLOYEES,
  CacheKeys.EMPLOYEE_OPTIONS,
  CacheKeys.ACTIVE_TIMERS,
  CacheKeys.TIME_ENTRIES,
  CacheKeys.REPORTS_SUMMARY,
  CacheKeys.REPORTS_DAILY,
  CacheKeys.REPORTS_TIMELINE,
  CacheKeys.AUDIT
];

export const CREATE_CACHE_KEYS = [
  CacheKeys.EMPLOYEES,
  CacheKeys.EMPLOYEE_OPTIONS,
  CacheKeys.REPORTS_SUMMARY,
  CacheKeys.REPORTS_DAILY,
  CacheKeys.REPORTS_TIMELINE,
  CacheKeys.AUDIT
];

export const UPDATE_CACHE_KEYS = [...CREATE_CACHE_KEYS, CacheKeys.TIME_ENTRIES, CacheKeys.ACTIVE_TIMERS];
