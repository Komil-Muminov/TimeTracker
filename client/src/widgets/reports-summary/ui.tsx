import { Table } from 'antd';
import React, { useCallback, useMemo, useState } from 'react';
import { IEmployee } from '@/entities/employee';
import { IDailyReportRow, IEmployeeReportSummary } from '@/entities/report';
import { IPeriodFilterValue, PeriodFilter } from '@/features/period-filter';
import { ReportDailyTable } from '@/features/report-daily-table';
import { useGetQuery } from '@/shared/api';
import { ApiRoutes, CacheKeys } from '@/shared/config';
import { EmptyState, If } from '@/shared/ui';
import { calculateTotals, createReportColumns } from './lib';
import { IReportsWidgetProps, ReportViews, TReportFilterState, TReportView } from './model';
import { RenderKpiGrid, RenderReportsHeader } from './ui/renderJSX';

export const ReportsWidget: React.FC<IReportsWidgetProps> = ({ className = '' }) => {
  const [filter, setFilter] = useState<TReportFilterState>({});
  const [view, setView] = useState<TReportView>(ReportViews.SUMMARY);

  const isDailyView = view === ReportViews.DAILY;
  const hasPeriod = Boolean(filter.startDate && filter.endDate);

  const params = useMemo(
    () => ({ startDate: filter.startDate, endDate: filter.endDate, employeeId: filter.employeeId }),
    [filter]
  );

  const { data: employees = [] } = useGetQuery<IEmployee[]>({
    key: CacheKeys.EMPLOYEES,
    url: ApiRoutes.EMPLOYEES_SEARCH,
    params: { includeInactive: true }
  });

  const { data: reports = [], isLoading } = useGetQuery<IEmployeeReportSummary[]>({
    key: CacheKeys.REPORTS_SUMMARY,
    url: ApiRoutes.REPORTS_SUMMARY,
    params
  });

  const { data: dailyRows = [], isLoading: isDailyLoading } = useGetQuery<IDailyReportRow[]>({
    key: CacheKeys.REPORTS_DAILY,
    url: ApiRoutes.REPORTS_DAILY,
    params,
    enabled: isDailyView && hasPeriod
  });

  const totals = useMemo(() => calculateTotals(reports), [reports]);

  const maxDuration = useMemo(() => Math.max(...reports.map((r) => r.totalDurationSeconds), 0), [reports]);

  const columns = useMemo(() => createReportColumns(maxDuration), [maxDuration]);

  const handleFilterChange = useCallback((value: IPeriodFilterValue) => setFilter(value), []);

  const handleResetFilter = useCallback(() => setFilter({}), []);

  const handleViewChange = useCallback((value: TReportView) => setView(value), []);

  const isReportEmpty = !isLoading && (reports.length === 0 || totals.totalSeconds === 0);
  const isDailyEmpty = !isDailyLoading && dailyRows.length === 0;
  const isExportDisabled = isDailyView ? !hasPeriod || isDailyEmpty : isReportEmpty;

  return (
    <div className={`reports-widget__container flex! flex-col! gap-6! ${className}`}>
      <RenderReportsHeader
        view={view}
        exportUrl={isDailyView ? ApiRoutes.REPORTS_EXPORT_DAILY : ApiRoutes.REPORTS_EXPORT_SUMMARY}
        exportParams={params}
        isExportDisabled={isExportDisabled}
        onViewChange={handleViewChange}
      />

      <PeriodFilter employees={employees} value={filter} onChange={handleFilterChange} onReset={handleResetFilter} />

      <RenderKpiGrid totals={totals} />

      <div className="reports-widget__table-box bg-white! rounded-2xl! border! border-slate-200/80! shadow-xs! overflow-hidden!">
        <If condition={!isDailyView && isReportEmpty}>
          <EmptyState
            title="Пустой отчёт"
            description="За выбранный период времени нет данных об отработанных часах. Попробуйте выбрать другой диапазон дат или сбросить фильтр."
          />
        </If>

        <If condition={!isDailyView && !isReportEmpty}>
          <Table
            dataSource={reports}
            columns={columns}
            rowKey="employeeId"
            loading={isLoading}
            pagination={false}
            scroll={{ x: 700 }}
          />
        </If>

        <If condition={isDailyView && !hasPeriod}>
          <EmptyState
            title="Выберите период"
            description="Детализация по дням строится для конкретного диапазона дат — укажите начало и конец периода в фильтре."
          />
        </If>

        <If condition={isDailyView && hasPeriod && isDailyEmpty}>
          <EmptyState title="Нет данных по дням" description="За выбранный период нет завершённых записей времени." />
        </If>

        <If condition={isDailyView && hasPeriod && !isDailyEmpty}>
          <ReportDailyTable rows={dailyRows} isLoading={isDailyLoading} />
        </If>
      </div>
    </div>
  );
};
