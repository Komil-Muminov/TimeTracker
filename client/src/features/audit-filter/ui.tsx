import { ClearOutlined } from '@ant-design/icons';
import { Button, DatePicker, Segmented, Select } from 'antd';
import dayjs, { Dayjs } from 'dayjs';
import React, { useCallback, useMemo } from 'react';
import { TAuditAction } from '@/entities/audit';
import { SearchInput, Tooltip } from '@/shared/ui';
import { ALL_ENTITIES, AuditActionOptions, AuditEntityOptions, IAuditFilterProps, TAuditEntityOption } from './model';

export const AuditFilter: React.FC<IAuditFilterProps> = ({ value, onChange }) => {
  const handleEntityChange = useCallback(
    (entity: TAuditEntityOption) =>
      onChange({ ...value, entityType: entity === ALL_ENTITIES ? undefined : entity }),
    [onChange, value]
  );

  const handleRangeChange = useCallback(
    (dates: [Dayjs | null, Dayjs | null] | null) => {
      const [start, end] = dates ?? [null, null];
      onChange({
        ...value,
        startDate: start && end ? start.startOf('day').toISOString() : undefined,
        endDate: start && end ? end.endOf('day').toISOString() : undefined
      });
    },
    [onChange, value]
  );

  const handleActionChange = useCallback((action?: TAuditAction) => onChange({ ...value, action }), [onChange, value]);

  const handleActorChange = useCallback((actorLogin: string) => onChange({ ...value, actorLogin }), [onChange, value]);

  const handleReset = useCallback(() => onChange({}), [onChange]);

  const rangeValue = useMemo<[Dayjs, Dayjs] | null>(
    () => (value.startDate && value.endDate ? [dayjs(value.startDate), dayjs(value.endDate)] : null),
    [value.startDate, value.endDate]
  );

  return (
    <div className="audit-filter__container flex! flex-col! md:flex-row! md:flex-wrap! md:items-center! gap-3! p-4! bg-white! rounded-2xl! border! border-slate-200/80! shadow-xs!">
      <Segmented<TAuditEntityOption>
        options={AuditEntityOptions}
        value={value.entityType ?? ALL_ENTITIES}
        onChange={handleEntityChange}
      />
      <Select<TAuditAction>
        allowClear
        placeholder="Действие"
        value={value.action}
        options={AuditActionOptions}
        onChange={handleActionChange}
        className="audit-filter__action w-full! md:w-44!"
      />
      <SearchInput
        value={value.actorLogin ?? ''}
        placeholder="Логин автора"
        onChange={handleActorChange}
        className="audit-filter__actor md:max-w-48!"
      />
      <DatePicker.RangePicker
        value={rangeValue}
        onChange={handleRangeChange}
        format="DD.MM.YYYY"
        className="audit-filter__range w-full! md:w-auto!"
      />
      <Tooltip title="Сбросить фильтры">
        <Button type="text" icon={<ClearOutlined />} onClick={handleReset} className="text-slate-500! hover:bg-slate-100!" />
      </Tooltip>
    </div>
  );
};
