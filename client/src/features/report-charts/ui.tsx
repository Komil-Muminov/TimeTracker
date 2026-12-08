import { Spin } from 'antd';
import React, { useMemo } from 'react';
import { EmptyState, If } from '@/shared/ui';
import { toTimelineData, toTopEmployeesData } from './lib';
import { ChartKinds, ChartTitles, IReportChartProps, TOP_EMPLOYEES_LIMIT } from './model';
import { TimelineChart } from './ui/TimelineChart';
import { TopEmployeesChart } from './ui/TopEmployeesChart';

export const ReportChart: React.FC<IReportChartProps> = ({ kind, timeline, topEmployees, isLoading }) => {
  const isTimeline = kind === ChartKinds.TIMELINE;
  const { title, description } = ChartTitles[kind];

  const data = useMemo(
    () => (isTimeline ? toTimelineData(timeline) : toTopEmployeesData(topEmployees, TOP_EMPLOYEES_LIMIT)),
    [isTimeline, timeline, topEmployees]
  );

  const hasHours = data.some((datum) => datum.seconds > 0);

  return (
    <section className="report-chart__card bg-white! rounded-2xl! border! border-slate-200/80! shadow-xs! p-5! flex! flex-col! gap-4!">
      <div className="report-chart__header">
        <h3 className="report-chart__title text-base! font-semibold! text-slate-900! m-0!">{title}</h3>
        <p className="report-chart__description text-xs! text-slate-500! mt-1! mb-0!">{description}</p>
      </div>

      <If condition={isLoading}>
        <div className="report-chart__loader flex! justify-center! py-12!">
          <Spin />
        </div>
      </If>

      <If condition={!isLoading && !hasHours}>
        <EmptyState title="Нет часов для графика" description="За выбранный период нет завершённых записей времени." />
      </If>

      <If condition={!isLoading && hasHours && isTimeline}>
        <TimelineChart data={data} />
      </If>

      <If condition={!isLoading && hasHours && !isTimeline}>
        <TopEmployeesChart data={data} />
      </If>
    </section>
  );
};
