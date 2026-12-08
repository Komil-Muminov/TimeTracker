import { describe, expect, it } from 'vitest';
import { fromTableSorter, toColumnSortOrder } from './sorting';

describe('сортировка таблиц', () => {
  it('переводит состояние в порядок колонки antd', () => {
    expect(toColumnSortOrder({ sortBy: 'name', sortOrder: 'asc' }, 'name')).toBe('ascend');
    expect(toColumnSortOrder({ sortBy: 'name', sortOrder: 'desc' }, 'name')).toBe('descend');
    expect(toColumnSortOrder({ sortBy: 'name', sortOrder: 'asc' }, 'day')).toBeNull();
  });

  it('берёт ключ колонки и направление из сортера antd', () => {
    expect(fromTableSorter({ columnKey: 'durationSeconds', order: 'ascend' })).toEqual({ sortBy: 'durationSeconds', sortOrder: 'asc' });
    expect(fromTableSorter([{ columnKey: 'day', order: 'descend' }])).toEqual({ sortBy: 'day', sortOrder: 'desc' });
  });

  it('сброс сортировки возвращает серверный порядок по умолчанию', () => {
    expect(fromTableSorter({ columnKey: 'day', order: undefined })).toEqual({});
  });
});
