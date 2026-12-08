import { QueryClient } from '@tanstack/react-query';
import { CacheKeys } from '../config/cache-keys';

export const replaceSessionCache = <TSession>(queryClient: QueryClient, session: TSession | null) => {
  queryClient.removeQueries({ predicate: (query) => query.queryKey[0] !== CacheKeys.SESSION });
  queryClient.setQueriesData<TSession | null>({ queryKey: [CacheKeys.SESSION] }, session);
};
