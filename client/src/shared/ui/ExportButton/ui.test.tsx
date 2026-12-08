import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import * as buildUrlModule from '../../lib/build-url';
import { ExportButton } from './ui';

describe('ExportButton', () => {
  it('строит ссылку на скачивание с фильтрами и часовым поясом', () => {
    vi.spyOn(buildUrlModule, 'getBrowserTimezone').mockReturnValue('Asia/Dushanbe');
    render(<ExportButton url="/api/time-entries/export" params={{ employeeId: 'e1', startDate: undefined }} hint="Скачать" />);

    const link = screen.getByRole('link', { name: /CSV/ });
    expect(link).toHaveAttribute('href', '/api/time-entries/export?employeeId=e1&timezone=Asia%2FDushanbe');
    expect(link).toHaveAttribute('download');
  });

  it('в выключенном состоянии не даёт скачать', () => {
    render(<ExportButton url="/api/reports/export-daily" hint="Скачать" disabled />);

    const control = screen.getByText('CSV').closest('a');
    expect(control).toHaveAttribute('aria-disabled', 'true');
    expect(control).not.toHaveAttribute('href');
  });
});
