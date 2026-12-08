import { CheckCircleOutlined, EditOutlined, HistoryOutlined, PlusOutlined, StopOutlined } from '@ant-design/icons';
import { Button, Popconfirm, Segmented } from 'antd';
import React from 'react';
import { EmployeeCard, IEmployee } from '@/entities/employee';
import { If, Tooltip } from '@/shared/ui';
import { EmployeeVisibilityOptions, TEmployeeVisibility } from '../model';

interface IHeaderProps {
  count: number;
  visibility: TEmployeeVisibility;
  onVisibilityChange: (value: TEmployeeVisibility) => void;
  onAdd: () => void;
}

interface IGridProps {
  employees: IEmployee[];
  onEdit: (employee: IEmployee) => void;
  onHistory: (employee: IEmployee) => void;
  onDeactivate: (id: string) => void;
  onActivate: (id: string) => void;
}

export const RenderEmployeesHeader: React.FC<IHeaderProps> = ({ count, visibility, onVisibilityChange, onAdd }) => {
  return (
    <div className="employee-management__header flex! flex-col! sm:flex-row! sm:items-center! justify-between! gap-4!">
      <div>
        <div className="flex! items-center! gap-2!">
          <h2 className="employee-management__title text-2xl! font-bold! text-slate-900! m-0!">
            Сотрудники компании
          </h2>
          <span className="text-xs! font-bold! text-sky-700! bg-sky-100! px-2.5! py-0.5! rounded-full!">
            {count}
          </span>
        </div>
        <p className="employee-management__subtitle text-sm! text-slate-500! mt-1! mb-0!">
          Управление персоналом, должностями и доступом в систему
        </p>
      </div>

      <div className="employee-management__controls flex! flex-wrap! items-center! gap-3!">
        <Segmented<TEmployeeVisibility>
          options={EmployeeVisibilityOptions}
          value={visibility}
          onChange={onVisibilityChange}
          className="employee-management__visibility"
        />
        <Button
          type="primary"
          icon={<PlusOutlined />}
          size="large"
          onClick={onAdd}
          className="bg-sky-600! hover:bg-sky-700! font-semibold! px-5! h-11! shadow-sm!"
        >
          Добавить сотрудника
        </Button>
      </div>
    </div>
  );
};

export const RenderEmployeesGrid: React.FC<IGridProps> = ({ employees, onEdit, onHistory, onDeactivate, onActivate }) => {
  return (
    <div className="employee-management__grid grid! grid-cols-1! md:grid-cols-2! lg:grid-cols-3! gap-4!">
      {employees.map((employee) => (
        <EmployeeCard
          key={employee.id}
          employee={employee}
          action={
            <div className="employee-management__card-actions flex! items-center! gap-1!">
              <Tooltip title="Редактировать сотрудника">
                <Button
                  type="text"
                  icon={<EditOutlined />}
                  onClick={() => onEdit(employee)}
                  className="text-slate-500! hover:text-sky-600! hover:bg-sky-50!"
                />
              </Tooltip>
              <Tooltip title="История изменений">
                <Button
                  type="text"
                  icon={<HistoryOutlined />}
                  onClick={() => onHistory(employee)}
                  className="text-slate-500! hover:text-indigo-600! hover:bg-indigo-50!"
                />
              </Tooltip>
              <If condition={employee.isActive}>
                <Popconfirm
                  title="Деактивировать сотрудника?"
                  description="Вход будет закрыт, активный таймер остановится. История сохранится."
                  onConfirm={() => onDeactivate(employee.id)}
                  okText="Деактивировать"
                  cancelText="Отмена"
                  okButtonProps={{ danger: true }}
                >
                  <Tooltip title="Деактивировать сотрудника">
                    <Button type="text" danger icon={<StopOutlined />} className="hover:bg-red-50!" />
                  </Tooltip>
                </Popconfirm>
              </If>
              <If condition={!employee.isActive}>
                <Tooltip title="Вернуть сотрудника в работу">
                  <Button
                    type="text"
                    icon={<CheckCircleOutlined />}
                    onClick={() => onActivate(employee.id)}
                    className="text-emerald-600! hover:bg-emerald-50!"
                  />
                </Tooltip>
              </If>
            </div>
          }
        />
      ))}
    </div>
  );
};
