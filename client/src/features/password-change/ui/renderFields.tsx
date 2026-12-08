import { Form, Input } from 'antd';
import React from 'react';
import { PASSWORD_MIN_LENGTH } from '../model';

export const RenderPasswordFields: React.FC = () => {
  return (
    <div className="password-change__fields flex! flex-col! gap-3!">
      <Form.Item
        name="currentPassword"
        label="Текущий пароль"
        rules={[{ required: true, message: 'Введите текущий пароль' }]}
      >
        <Input.Password size="large" autoComplete="current-password" />
      </Form.Item>

      <Form.Item
        name="newPassword"
        label="Новый пароль"
        rules={[
          { required: true, message: 'Введите новый пароль' },
          { min: PASSWORD_MIN_LENGTH, message: `Минимум ${PASSWORD_MIN_LENGTH} символов` }
        ]}
      >
        <Input.Password size="large" autoComplete="new-password" />
      </Form.Item>

      <Form.Item
        name="confirmPassword"
        label="Повторите новый пароль"
        dependencies={['newPassword']}
        rules={[
          { required: true, message: 'Повторите новый пароль' },
          ({ getFieldValue }) => ({
            validator: (_, value) =>
              !value || getFieldValue('newPassword') === value
                ? Promise.resolve()
                : Promise.reject(new Error('Пароли не совпадают'))
          })
        ]}
      >
        <Input.Password size="large" autoComplete="new-password" />
      </Form.Item>
    </div>
  );
};
