import React, { Suspense } from 'react';
import { If } from '@/shared/ui';
import { IAuditHistoryDrawerProps } from './model';

const AuditHistoryDrawerView = React.lazy(() =>
  import('./ui').then((module) => ({ default: module.AuditHistoryDrawer }))
);

export const LazyAuditHistoryDrawer: React.FC<IAuditHistoryDrawerProps> = (props) => {
  return (
    <If condition={props.target}>
      <Suspense>
        <AuditHistoryDrawerView {...props} />
      </Suspense>
    </If>
  );
};
