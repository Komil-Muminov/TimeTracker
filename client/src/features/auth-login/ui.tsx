import { ClockCircleOutlined, LoginOutlined } from '@ant-design/icons';
import { Alert, Button, Form } from 'antd';
import React, { useCallback } from 'react';
import { If } from '@/shared/ui';
import { IAuthLoginProps, TLoginFormState } from './model';
import { RenderLoginFields } from './ui/renderFields';

export const AuthLoginForm: React.FC<IAuthLoginProps> = ({ isSubmitting, errorMessage, onSubmit }) => {
  const [form] = Form.useForm<TLoginFormState>();

  const handleFinish = useCallback(
    (values: TLoginFormState) => {
      onSubmit({ login: values.login.trim(), password: values.password });
    },
    [onSubmit]
  );

  return (
    <div className="auth-login__screen min-h-screen! flex! items-center! justify-center! bg-slate-50! px-4!">
      <div className="auth-login__card w-full! max-w-md! bg-white! rounded-2xl! border! border-slate-200/80! shadow-sm! p-8!">
        <div className="auth-login__brand flex! flex-col! items-center! gap-3! mb-6!">
          <div className="auth-login__logo w-14! h-14! rounded-2xl! bg-gradient-to-tr! from-sky-600! to-indigo-600! text-white! flex! items-center! justify-center! text-2xl! shadow-sm!">
            <ClockCircleOutlined />
          </div>
          <div className="auth-login__title font-black! text-slate-900! text-2xl! tracking-tight!">
            Time<span className="text-sky-600!">Tracker</span>
          </div>
          <p className="auth-login__subtitle text-sm! text-slate-500! m-0! text-center!">
            Войдите, чтобы вести учёт рабочего времени
          </p>
        </div>

        <If condition={errorMessage}>
          <Alert type="error" showIcon message={errorMessage} className="auth-login__alert mb-4! rounded-lg!" />
        </If>

        <Form form={form} layout="vertical" onFinish={handleFinish} requiredMark={false} className="auth-login__form">
          <RenderLoginFields />
          <Button
            type="primary"
            htmlType="submit"
            size="large"
            block
            icon={<LoginOutlined />}
            loading={isSubmitting}
            className="auth-login__submit bg-sky-600! hover:bg-sky-700! font-semibold! h-11! mt-2!"
          >
            Войти
          </Button>
        </Form>
      </div>
    </div>
  );
};
