import { ArrowRightOutlined } from '@ant-design/icons';
import React from 'react';
import { If } from '@/shared/ui';
import { isSnapshotAction, toChangeRows } from './lib';
import { AuditActions, IAuditRecord } from './model';

interface IProps {
  record: IAuditRecord;
}

export const AuditChangeList: React.FC<IProps> = ({ record }) => {
  const rows = toChangeRows(record);
  const isSnapshot = isSnapshotAction(record.action);
  const isDeletion = record.action === AuditActions.DELETE;

  return (
    <ul className="audit-changes__list m-0! p-0! list-none! flex! flex-col! gap-1!">
      {rows.map((row) => (
        <li key={row.field} className="audit-changes__row flex! flex-wrap! items-baseline! gap-1.5! text-xs!">
          <span className="audit-changes__label font-semibold! text-slate-600!">{row.label}:</span>
          <If condition={isSnapshot}>
            <span className={`audit-changes__value ${isDeletion ? 'text-red-600! line-through!' : 'text-slate-800!'}`}>
              {isDeletion ? row.from : row.to}
            </span>
          </If>
          <If condition={!isSnapshot}>
            <span className="audit-changes__from text-slate-400! line-through!">{row.from}</span>
            <ArrowRightOutlined className="audit-changes__arrow text-slate-400! text-[10px]!" />
            <span className="audit-changes__to text-slate-900! font-medium!">{row.to}</span>
          </If>
        </li>
      ))}
    </ul>
  );
};
