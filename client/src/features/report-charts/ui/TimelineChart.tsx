import React from 'react';
import { Bar, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts';
import {
  BAR_MAX_SIZE,
  BAR_RADIUS_VERTICAL,
  ChartPalette,
  IChartDatum,
  TIMELINE_HEIGHT,
  Y_AXIS_WIDTH
} from '../model';
import { formatHoursTick } from '../lib';
import { ChartTooltip } from './ChartTooltip';

interface IProps {
  data: IChartDatum[];
}

const AXIS_TICK = { fill: ChartPalette.AXIS_TEXT, fontSize: 12 };

export const TimelineChart: React.FC<IProps> = React.memo(({ data }) => {
  return (
    <ResponsiveContainer width="100%" height={TIMELINE_HEIGHT}>
      <BarChart data={data} margin={{ top: 8, right: 8, bottom: 0, left: 0 }} barCategoryGap={2}>
        <CartesianGrid vertical={false} stroke={ChartPalette.GRID} />
        <XAxis dataKey="label" tick={AXIS_TICK} tickLine={false} axisLine={{ stroke: ChartPalette.GRID }} minTickGap={12} />
        <YAxis
          width={Y_AXIS_WIDTH}
          tick={AXIS_TICK}
          tickLine={false}
          axisLine={false}
          allowDecimals={false}
          tickFormatter={formatHoursTick}
        />
        <Tooltip cursor={{ fill: ChartPalette.GRID, opacity: 0.4 }} content={<ChartTooltip countLabel="Записей" />} />
        <Bar dataKey="hours" fill={ChartPalette.SERIES} radius={BAR_RADIUS_VERTICAL} maxBarSize={BAR_MAX_SIZE} />
      </BarChart>
    </ResponsiveContainer>
  );
});
