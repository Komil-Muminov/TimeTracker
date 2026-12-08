import { createContext, useContext } from 'react';
import { IUser, UserRoles } from './model';

export const SessionContext = createContext<IUser | null>(null);

export const useCurrentUser = (): IUser | null => useContext(SessionContext);

export const isAdminUser = (user: IUser | null): boolean => user?.role === UserRoles.ADMIN;
