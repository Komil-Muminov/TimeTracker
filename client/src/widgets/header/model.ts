import React from 'react';
import { TUserRole, UserRoles } from '@/entities/user';
import { TAppRoutes } from '@/shared/config';

export interface IHeaderProps {
  currentPath: TAppRoutes;
  onNavigate: (path: TAppRoutes) => void;
}

export interface IHeaderNavItem {
  route: TAppRoutes;
  label: string;
  icon: React.ReactNode;
}

export const RoleLabels: Record<TUserRole, string> = {
  [UserRoles.ADMIN]: 'Администратор',
  [UserRoles.EMPLOYEE]: 'Сотрудник'
};
