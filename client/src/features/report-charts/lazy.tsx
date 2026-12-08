import { Spin } from 'antd';
import React, { Suspense } from 'react';
import { IReportChartProps } from './model';

const ReportChart = React.lazy(() => import('./ui').then((module) => ({ default: module.ReportChart })));

export const LazyReportChart: React.FC<IReportChartProps> = (props) => {
  return (
    <Suspense
      fallback={
        <div className="report-chart__fallback flex! justify-center! py-12!">
          <Spin />
        </div>
      }
    >
      <ReportChart {...props} />
    </Suspense>
  );
};
