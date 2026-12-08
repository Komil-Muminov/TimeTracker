import type { TablePaginationConfig } from 'antd';

export const DEFAULT_PAGE_SIZE = 20;
export const MAX_PAGE_SIZE = 100;
export const PAGE_SIZE_OPTIONS = [10, 20, 50, 100];

export interface IPaginationState {
  page: number;
  pageSize: number;
}

export const INITIAL_PAGINATION: IPaginationState = { page: 1, pageSize: DEFAULT_PAGE_SIZE };

export const getLastPage = (total: number, pageSize: number): number => Math.max(1, Math.ceil(total / pageSize));

export const clampPage = (state: IPaginationState, total: number | undefined): IPaginationState => {
  const lastPage = getLastPage(total ?? 0, state.pageSize);
  return total !== undefined && state.page > lastPage ? { ...state, page: lastPage } : state;
};

export const toTablePagination = (
  state: IPaginationState,
  total: number,
  onChange: (next: IPaginationState) => void
): TablePaginationConfig => ({
  current: state.page,
  pageSize: state.pageSize,
  total,
  showSizeChanger: true,
  pageSizeOptions: PAGE_SIZE_OPTIONS,
  showTotal: (count: number) => `Всего: ${count}`,
  onChange: (page: number, pageSize: number) =>
    onChange({ page: pageSize === state.pageSize ? page : 1, pageSize })
});
