import React from 'react';
import { formatDurationHuman } from '@/shared/lib';
import { If } from '@/shared/ui';
import { IChartDatum } from '../model';

interface IProps {
  active?: boolean;
  payload?: { payload?: IChartDatum }[];
  countLabel: string;
}

export const ChartTooltip: React.FC<IProps> = ({ active, payload, countLabel }) => {
  const datum = payload?.[0]?.payload;

  return (
    <If condition={Boolean(active && datum)}>
      <div className="report-chart__tooltip bg-white! border! border-slate-200! rounded-lg! shadow-md! px-3! py-2! text-xs!">
        <div className="report-chart__tooltip-title font-semibold! text-slate-800! capitalize!">{datum?.label}</div>
        <div className="report-chart__tooltip-hint text-slate-500! mb-1!">{datum?.hint}</div>
        <div className="report-chart__tooltip-row flex! items-center! gap-2! text-slate-700!">
          <span className="report-chart__tooltip-swatch w-2! h-2! rounded-full! bg-sky-600!" />
          {formatDurationHuman(datum?.seconds ?? 0)}
        </div>
        <div className="report-chart__tooltip-row text-slate-500! mt-0.5!">
          {countLabel}: {datum?.count ?? 0}
        </div>
      </div>
    </If>
  );
};
