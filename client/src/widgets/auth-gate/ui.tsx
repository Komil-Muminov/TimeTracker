import { useQueryClient } from '@tanstack/react-query';
import { Spin } from 'antd';
import React, { useCallback } from 'react';
import { ILoginDto, IUser, SessionContext } from '@/entities/user';
import { AuthLoginForm } from '@/features/auth-login';
import { replaceSessionCache, useGetQuery, useMutationQuery } from '@/shared/api';
import { ApiRoutes, CacheKeys } from '@/shared/config';
import { If } from '@/shared/ui';
import { IAuthGateProps } from './model';

export const AuthGateWidget: React.FC<IAuthGateProps> = ({ children }) => {
  const queryClient = useQueryClient();

  const { data: sessionUser, isLoading, isError } = useGetQuery<IUser | null>({
    key: CacheKeys.SESSION,
    url: ApiRoutes.AUTH_ME,
    options: { retry: false }
  });

  const currentUser = isError ? null : (sessionUser ?? null);

  const {
    mutate: login,
    isPending: isLoggingIn,
    error: loginError
  } = useMutationQuery<IUser, ILoginDto>({
    url: ApiRoutes.AUTH_LOGIN,
    method: 'POST',
    onSuccess: (user) => {
      replaceSessionCache(queryClient, user);
    }
  });

  const handleLogin = useCallback(
    (dto: ILoginDto) => {
      login(dto);
    },
    [login]
  );

  return (
    <>
      <If condition={isLoading}>
        <div className="auth-gate__loader min-h-screen! flex! items-center! justify-center! bg-slate-50!">
          <Spin size="large" tip="Проверяем сессию..." />
        </div>
      </If>

      <If condition={!isLoading && !currentUser}>
        <AuthLoginForm isSubmitting={isLoggingIn} errorMessage={loginError?.message} onSubmit={handleLogin} />
      </If>

      <If condition={!isLoading && currentUser}>
        <SessionContext.Provider value={currentUser}>{children}</SessionContext.Provider>
      </If>
    </>
  );
};
