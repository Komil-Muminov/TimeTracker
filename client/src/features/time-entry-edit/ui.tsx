import { Button, Form, Modal } from 'antd';
import dayjs from 'dayjs';
import React, { useCallback, useMemo } from 'react';
import { TimeEntryStatuses } from '@/entities/time-entry';
import { ITimeEntryEditFormValues, ITimeEntryEditProps } from './model';
import { RenderEditFields } from './ui/renderFields';

export const TimeEntryEditModal: React.FC<ITimeEntryEditProps> = ({ entry, isSubmitting, onClose, onSubmit }) => {
  const [form] = Form.useForm<ITimeEntryEditFormValues>();
  const isRunning = entry?.status === TimeEntryStatuses.RUNNING;

  const initialValues = useMemo<Partial<ITimeEntryEditFormValues>>(
    () => ({
      taskDescription: entry?.taskDescription,
      timeRange: entry?.endTime ? [dayjs(entry.startTime), dayjs(entry.endTime)] : undefined
    }),
    [entry]
  );

  const handleFinish = useCallback(
    (values: ITimeEntryEditFormValues) => {
      const [start, end] = values.timeRange ?? [];
      onSubmit({
        taskDescription: values.taskDescription.trim(),
        startTime: isRunning ? undefined : start?.toISOString(),
        endTime: isRunning ? undefined : end?.toISOString()
      });
    },
    [isRunning, onSubmit]
  );

  return (
    <Modal
      title="Редактирование записи времени"
      open={Boolean(entry)}
      onCancel={onClose}
      footer={null}
      destroyOnClose
      centered
      className="entry-edit__modal"
    >
      <Form
        key={entry?.id}
        form={form}
        layout="vertical"
        initialValues={initialValues}
        onFinish={handleFinish}
        preserve={false}
        className="entry-edit__form mt-4!"
      >
        <RenderEditFields isRunning={isRunning} />
        <div className="entry-edit__actions flex! justify-end! gap-3! mt-6!">
          <Button onClick={onClose}>Отмена</Button>
          <Button type="primary" htmlType="submit" loading={isSubmitting} className="bg-sky-600! hover:bg-sky-700!">
            Сохранить
          </Button>
        </div>
      </Form>
    </Modal>
  );
};
