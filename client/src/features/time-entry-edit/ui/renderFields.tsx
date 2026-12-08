import { Alert, DatePicker, Form, Input } from 'antd';
import React from 'react';
import { If } from '@/shared/ui';

interface IProps {
  isRunning: boolean;
}

export const RenderEditFields: React.FC<IProps> = ({ isRunning }) => {
  return (
    <div className="entry-edit__fields flex! flex-col! gap-3!">
      <Form.Item
        name="taskDescription"
        label="Описание задачи"
        rules={[{ required: true, whitespace: true, message: 'Укажите задачу' }]}
      >
        <Input placeholder="Например: Рефакторинг модуля авторизации" size="large" />
      </Form.Item>

      <If condition={!isRunning}>
        <Form.Item
          name="timeRange"
          label="Период работы (Начало — Окончание)"
          rules={[{ required: true, message: 'Укажите время начала и окончания' }]}
        >
          <DatePicker.RangePicker
            showTime={{ format: 'HH:mm' }}
            format="DD.MM.YYYY HH:mm"
            size="large"
            className="w-full!"
          />
        </Form.Item>
      </If>

      <If condition={isRunning}>
        <Alert
          type="info"
          showIcon
          message="Таймер ещё идёт: время можно будет поправить после остановки."
          className="entry-edit__hint rounded-lg!"
        />
      </If>
    </div>
  );
};
