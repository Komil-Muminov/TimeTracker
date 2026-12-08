import { DeleteOutlined, EditOutlined, HistoryOutlined } from '@ant-design/icons';
import { Button, Popconfirm, Tag } from 'antd';
import type { ColumnsType } from 'antd/es/table';
import { ITimeEntry, StatusBadge, TimeEntryStatuses } from '@/entities/time-entry';
import { formatDateTime, formatDurationHuman, ISortState, sortableColumn } from '@/shared/lib';
import { If, Tooltip } from '@/shared/ui';

const AUTO_STOP_HINT = 'Таймер был забыт и остановлен автоматически по лимиту длительности';

interface ICreateColumnsParams {
  isAdmin: boolean;
  sorting: ISortState;
  onEdit: (entry: ITimeEntry) => void;
  onHistory: (entry: ITimeEntry) => void;
  onDelete: (id: string) => void;
}

export const createTimeEntryColumns = ({
  isAdmin,
  sorting,
  onEdit,
  onHistory,
  onDelete
}: ICreateColumnsParams): ColumnsType<ITimeEntry> => [
  {
    title: 'Сотрудник',
    dataIndex: 'employeeName',
    key: 'employeeName',
    ...sortableColumn(sorting, 'employeeName'),
    render: (name: string) => (
      <span className="font-semibold! text-slate-800!">{name || '—'}</span>
    )
  },
  {
    title: 'Описание задачи',
    dataIndex: 'taskDescription',
    key: 'taskDescription',
    ...sortableColumn(sorting, 'taskDescription'),
    render: (desc: string) => (
      <span className="text-slate-700! font-normal!">{desc}</span>
    )
  },
  {
    title: 'Начало',
    dataIndex: 'startTime',
    key: 'startTime',
    ...sortableColumn(sorting, 'startTime'),
    render: (val: string) => (
      <span className="text-slate-500! text-xs! font-mono!">{formatDateTime(val)}</span>
    )
  },
  {
    title: 'Окончание',
    dataIndex: 'endTime',
    key: 'endTime',
    render: (val: string | null) => (
      <span className="text-slate-500! text-xs! font-mono!">{formatDateTime(val)}</span>
    )
  },
  {
    title: 'Длительность',
    dataIndex: 'durationSeconds',
    key: 'durationSeconds',
    ...sortableColumn(sorting, 'durationSeconds'),
    render: (seconds: number, record: ITimeEntry) => (
      <span className="font-mono! font-bold! text-slate-700!">
        {record.status === TimeEntryStatuses.RUNNING ? 'идёт отсчет...' : formatDurationHuman(seconds)}
      </span>
    )
  },
  {
    title: 'Статус',
    dataIndex: 'status',
    key: 'status',
    render: (status: ITimeEntry['status'], record: ITimeEntry) => (
      <div className="time-entries-table__status flex! flex-wrap! items-center! gap-1!">
        <StatusBadge status={status} />
        <If condition={record.autoStopped}>
          <Tooltip title={AUTO_STOP_HINT}>
            <Tag color="orange" className="time-entries-table__auto-stop m-0! text-xs!">
              Автостоп
            </Tag>
          </Tooltip>
        </If>
      </div>
    )
  },
  {
    title: 'Действия',
    key: 'actions',
    align: 'right',
    render: (_: unknown, record: ITimeEntry) => (
      <div className="time-entries-table__actions flex! justify-end! items-center! gap-1!">
        <Tooltip title="Редактировать запись">
          <Button
            type="text"
            icon={<EditOutlined />}
            onClick={() => onEdit(record)}
            className="text-slate-500! hover:text-sky-600! hover:bg-sky-50!"
          />
        </Tooltip>
        <If condition={isAdmin}>
          <Tooltip title="История изменений">
            <Button
              type="text"
              icon={<HistoryOutlined />}
              onClick={() => onHistory(record)}
              className="text-slate-500! hover:text-indigo-600! hover:bg-indigo-50!"
            />
          </Tooltip>
          <Popconfirm
            title="Удалить запись?"
            description="Вы уверены, что хотите удалить эту запись о времени?"
            onConfirm={() => onDelete(record.id)}
            okText="Да"
            cancelText="Нет"
          >
            <Tooltip title="Удалить запись">
              <Button type="text" danger icon={<DeleteOutlined />} className="hover:bg-red-50!" />
            </Tooltip>
          </Popconfirm>
        </If>
      </div>
    )
  }
];
