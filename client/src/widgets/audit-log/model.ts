import { IAuditFilterValue } from '@/features/audit-filter';

export interface IAuditLogWidgetProps {
  className?: string;
}

export type TAuditFilterState = IAuditFilterValue & { q?: string };
