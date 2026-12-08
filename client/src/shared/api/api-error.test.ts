import { describe, expect, it } from 'vitest';
import { ApiError, isClientError, isUnauthorizedError, toApiError } from './api-error';

const jsonResponse = (body: unknown, status: number) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } });

describe('toApiError', () => {
  it('берёт текст ошибки сервера и статус', async () => {
    const error = await toApiError(jsonResponse({ error: 'Сотрудник деактивирован' }, 400), 'Запасной текст');
    expect(error).toBeInstanceOf(ApiError);
    expect(error.message).toBe('Сотрудник деактивирован');
    expect(error.status).toBe(400);
  });

  it('использует запасной текст для тела без JSON', async () => {
    const error = await toApiError(new Response('<html>', { status: 502 }), 'Сервер недоступен');
    expect(error.message).toBe('Сервер недоступен');
    expect(error.status).toBe(502);
  });
});

describe('классификация ошибок', () => {
  it('распознаёт 401 и клиентские ошибки', () => {
    expect(isUnauthorizedError(new ApiError('x', 401))).toBe(true);
    expect(isUnauthorizedError(new ApiError('x', 403))).toBe(false);
    expect(isUnauthorizedError(new Error('x'))).toBe(false);
    expect(isClientError(new ApiError('x', 409))).toBe(true);
    expect(isClientError(new ApiError('x', 500))).toBe(false);
  });
});
