import { act, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { SearchInput } from './ui';

describe('SearchInput', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it('отправляет запрос после паузы в наборе, а не на каждую букву', () => {
    const onChange = vi.fn();
    render(<SearchInput value="" placeholder="Поиск" onChange={onChange} />);
    const input = screen.getByPlaceholderText('Поиск');

    fireEvent.change(input, { target: { value: 'И' } });
    fireEvent.change(input, { target: { value: 'Ива' } });
    act(() => vi.advanceTimersByTime(100));
    expect(onChange).not.toHaveBeenCalled();

    act(() => vi.advanceTimersByTime(400));
    expect(onChange).toHaveBeenCalledTimes(1);
    expect(onChange).toHaveBeenCalledWith('Ива');
  });

  it('не дёргает запрос, если меняются только пробелы', () => {
    const onChange = vi.fn();
    render(<SearchInput value="api" placeholder="Поиск" onChange={onChange} />);

    fireEvent.change(screen.getByPlaceholderText('Поиск'), { target: { value: ' api ' } });
    act(() => vi.advanceTimersByTime(500));

    expect(onChange).not.toHaveBeenCalled();
  });
});
