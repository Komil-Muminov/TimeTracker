import { PlusOutlined } from '@ant-design/icons';
import { Button } from 'antd';
import React from 'react';
import { ApiRoutes } from '@/shared/config';
import { TQueryParams } from '@/shared/lib';
import { ExportButton } from '@/shared/ui';

interface IProps {
  count: number;
  exportParams: TQueryParams;
  isAddDisabled: boolean;
  onAdd: () => void;
}

export const RenderEntriesTopBar: React.FC<IProps> = ({ count, exportParams, isAddDisabled, onAdd }) => {
  return (
    <div className="time-entries-widget__top-bar flex! flex-col! sm:flex-row! sm:items-center! justify-between! gap-4!">
      <div>
        <div className="flex! items-center! gap-2!">
          <h3 className="time-entries-widget__title text-lg! font-bold! text-slate-900! m-0!">
            История и журнал записей времени
          </h3>
          <span className="text-xs! font-bold! text-sky-700! bg-sky-100! px-2.5! py-0.5! rounded-full!">
            {count}
          </span>
        </div>
        <p className="time-entries-widget__sub text-xs! text-slate-500! mt-1! mb-0!">
          Просмотр зафиксированных сессий сотрудников с фильтрацией по дате
        </p>
      </div>

      <div className="time-entries-widget__actions flex! items-center! gap-2!">
        <ExportButton
          url={ApiRoutes.TIME_ENTRIES_EXPORT}
          params={exportParams}
          hint="Скачать журнал за выбранный период в CSV"
          disabled={count === 0}
        />
        <Button
          type="default"
          icon={<PlusOutlined />}
          onClick={onAdd}
          disabled={isAddDisabled}
          className="border-sky-300! text-sky-700! hover:bg-sky-50! font-medium! shadow-2xs!"
        >
          Внести вручную
        </Button>
      </div>
    </div>
  );
};
