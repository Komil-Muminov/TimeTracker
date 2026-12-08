import { Button, Form, Modal } from 'antd';
import React, { useCallback, useMemo } from 'react';
import { IEmployeeFormProps, IEmployeeFormValues } from './model';
import { RenderEmployeeFields } from './ui/renderFields';

export const EmployeeFormModal: React.FC<IEmployeeFormProps> = ({
  isOpen,
  isSubmitting,
  employee,
  onClose,
  onSubmit
}) => {
  const [form] = Form.useForm<IEmployeeFormValues>();
  const isEditMode = Boolean(employee);

  const initialValues = useMemo<Partial<IEmployeeFormValues>>(
    () => ({
      name: employee?.name,
      position: employee?.position,
      department: employee?.department,
      login: employee?.login ?? undefined
    }),
    [employee]
  );

  const handleFinish = useCallback(
    (values: IEmployeeFormValues) => {
      onSubmit(values);
    },
    [onSubmit]
  );

  const handleCancel = useCallback(() => {
    form.resetFields();
    onClose();
  }, [form, onClose]);

  return (
    <Modal
      title={isEditMode ? 'Редактирование сотрудника' : 'Добавление нового сотрудника'}
      open={isOpen}
      onCancel={handleCancel}
      footer={null}
      destroyOnClose
      centered
      className="employee-modal__wrapper"
    >
      <Form
        key={employee?.id ?? 'create'}
        form={form}
        layout="vertical"
        initialValues={initialValues}
        onFinish={handleFinish}
        preserve={false}
        className="employee-modal__form mt-4!"
      >
        <RenderEmployeeFields isEditMode={isEditMode} />
        <div className="employee-modal__actions flex! justify-end! gap-3! mt-6!">
          <Button onClick={handleCancel}>Отмена</Button>
          <Button
            type="primary"
            htmlType="submit"
            loading={isSubmitting}
            className="bg-sky-600! hover:bg-sky-700!"
          >
            {isEditMode ? 'Сохранить' : 'Добавить'}
          </Button>
        </div>
      </Form>
    </Modal>
  );
};
