import React from 'react';
import { Bar, BarChart, CartesianGrid, LabelList, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts';
import {
  BAR_MAX_SIZE,
  BAR_RADIUS_HORIZONTAL,
  ChartPalette,
  IChartDatum,
  NAME_AXIS_WIDTH,
  TOP_MIN_HEIGHT,
  TOP_ROW_HEIGHT
} from '../model';
import { formatHoursTick } from '../lib';
import { ChartTooltip } from './ChartTooltip';

interface IProps {
  data: IChartDatum[];
}

const AXIS_TICK = { fill: ChartPalette.AXIS_TEXT, fontSize: 12 };
const VALUE_LABEL = { fill: ChartPalette.AXIS_TEXT, fontSize: 12 };

export const TopEmployeesChart: React.FC<IProps> = React.memo(({ data }) => {
  const height = Math.max(TOP_MIN_HEIGHT, data.length * TOP_ROW_HEIGHT);

  return (
    <ResponsiveContainer width="100%" height={height}>
      <BarChart data={data} layout="vertical" margin={{ top: 0, right: 48, bottom: 0, left: 0 }} barCategoryGap={2}>
        <CartesianGrid horizontal={false} stroke={ChartPalette.GRID} />
        <XAxis type="number" tick={AXIS_TICK} tickLine={false} axisLine={false} allowDecimals={false} tickFormatter={formatHoursTick} />
        <YAxis type="category" dataKey="label" width={NAME_AXIS_WIDTH} tick={AXIS_TICK} tickLine={false} axisLine={false} />
        <Tooltip cursor={{ fill: ChartPalette.GRID, opacity: 0.4 }} content={<ChartTooltip countLabel="Задач выполнено" />} />
        <Bar dataKey="hours" fill={ChartPalette.SERIES} radius={BAR_RADIUS_HORIZONTAL} maxBarSize={BAR_MAX_SIZE}>
          <LabelList dataKey="hours" position="right" formatter={formatHoursTick} style={VALUE_LABEL} />
        </Bar>
      </BarChart>
    </ResponsiveContainer>
  );
});
