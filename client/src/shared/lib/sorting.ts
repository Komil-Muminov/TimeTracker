import type { TableProps } from 'antd';
import type { SortOrder, SorterResult } from 'antd/es/table/interface';

export const SortOrders = {
  ASC: 'asc',
  DESC: 'desc'
} as const;

export type TSortOrder = (typeof SortOrders)[keyof typeof SortOrders];

export interface ISortState {
  sortBy?: string;
  sortOrder?: TSortOrder;
}

const TableSortActions = { SORT: 'sort' } as const;

export const toColumnSortOrder = (state: ISortState, key: string): SortOrder =>
  state.sortBy === key ? (state.sortOrder === SortOrders.ASC ? 'ascend' : 'descend') : null;

export const fromTableSorter = <T>(sorter: SorterResult<T> | SorterResult<T>[]): ISortState => {
  const current = Array.isArray(sorter) ? sorter[0] : sorter;
  const key = current?.columnKey;
  return current?.order && key
    ? { sortBy: String(key), sortOrder: current.order === 'ascend' ? SortOrders.ASC : SortOrders.DESC }
    : {};
};

export const createTableSortHandler =
  <T>(onSort: (state: ISortState) => void): NonNullable<TableProps<T>['onChange']> =>
  (_pagination, _filters, sorter, extra) => {
    if (extra.action === TableSortActions.SORT) {
      onSort(fromTableSorter(sorter));
    }
  };

export const sortableColumn = (state: ISortState, key: string) => ({
  sorter: true,
  sortOrder: toColumnSortOrder(state, key),
  sortDirections: ['ascend', 'descend'] as SortOrder[]
});
