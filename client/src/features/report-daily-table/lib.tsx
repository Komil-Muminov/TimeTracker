import { Tag } from 'antd';
import type { ColumnsType } from 'antd/es/table';
import { IDailyReportRow } from '@/entities/report';
import { formatDurationHuman, ISortState, sortableColumn } from '@/shared/lib';

const DAY_FORMATTER = new Intl.DateTimeFormat('ru-RU', { day: '2-digit', month: 'long', year: 'numeric', weekday: 'short' });

export const formatReportDay = (day: string): string => {
  const [year, month, date] = day.split('-').map(Number);
  return year && month && date ? DAY_FORMATTER.format(new Date(year, month - 1, date)) : day;
};

export const getDailyRowKey = (row: IDailyReportRow): string => `${row.day}_${row.employeeId}`;

export const createDailyReportColumns = (sorting: ISortState): ColumnsType<IDailyReportRow> => [
  {
    title: 'Дата',
    dataIndex: 'day',
    key: 'day',
    ...sortableColumn(sorting, 'day'),
    render: (day: string) => <span className="font-medium! text-slate-700! capitalize!">{formatReportDay(day)}</span>
  },
  {
    title: 'Сотрудник',
    dataIndex: 'employeeName',
    key: 'employeeName',
    ...sortableColumn(sorting, 'employeeName'),
    render: (name: string) => <span className="font-semibold! text-slate-800!">{name}</span>
  },
  {
    title: 'Отработано',
    dataIndex: 'totalDurationSeconds',
    key: 'totalDurationSeconds',
    ...sortableColumn(sorting, 'totalDurationSeconds'),
    render: (seconds: number) => (
      <span className="font-mono! font-bold! text-sky-700! text-sm!">{formatDurationHuman(seconds)}</span>
    )
  },
  {
    title: 'Записей',
    dataIndex: 'entriesCount',
    key: 'entriesCount',
    align: 'center',
    render: (count: number) => (
      <Tag color="cyan" className="font-semibold! text-xs!">
        {count}
      </Tag>
    )
  }
];
