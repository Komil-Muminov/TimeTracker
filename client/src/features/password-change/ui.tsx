import { Alert, Button, Form, Modal } from 'antd';
import React, { useCallback } from 'react';
import { IPasswordChangeFormValues, IPasswordChangeProps } from './model';
import { RenderPasswordFields } from './ui/renderFields';

export const PasswordChangeModal: React.FC<IPasswordChangeProps> = ({ isOpen, isSubmitting, onClose, onSubmit }) => {
  const [form] = Form.useForm<IPasswordChangeFormValues>();

  const handleFinish = useCallback(
    (values: IPasswordChangeFormValues) => {
      onSubmit({ currentPassword: values.currentPassword, newPassword: values.newPassword });
    },
    [onSubmit]
  );

  return (
    <Modal
      title="Смена пароля"
      open={isOpen}
      onCancel={onClose}
      footer={null}
      destroyOnClose
      centered
      className="password-change__modal"
    >
      <Alert
        type="info"
        showIcon
        message="После смены пароля все остальные сессии будут завершены."
        className="password-change__hint mt-4! rounded-lg!"
      />
      <Form form={form} layout="vertical" onFinish={handleFinish} preserve={false} className="password-change__form mt-4!">
        <RenderPasswordFields />
        <div className="password-change__actions flex! justify-end! gap-3! mt-6!">
          <Button onClick={onClose}>Отмена</Button>
          <Button type="primary" htmlType="submit" loading={isSubmitting} className="bg-sky-600! hover:bg-sky-700!">
            Сменить пароль
          </Button>
        </div>
      </Form>
    </Modal>
  );
};
