import { MutationCache, QueryCache, QueryClient } from '@tanstack/react-query';
import { isClientError, isUnauthorizedError, replaceSessionCache } from '@/shared/api';
import { CacheKeys } from '@/shared/config';

const MAX_QUERY_RETRIES = 1;

export const createQueryClient = (): QueryClient => {
  const handleUnauthorized = (error: unknown, isSessionRequest: boolean) => {
    if (isUnauthorizedError(error) && !isSessionRequest) {
      replaceSessionCache(queryClient, null);
    }
  };

  const queryClient: QueryClient = new QueryClient({
    queryCache: new QueryCache({
      onError: (error, query) => handleUnauthorized(error, query.queryKey[0] === CacheKeys.SESSION)
    }),
    mutationCache: new MutationCache({
      onError: (error) => handleUnauthorized(error, false)
    }),
    defaultOptions: {
      queries: {
        refetchOnWindowFocus: false,
        retry: (failureCount, error) => !isClientError(error) && failureCount < MAX_QUERY_RETRIES
      }
    }
  });

  return queryClient;
};
