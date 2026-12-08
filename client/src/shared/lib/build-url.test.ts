import { describe, expect, it } from 'vitest';
import { buildUrl, getBrowserTimezone } from './build-url';

describe('buildUrl', () => {
  it('возвращает адрес без параметров как есть', () => {
    expect(buildUrl('/api/time-entries/search')).toBe('/api/time-entries/search');
    expect(buildUrl('/api/time-entries/search', {})).toBe('/api/time-entries/search');
  });

  it('пропускает пустые значения и сохраняет false', () => {
    const url = buildUrl('/api/employees/search', {
      employeeId: undefined,
      startDate: null,
      endDate: '',
      includeInactive: false,
      page: 0
    });
    expect(url).toBe('/api/employees/search?includeInactive=false&page=0');
  });

  it('кодирует спецсимволы', () => {
    const url = buildUrl('/api/reports/daily', { startDate: '2026-11-01T00:00:00+05:00', timezone: 'Asia/Dushanbe' });
    expect(url).toBe('/api/reports/daily?startDate=2026-11-01T00%3A00%3A00%2B05%3A00&timezone=Asia%2FDushanbe');
  });
});

describe('getBrowserTimezone', () => {
  it('отдаёт IANA-зону браузера', () => {
    expect(getBrowserTimezone()).toBe(Intl.DateTimeFormat().resolvedOptions().timeZone);
  });
});
