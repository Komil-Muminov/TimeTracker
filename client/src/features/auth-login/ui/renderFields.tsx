import { LockOutlined, UserOutlined } from '@ant-design/icons';
import { Form, Input } from 'antd';
import React from 'react';

export const RenderLoginFields: React.FC = () => {
  return (
    <div className="auth-login__fields flex! flex-col! gap-1!">
      <Form.Item
        name="login"
        label="Логин"
        rules={[{ required: true, whitespace: true, message: 'Введите логин' }]}
      >
        <Input
          prefix={<UserOutlined className="text-slate-400!" />}
          placeholder="Например: ivanov"
          size="large"
          autoComplete="username"
          autoFocus
        />
      </Form.Item>

      <Form.Item
        name="password"
        label="Пароль"
        rules={[{ required: true, message: 'Введите пароль' }]}
      >
        <Input.Password
          prefix={<LockOutlined className="text-slate-400!" />}
          placeholder="Ваш пароль"
          size="large"
          autoComplete="current-password"
        />
      </Form.Item>
    </div>
  );
};
