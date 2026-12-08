import { QueryClientProvider } from '@tanstack/react-query';
import { act, renderHook, waitFor } from '@testing-library/react';
import React from 'react';
import { describe, expect, it, vi } from 'vitest';
import { createTestQueryClient } from '@/test/render';
import { CacheKeys } from '../config/cache-keys';
import { useMutationQuery } from './use-mutation-query';

describe('useMutationQuery', () => {
  it('шлёт тело, вызывает onSuccess и инвалидирует ключи', async () => {
    const queryClient = createTestQueryClient();
    const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries');
    const onSuccess = vi.fn();
    const fetchSpy = vi.spyOn(globalThis, 'fetch').mockResolvedValue(new Response(JSON.stringify({ id: '7' })));
    const wrapper: React.FC<{ children: React.ReactNode }> = ({ children }) => (
      <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
    );
    const { result } = renderHook(
      () =>
        useMutationQuery<{ id: string }, string>({
          url: (id) => `/api/employees/deactivate/${id}`,
          method: 'PATCH',
          invalidateKeys: [CacheKeys.EMPLOYEES, CacheKeys.REPORTS_DAILY],
          onSuccess
        }),
      { wrapper }
    );

    act(() => result.current.mutate('7'));

    await waitFor(() => expect(onSuccess).toHaveBeenCalledWith({ id: '7' }, '7'));
    expect(fetchSpy).toHaveBeenCalledWith('/api/employees/deactivate/7', expect.objectContaining({ method: 'PATCH' }));
    expect(invalidateSpy).toHaveBeenCalledWith({ queryKey: [CacheKeys.EMPLOYEES] });
    expect(invalidateSpy).toHaveBeenCalledWith({ queryKey: [CacheKeys.REPORTS_DAILY] });
  });

  it('передаёт текст ошибки сервера в onError', async () => {
    const onError = vi.fn();
    vi.spyOn(globalThis, 'fetch').mockResolvedValue(
      new Response(JSON.stringify({ error: 'Время пересекается с другой записью этого сотрудника' }), { status: 409 })
    );
    const wrapper: React.FC<{ children: React.ReactNode }> = ({ children }) => (
      <QueryClientProvider client={createTestQueryClient()}>{children}</QueryClientProvider>
    );
    const { result } = renderHook(() => useMutationQuery({ url: '/api/time-entries/manual-create', onError }), {
      wrapper
    });

    act(() => result.current.mutate({}));

    await waitFor(() => expect(onError).toHaveBeenCalled());
    expect(onError.mock.calls[0]?.[0]?.message).toBe('Время пересекается с другой записью этого сотрудника');
  });
});
