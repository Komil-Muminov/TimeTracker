import { BarChartOutlined, ClockCircleOutlined, HistoryOutlined, TeamOutlined } from '@ant-design/icons';
import { AdminOnlyRoutes, AppRoutes } from '@/shared/config';
import { IHeaderNavItem } from './model';

const HEADER_NAV_ITEMS: IHeaderNavItem[] = [
  { route: AppRoutes.TRACKER, label: 'Трекинг', icon: <ClockCircleOutlined /> },
  { route: AppRoutes.EMPLOYEES, label: 'Сотрудники', icon: <TeamOutlined /> },
  { route: AppRoutes.REPORTS, label: 'Отчёты', icon: <BarChartOutlined /> },
  { route: AppRoutes.AUDIT, label: 'Журнал', icon: <HistoryOutlined /> }
];

export const getVisibleNavItems = (isAdmin: boolean): IHeaderNavItem[] =>
  HEADER_NAV_ITEMS.filter((item) => isAdmin || !AdminOnlyRoutes.includes(item.route));
