export const ApiRoutes = {
  AUTH_LOGIN: '/api/auth/login',
  AUTH_LOGOUT: '/api/auth/logout',
  AUTH_ME: '/api/auth/me',
  AUTH_UPDATE_PASSWORD: '/api/auth/update-password',

  EMPLOYEES_SEARCH: '/api/employees/search',
  EMPLOYEES_CREATE: '/api/employees/create',
  EMPLOYEES_UPDATE: (id: string) => `/api/employees/update/${id}`,
  EMPLOYEES_DELETE: (id: string) => `/api/employees/delete/${id}`,

  TIME_ENTRIES_SEARCH: '/api/time-entries/search',
  TIME_ENTRIES_ACTIVE: '/api/time-entries/active',
  TIME_ENTRIES_START: '/api/time-entries/start',
  TIME_ENTRIES_STOP: (id: string) => `/api/time-entries/stop/${id}`,
  TIME_ENTRIES_MANUAL_CREATE: '/api/time-entries/manual-create',
  TIME_ENTRIES_UPDATE: (id: string) => `/api/time-entries/update/${id}`,
  TIME_ENTRIES_DELETE: (id: string) => `/api/time-entries/delete/${id}`,

  REPORTS_SUMMARY: '/api/reports/summary'
} as const;
