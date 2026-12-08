import { Divider, Form, Input } from 'antd';
import React from 'react';
import { LOGIN_PATTERN, PASSWORD_MIN_LENGTH } from '../model';

export const RenderEmployeeFields: React.FC = () => {
  return (
    <div className="employee-form__fields flex! flex-col! gap-3!">
      <Form.Item
        name="name"
        label="ФИО сотрудника"
        rules={[{ required: true, message: 'Введите ФИО сотрудника' }]}
      >
        <Input placeholder="Например: Иван Иванов" size="large" />
      </Form.Item>

      <Form.Item
        name="position"
        label="Должность"
        rules={[{ required: true, message: 'Введите должность' }]}
      >
        <Input placeholder="Например: Frontend Разработчик" size="large" />
      </Form.Item>

      <Form.Item
        name="department"
        label="Отдел / Команда"
        rules={[{ required: true, message: 'Введите отдел' }]}
      >
        <Input placeholder="Например: IT департамент" size="large" />
      </Form.Item>

      <Divider className="employee-form__divider my-1! text-xs! text-slate-400!">Доступ в систему</Divider>

      <Form.Item
        name="login"
        label="Логин"
        rules={[
          { required: true, whitespace: true, message: 'Введите логин' },
          { pattern: LOGIN_PATTERN, message: 'Латиница, цифры и . _ -, от 3 символов' }
        ]}
      >
        <Input placeholder="Например: ivanov" size="large" autoComplete="off" />
      </Form.Item>

      <Form.Item
        name="password"
        label="Пароль"
        rules={[
          { required: true, message: 'Введите пароль' },
          { min: PASSWORD_MIN_LENGTH, message: `Минимум ${PASSWORD_MIN_LENGTH} символов` }
        ]}
      >
        <Input.Password placeholder="Временный пароль сотрудника" size="large" autoComplete="new-password" />
      </Form.Item>
    </div>
  );
};
