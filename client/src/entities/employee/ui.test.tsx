import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { buildEmployee } from '@/test/fixtures';
import { EmployeeCard } from './ui';

describe('EmployeeCard', () => {
  it('показывает данные активного сотрудника без метки неактивности', () => {
    render(<EmployeeCard employee={buildEmployee()} />);

    expect(screen.getByText('Иван Петров')).toBeInTheDocument();
    expect(screen.getByText('@ivan')).toBeInTheDocument();
    expect(screen.queryByText('Неактивен')).not.toBeInTheDocument();
  });

  it('помечает деактивированного сотрудника', () => {
    render(<EmployeeCard employee={buildEmployee({ isActive: false, login: null })} />);

    expect(screen.getByText('Неактивен')).toBeInTheDocument();
    expect(screen.queryByText(/^@/)).not.toBeInTheDocument();
  });
});
