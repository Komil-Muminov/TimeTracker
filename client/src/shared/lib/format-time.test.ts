import { describe, expect, it } from 'vitest';
import { formatDateTime, formatDuration, formatDurationHuman } from './format-time';

describe('formatDuration', () => {
  it('форматирует секунды в ЧЧ:ММ:СС', () => {
    expect(formatDuration(0)).toBe('00:00:00');
    expect(formatDuration(3_725)).toBe('01:02:05');
    expect(formatDuration(90_000)).toBe('25:00:00');
  });

  it('не уходит в минус и отбрасывает дробную часть', () => {
    expect(formatDuration(-5)).toBe('00:00:00');
    expect(formatDuration(59.9)).toBe('00:00:59');
  });
});

describe('formatDurationHuman', () => {
  it('выбирает единицы по величине', () => {
    expect(formatDurationHuman(42)).toBe('42 сек');
    expect(formatDurationHuman(600)).toBe('10 мин');
    expect(formatDurationHuman(5_400)).toBe('1 ч 30 мин');
  });
});

describe('formatDateTime', () => {
  it('возвращает прочерк для пустых и битых значений', () => {
    expect(formatDateTime(null)).toBe('—');
    expect(formatDateTime(undefined)).toBe('—');
    expect(formatDateTime('не дата')).toBe('—');
  });

  it('форматирует валидную дату в русской локали', () => {
    expect(formatDateTime('2026-11-10T08:05:09Z')).toMatch(/\d{2}\.\d{2}\.2026/);
  });
});
