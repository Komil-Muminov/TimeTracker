import { QueryClientProvider } from '@tanstack/react-query';
import { renderHook, waitFor } from '@testing-library/react';
import React from 'react';
import { describe, expect, it, vi } from 'vitest';
import { createTestQueryClient } from '@/test/render';
import { CacheKeys } from '../config/cache-keys';
import { ApiError } from './api-error';
import { useGetQuery } from './use-get-query';

const wrapper: React.FC<{ children: React.ReactNode }> = ({ children }) => (
  <QueryClientProvider client={createTestQueryClient()}>{children}</QueryClientProvider>
);

const mockFetch = (body: unknown, status = 200) =>
  vi.spyOn(globalThis, 'fetch').mockResolvedValue(new Response(JSON.stringify(body), { status }));

describe('useGetQuery', () => {
  it('собирает URL из параметров и отправляет cookie', async () => {
    const fetchSpy = mockFetch([{ id: '1' }]);
    const { result } = renderHook(
      () => useGetQuery({ key: CacheKeys.EMPLOYEES, url: '/api/employees/search', params: { includeInactive: true } }),
      { wrapper }
    );

    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(result.current.data).toEqual([{ id: '1' }]);
    expect(fetchSpy).toHaveBeenCalledWith(
      '/api/employees/search?includeInactive=true',
      expect.objectContaining({ credentials: 'same-origin' })
    );
  });

  it('превращает ответ с ошибкой в ApiError', async () => {
    mockFetch({ error: 'Недостаточно прав для выполнения операции' }, 403);
    const { result } = renderHook(() => useGetQuery({ key: CacheKeys.REPORTS_SUMMARY, url: '/api/reports/summary' }), {
      wrapper
    });

    await waitFor(() => expect(result.current.isError).toBe(true));
    expect(result.current.error).toBeInstanceOf(ApiError);
    expect(result.current.error?.message).toBe('Недостаточно прав для выполнения операции');
  });

  it('не ходит в сеть, пока запрос выключен', () => {
    const fetchSpy = mockFetch([]);
    renderHook(() => useGetQuery({ key: CacheKeys.REPORTS_DAILY, url: '/api/reports/daily', enabled: false }), {
      wrapper
    });

    expect(fetchSpy).not.toHaveBeenCalled();
  });
});
