import React, { useCallback, useEffect, useMemo, useState } from 'react';
import { IEmployeeOption } from '@/entities/employee';
import { IDailyReportRow, ISummaryReport, ITimelinePoint } from '@/entities/report';
import { IPeriodFilterValue, PeriodFilter } from '@/features/period-filter';
import { ChartKinds, LazyReportChart, TOP_EMPLOYEES_LIMIT } from '@/features/report-charts';
import { IPage, useGetQuery } from '@/shared/api';
import { ApiRoutes, CacheKeys } from '@/shared/config';
import {
  clampPage,
  createTableSortHandler,
  INITIAL_PAGINATION,
  IPaginationState,
  ISortState,
  toTablePagination
} from '@/shared/lib';
import { If } from '@/shared/ui';
import { createReportColumns } from './lib';
import { EMPTY_TOTALS, IReportsWidgetProps, ReportViews, TReportFilterState, TReportView } from './model';
import { RenderReportsBody } from './ui/renderBody';
import { RenderKpiGrid, RenderReportsHeader } from './ui/renderJSX';

export const ReportsWidget: React.FC<IReportsWidgetProps> = ({ className = '' }) => {
  const [filter, setFilter] = useState<TReportFilterState>({});
  const [view, setView] = useState<TReportView>(ReportViews.SUMMARY);
  const [pagination, setPagination] = useState<IPaginationState>(INITIAL_PAGINATION);
  const [sorting, setSorting] = useState<ISortState>({});

  const isDailyView = view === ReportViews.DAILY;
  const hasPeriod = Boolean(filter.startDate && filter.endDate);

  const params = useMemo(
    () => ({ startDate: filter.startDate, endDate: filter.endDate, employeeId: filter.employeeId, department: filter.department }),
    [filter]
  );
  const pageParams = useMemo(() => ({ ...params, ...sorting, ...pagination }), [params, sorting, pagination]);

  const { data: employees = [] } = useGetQuery<IEmployeeOption[]>({
    key: CacheKeys.EMPLOYEE_OPTIONS,
    url: ApiRoutes.EMPLOYEES_OPTIONS,
    params: { includeInactive: true }
  });

  const { data: summary, isLoading, isFetching } = useGetQuery<ISummaryReport>({
    key: CacheKeys.REPORTS_SUMMARY,
    url: ApiRoutes.REPORTS_SUMMARY,
    params: pageParams,
    options: { placeholderData: (previous) => previous }
  });

  const { data: topSummary, isLoading: isTopLoading } = useGetQuery<ISummaryReport>({
    key: CacheKeys.REPORTS_SUMMARY,
    url: ApiRoutes.REPORTS_SUMMARY,
    params: { ...params, page: 1, pageSize: TOP_EMPLOYEES_LIMIT },
    enabled: !isDailyView
  });

  const { data: dailyPage, isLoading: isDailyLoading, isFetching: isDailyFetching } = useGetQuery<IPage<IDailyReportRow>>({
    key: CacheKeys.REPORTS_DAILY,
    url: ApiRoutes.REPORTS_DAILY,
    params: pageParams,
    enabled: isDailyView && hasPeriod,
    options: { placeholderData: (previous) => previous }
  });

  const { data: timeline = [], isLoading: isTimelineLoading } = useGetQuery<ITimelinePoint[]>({
    key: CacheKeys.REPORTS_TIMELINE,
    url: ApiRoutes.REPORTS_TIMELINE,
    params,
    enabled: isDailyView && hasPeriod
  });

  const reports = summary?.items ?? [];
  const totals = summary?.totals ?? EMPTY_TOTALS;
  const dailyRows = dailyPage?.items ?? [];
  const activeTotal = (isDailyView ? dailyPage?.total : summary?.total) ?? 0;

  useEffect(() => {
    setPagination((current) => clampPage(current, isDailyView ? dailyPage?.total : summary?.total));
  }, [isDailyView, dailyPage?.total, summary?.total]);

  const columns = useMemo(() => createReportColumns(totals.maxDurationSeconds, sorting), [totals.maxDurationSeconds, sorting]);

  const resetPage = useCallback(() => setPagination((current) => ({ ...current, page: 1 })), []);

  const handleFilterChange = useCallback(
    (value: IPeriodFilterValue) => {
      setFilter((current) => ({ ...value, department: current.department }));
      resetPage();
    },
    [resetPage]
  );

  const handleSearch = useCallback(
    (department: string) => {
      setFilter((current) => ({ ...current, department }));
      resetPage();
    },
    [resetPage]
  );

  const handleResetFilter = useCallback(() => {
    setFilter({});
    resetPage();
  }, [resetPage]);

  const handleViewChange = useCallback(
    (value: TReportView) => {
      setView(value);
      setSorting({});
      resetPage();
    },
    [resetPage]
  );

  const handleTableChange = useMemo(
    () =>
      createTableSortHandler<object>((next) => {
        setSorting(next);
        resetPage();
      }),
    [resetPage]
  );

  const isReportEmpty = !isLoading && (reports.length === 0 || totals.totalSeconds === 0);
  const isDailyEmpty = !isDailyLoading && dailyRows.length === 0;
  const isExportDisabled = isDailyView ? !hasPeriod || isDailyEmpty : isReportEmpty;
  const tablePagination = toTablePagination(pagination, activeTotal, setPagination);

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

      <If condition={!isDailyView || hasPeriod}>
        <LazyReportChart
          kind={isDailyView ? ChartKinds.TIMELINE : ChartKinds.TOP_EMPLOYEES}
          timeline={timeline}
          topEmployees={topSummary?.items ?? []}
          isLoading={isDailyView ? isTimelineLoading : isTopLoading}
        />
      </If>

      <RenderReportsBody
        isDailyView={isDailyView}
        hasPeriod={hasPeriod}
        department={filter.department ?? ''}
        sorting={sorting}
        reports={reports}
        columns={columns}
        isReportLoading={isLoading || isFetching}
        isReportEmpty={isReportEmpty}
        reportPagination={tablePagination}
        dailyRows={dailyRows}
        isDailyLoading={isDailyLoading || isDailyFetching}
        isDailyEmpty={isDailyEmpty}
        dailyPagination={tablePagination}
        onSearch={handleSearch}
        onTableChange={handleTableChange}
      />
    </div>
  );
};
