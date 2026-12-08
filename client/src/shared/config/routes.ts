export const AppRoutes = {
  TRACKER: '/',
  EMPLOYEES: '/employees',
  REPORTS: '/reports',
  AUDIT: '/audit'
} as const;

export type TAppRoutes = (typeof AppRoutes)[keyof typeof AppRoutes];

export const AdminOnlyRoutes: readonly TAppRoutes[] = [AppRoutes.EMPLOYEES, AppRoutes.REPORTS, AppRoutes.AUDIT];
