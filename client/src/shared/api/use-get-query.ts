import { useQuery, UseQueryOptions } from '@tanstack/react-query';
import { TCacheKeys } from '../config/cache-keys';
import { toApiError } from './api-error';

interface IUseGetQueryOptions<TData> {
  key: TCacheKeys | [TCacheKeys, ...unknown[]];
  url: string;
  params?: Record<string, string | number | undefined | null>;
  enabled?: boolean;
  refetchInterval?: number | false;
  options?: Omit<UseQueryOptions<TData, Error>, 'queryKey' | 'queryFn'>;
}

export const useGetQuery = <TData>({
  key,
  url,
  params,
  enabled = true,
  refetchInterval = false,
  options
}: IUseGetQueryOptions<TData>) => {
  const queryKey = Array.isArray(key) ? key : [key];

  return useQuery<TData, Error>({
    queryKey: [...queryKey, params],
    queryFn: async () => {
      const queryParams = new URLSearchParams();
      if (params) {
        Object.entries(params).forEach(([paramKey, paramValue]) => {
          if (paramValue !== undefined && paramValue !== null && paramValue !== '') {
            queryParams.append(paramKey, String(paramValue));
          }
        });
      }

      const queryString = queryParams.toString();
      const requestUrl = queryString ? `${url}?${queryString}` : url;

      const response = await fetch(requestUrl, {
        credentials: 'same-origin',
        headers: {
          'Content-Type': 'application/json'
        }
      });

      if (!response.ok) {
        throw await toApiError(response, 'Ошибка сетевого запроса');
      }

      return response.json();
    },
    enabled,
    refetchInterval,
    ...options
  });
};
