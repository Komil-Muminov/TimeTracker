import { DeleteOutlined, EditOutlined, PlusOutlined } from '@ant-design/icons';
import { Button, Popconfirm } from 'antd';
import React from 'react';
import { EmployeeCard, IEmployee } from '@/entities/employee';
import { Tooltip } from '@/shared/ui';

interface IHeaderProps {
  count: number;
  onAdd: () => void;
}

interface IGridProps {
  employees: IEmployee[];
  onEdit: (employee: IEmployee) => void;
  onDelete: (id: string) => void;
}

export const RenderEmployeesHeader: React.FC<IHeaderProps> = ({ count, onAdd }) => {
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
  );
};

export const RenderEmployeesGrid: React.FC<IGridProps> = ({ employees, onEdit, onDelete }) => {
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
              <Popconfirm
                title="Удалить сотрудника?"
                description="Все связанные записи времени и доступ в систему будут удалены."
                onConfirm={() => onDelete(employee.id)}
                okText="Удалить"
                cancelText="Отмена"
                okButtonProps={{ danger: true }}
              >
                <Tooltip title="Удалить сотрудника">
                  <Button type="text" danger icon={<DeleteOutlined />} className="hover:bg-red-50!" />
                </Tooltip>
              </Popconfirm>
            </div>
          }
        />
      ))}
    </div>
  );
};
