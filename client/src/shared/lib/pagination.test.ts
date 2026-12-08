import { describe, expect, it, vi } from 'vitest';
import { clampPage, getLastPage, INITIAL_PAGINATION, toTablePagination } from './pagination';

describe('пагинация', () => {
  it('считает последнюю страницу', () => {
    expect(getLastPage(0, 20)).toBe(1);
    expect(getLastPage(20, 20)).toBe(1);
    expect(getLastPage(21, 20)).toBe(2);
  });

  it('возвращает на последнюю страницу, если текущей больше нет', () => {
    expect(clampPage({ page: 3, pageSize: 10 }, 15)).toEqual({ page: 2, pageSize: 10 });
    expect(clampPage({ page: 3, pageSize: 10 }, 0)).toEqual({ page: 1, pageSize: 10 });
    expect(clampPage({ page: 2, pageSize: 10 }, 15)).toEqual({ page: 2, pageSize: 10 });
    expect(clampPage({ page: 5, pageSize: 10 }, undefined)).toEqual({ page: 5, pageSize: 10 });
  });

  it('при смене размера страницы сбрасывает на первую', () => {
    const onChange = vi.fn();
    const config = toTablePagination({ page: 3, pageSize: 20 }, 100, onChange);

    config.onChange?.(4, 20);
    config.onChange?.(4, 50);

    expect(onChange).toHaveBeenNthCalledWith(1, { page: 4, pageSize: 20 });
    expect(onChange).toHaveBeenNthCalledWith(2, { page: 1, pageSize: 50 });
    expect(config).toMatchObject({ current: 3, pageSize: 20, total: 100 });
  });

  it('стартует с первой страницы по 20', () => {
    expect(INITIAL_PAGINATION).toEqual({ page: 1, pageSize: 20 });
  });
});
