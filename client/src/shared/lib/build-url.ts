export type TQueryParams = Record<string, string | number | boolean | undefined | null>;

export const buildUrl = (url: string, params?: TQueryParams): string => {
  const queryParams = new URLSearchParams();
  Object.entries(params ?? {}).forEach(([paramKey, paramValue]) => {
    if (paramValue !== undefined && paramValue !== null && paramValue !== '') {
      queryParams.append(paramKey, String(paramValue));
    }
  });
  const queryString = queryParams.toString();
  return queryString ? `${url}?${queryString}` : url;
};

export const getBrowserTimezone = (): string => Intl.DateTimeFormat().resolvedOptions().timeZone ?? '';
