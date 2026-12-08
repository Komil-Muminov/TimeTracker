import { IUpdateEmployeeDto } from '@/entities/employee';
import { CacheKeys } from '@/shared/config';
import { ISortState, SortOrders } from '@/shared/lib';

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

export interface IEmployeeKeys {
  name?: string;
  department?: string;
  position?: string;
  login?: string;
}

export type TEmployeeKey = keyof IEmployeeKeys;

export const EmployeeKeyFields: { key: TEmployeeKey; placeholder: string }[] = [
  { key: 'name', placeholder: 'ФИО' },
  { key: 'department', placeholder: 'Отдел' },
  { key: 'position', placeholder: 'Должность' },
  { key: 'login', placeholder: 'Логин' }
];

export const EmployeeSortOptions: { label: string; value: string; sort: ISortState }[] = [
  { label: 'Сначала новые', value: 'createdAt-desc', sort: { sortBy: 'createdAt', sortOrder: SortOrders.DESC } },
  { label: 'Сначала старые', value: 'createdAt-asc', sort: { sortBy: 'createdAt', sortOrder: SortOrders.ASC } },
  { label: 'ФИО: А → Я', value: 'name-asc', sort: { sortBy: 'name', sortOrder: SortOrders.ASC } },
  { label: 'ФИО: Я → А', value: 'name-desc', sort: { sortBy: 'name', sortOrder: SortOrders.DESC } },
  { label: 'Отдел: А → Я', value: 'department-asc', sort: { sortBy: 'department', sortOrder: SortOrders.ASC } },
  { label: 'Должность: А → Я', value: 'position-asc', sort: { sortBy: 'position', sortOrder: SortOrders.ASC } }
];

export const DEFAULT_EMPLOYEE_SORT = 'createdAt-desc';
