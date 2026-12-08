import { CheckCircleOutlined, ClockCircleOutlined, FireOutlined } from '@ant-design/icons';
import { Card, Segmented } from 'antd';
import React from 'react';
import { TQueryParams, formatDurationHuman } from '@/shared/lib';
import { ExportButton } from '@/shared/ui';
import { IReportTotals } from '@/entities/report';
import { ReportViewOptions, TReportView } from '../model';

interface IHeaderProps {
  view: TReportView;
  exportUrl: string;
  exportParams: TQueryParams;
  isExportDisabled: boolean;
  onViewChange: (value: TReportView) => void;
}

interface IKpiProps {
  totals: IReportTotals;
}

interface IKpiCardProps {
  icon: React.ReactNode;
  iconClassName: string;
  label: string;
  value: React.ReactNode;
}

const KpiCard: React.FC<IKpiCardProps> = ({ icon, iconClassName, label, value }) => {
  return (
    <Card className="reports-widget__kpi-card rounded-2xl! border-slate-200/80! shadow-xs! p-1!">
      <div className="flex! items-center! gap-4!">
        <div
          className={`reports-widget__kpi-icon w-12! h-12! rounded-xl! flex! items-center! justify-center! text-xl! font-bold! ${iconClassName}`}
        >
          {icon}
        </div>
        <div>
          <div className="text-xs! text-slate-500! font-semibold! uppercase! tracking-wider!">{label}</div>
          <div className="text-2xl! font-black! text-slate-900! mt-0.5!">{value}</div>
        </div>
      </div>
    </Card>
  );
};

export const RenderReportsHeader: React.FC<IHeaderProps> = ({
  view,
  exportUrl,
  exportParams,
  isExportDisabled,
  onViewChange
}) => {
  return (
    <div className="reports-widget__header flex! flex-col! md:flex-row! md:items-center! justify-between! gap-4!">
      <div>
        <h2 className="reports-widget__title text-2xl! font-bold! text-slate-900! m-0!">
          Аналитика и учёт рабочего времени
        </h2>
        <p className="reports-widget__subtitle text-sm! text-slate-500! mt-1! mb-0!">
          Сводный отчёт и детализация по дням за выбранный диапазон
        </p>
      </div>
      <div className="reports-widget__controls flex! flex-wrap! items-center! gap-3!">
        <Segmented<TReportView> options={ReportViewOptions} value={view} onChange={onViewChange} />
        <ExportButton
          url={exportUrl}
          params={exportParams}
          hint="Скачать текущий отчёт в CSV"
          disabled={isExportDisabled}
        />
      </div>
    </div>
  );
};

export const RenderKpiGrid: React.FC<IKpiProps> = ({ totals }) => {
  return (
    <div className="reports-widget__kpi-grid grid! grid-cols-1! sm:grid-cols-3! gap-4!">
      <KpiCard
        icon={<ClockCircleOutlined />}
        iconClassName="bg-sky-100! text-sky-700!"
        label="Общее время"
        value={formatDurationHuman(totals.totalSeconds)}
      />
      <KpiCard
        icon={<CheckCircleOutlined />}
        iconClassName="bg-emerald-100! text-emerald-700!"
        label="Выполнено задач"
        value={totals.totalTasks}
      />
      <KpiCard
        icon={<FireOutlined />}
        iconClassName="bg-amber-100! text-amber-700!"
        label="Активных таймеров"
        value={totals.activeCount}
      />
    </div>
  );
};
