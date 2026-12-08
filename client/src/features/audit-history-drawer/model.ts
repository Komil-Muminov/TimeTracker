import { IAuditRecord, IAuditTarget } from '@/entities/audit';

export interface IAuditHistoryDrawerProps {
  target: IAuditTarget | null;
  records: IAuditRecord[];
  isLoading: boolean;
  onClose: () => void;
}

export const DRAWER_WIDTH = 480;
