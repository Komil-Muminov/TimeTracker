import { ClockCircleOutlined, KeyOutlined, LogoutOutlined, UserOutlined } from '@ant-design/icons';
import { useQueryClient } from '@tanstack/react-query';
import { App, Button } from 'antd';
import React, { useCallback, useMemo, useState } from 'react';
import { isAdminUser, IUpdatePasswordDto, useCurrentUser } from '@/entities/user';
import { PasswordChangeModal } from '@/features/password-change';
import { replaceSessionCache, useMutationQuery } from '@/shared/api';
import { ApiRoutes, AppRoutes } from '@/shared/config';
import { Tooltip } from '@/shared/ui';
import { getVisibleNavItems } from './lib';
import { IHeaderProps, RoleLabels } from './model';

export const HeaderWidget: React.FC<IHeaderProps> = ({ currentPath, onNavigate }) => {
  const { message } = App.useApp();
  const queryClient = useQueryClient();
  const currentUser = useCurrentUser();
  const isAdmin = isAdminUser(currentUser);
  const [isPasswordModalOpen, setIsPasswordModalOpen] = useState(false);

  const navItems = useMemo(() => getVisibleNavItems(isAdmin), [isAdmin]);

  const { mutate: logout, isPending: isLoggingOut } = useMutationQuery<unknown, void>({
    url: ApiRoutes.AUTH_LOGOUT,
    method: 'POST',
    onSuccess: () => {
      replaceSessionCache(queryClient, null);
    },
    onError: (err) => {
      message.error(err.message || 'Не удалось выйти из системы');
    }
  });

  const { mutate: updatePassword, isPending: isUpdatingPassword } = useMutationQuery<unknown, IUpdatePasswordDto>({
    url: ApiRoutes.AUTH_UPDATE_PASSWORD,
    method: 'POST',
    onSuccess: () => {
      message.success('Пароль изменён');
      setIsPasswordModalOpen(false);
    },
    onError: (err) => {
      message.error(err.message || 'Не удалось сменить пароль');
    }
  });

  const handleLogout = useCallback(() => {
    logout();
  }, [logout]);

  const handleOpenPasswordModal = useCallback(() => setIsPasswordModalOpen(true), []);

  const handleClosePasswordModal = useCallback(() => setIsPasswordModalOpen(false), []);

  return (
    <header className="app-header__container bg-white! border-b! border-slate-200! sticky! top-0! z-50! shadow-xs!">
      <div className="app-header__content max-w-7xl! mx-auto! px-4! sm:px-6! h-16! flex! items-center! justify-between! gap-4!">
        <div
          className="app-header__logo flex! items-center! gap-3! cursor-pointer!"
          onClick={() => onNavigate(AppRoutes.TRACKER)}
        >
          <div className="app-header__logo-icon w-10! h-10! rounded-xl! bg-gradient-to-tr! from-sky-600! to-indigo-600! text-white! flex! items-center! justify-center! text-lg! font-black! shadow-sm!">
            <ClockCircleOutlined />
          </div>
          <span className="app-header__title hidden! sm:inline! font-black! text-slate-900! text-lg! tracking-tight!">
            Time<span className="text-sky-600!">Tracker</span>
          </span>
        </div>

        <nav className="app-header__nav flex! items-center! gap-2!">
          {navItems.map((item) => (
            <Button
              key={item.route}
              type={currentPath === item.route ? 'primary' : 'text'}
              icon={item.icon}
              onClick={() => onNavigate(item.route)}
              className={
                currentPath === item.route
                  ? 'bg-sky-600! font-semibold!'
                  : 'text-slate-600! font-medium! hover:bg-slate-100!'
              }
            >
              <span className="app-header__nav-label hidden! md:inline!">{item.label}</span>
            </Button>
          ))}
        </nav>

        <div className="app-header__user flex! items-center! gap-3!">
          <div className="app-header__user-avatar w-9! h-9! rounded-full! bg-slate-100! text-slate-600! flex! items-center! justify-center!">
            <UserOutlined />
          </div>
          <div className="app-header__user-meta hidden! sm:flex! flex-col! leading-tight!">
            <span className="app-header__user-name text-sm! font-semibold! text-slate-800!">
              {currentUser?.employeeName ?? currentUser?.login}
            </span>
            <span className="app-header__user-role text-xs! text-slate-500!">
              {currentUser ? RoleLabels[currentUser.role] : ''}
            </span>
          </div>
          <Tooltip title="Сменить пароль">
            <Button
              type="text"
              icon={<KeyOutlined />}
              onClick={handleOpenPasswordModal}
              className="app-header__password text-slate-500! hover:text-sky-600! hover:bg-sky-50!"
            />
          </Tooltip>
          <Tooltip title="Выйти">
            <Button
              type="text"
              icon={<LogoutOutlined />}
              loading={isLoggingOut}
              onClick={handleLogout}
              className="app-header__logout text-slate-500! hover:text-red-600! hover:bg-red-50!"
            />
          </Tooltip>
        </div>
      </div>

      <PasswordChangeModal
        isOpen={isPasswordModalOpen}
        isSubmitting={isUpdatingPassword}
        onClose={handleClosePasswordModal}
        onSubmit={updatePassword}
      />
    </header>
  );
};
