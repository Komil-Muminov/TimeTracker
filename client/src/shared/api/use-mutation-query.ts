import { useMutation, useQueryClient } from '@tanstack/react-query';
import { TCacheKeys } from '../config/cache-keys';
import { toApiError } from './api-error';

type THttpMethod = 'POST' | 'PATCH' | 'PUT' | 'DELETE';

interface IUseMutationQueryOptions<TData, TVariables> {
  url: string | ((variables: TVariables) => string);
  method?: THttpMethod;
  invalidateKeys?: TCacheKeys[];
  onSuccess?: (data: TData, variables: TVariables) => void;
  onError?: (error: Error, variables: TVariables) => void;
}

export const useMutationQuery = <TData = unknown, TVariables = unknown>({
  url,
  method = 'POST',
  invalidateKeys,
  onSuccess,
  onError
}: IUseMutationQueryOptions<TData, TVariables>) => {
  const queryClient = useQueryClient();

  return useMutation<TData, Error, TVariables>({
    mutationFn: async (variables: TVariables) => {
      const targetUrl = typeof url === 'function' ? url(variables) : url;

      const isBodyAllowed = method !== 'DELETE' || (variables && typeof variables === 'object');
      const body = isBodyAllowed && variables ? JSON.stringify(variables) : undefined;

      const response = await fetch(targetUrl, {
        method,
        credentials: 'same-origin',
        headers: {
          'Content-Type': 'application/json'
        },
        body
      });

      if (!response.ok) {
        throw await toApiError(response, 'Ошибка при выполнении операции');
      }

      return response.json();
    },
    onSuccess: (data, variables) => {
      if (invalidateKeys && invalidateKeys.length > 0) {
        invalidateKeys.forEach((key) => {
          queryClient.invalidateQueries({ queryKey: [key] });
        });
      }
      onSuccess?.(data, variables);
    },
    onError: (error, variables) => {
      onError?.(error, variables);
    }
  });
};
