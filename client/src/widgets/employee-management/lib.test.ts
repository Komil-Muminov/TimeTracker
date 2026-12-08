import { describe, expect, it } from 'vitest';
import { toCreateEmployeeDto, toUpdateEmployeeDto } from './lib';

const values = { name: '  Иван Петров ', position: ' Dev ', department: ' IT ', login: ' ivan ', password: 'secret-123' };

describe('мапперы формы сотрудника', () => {
  it('создание обрезает пробелы', () => {
    expect(toCreateEmployeeDto(values)).toEqual({
      name: 'Иван Петров',
      position: 'Dev',
      department: 'IT',
      login: 'ivan',
      password: 'secret-123'
    });
  });

  it('при обновлении пустые логин и пароль не отправляются', () => {
    const dto = toUpdateEmployeeDto({ ...values, login: '   ', password: '' });
    expect(dto.login).toBeUndefined();
    expect(dto.password).toBeUndefined();
    expect(dto.name).toBe('Иван Петров');
  });
});
