import { HttpStatus } from '../config/http-status';

interface IErrorBody {
  error?: string;
  message?: string;
}

export class ApiError extends Error {
  readonly status: number;

  constructor(message: string, status: number) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
  }
}

export const toApiError = async (response: Response, fallbackMessage: string): Promise<ApiError> => {
  const body = (await response.json().catch(() => null)) as IErrorBody | null;
  return new ApiError(body?.error ?? body?.message ?? fallbackMessage, response.status);
};

export const isUnauthorizedError = (error: unknown): boolean =>
  error instanceof ApiError && error.status === HttpStatus.UNAUTHORIZED;

export const isClientError = (error: unknown): boolean =>
  error instanceof ApiError && error.status < HttpStatus.INTERNAL_SERVER_ERROR;
