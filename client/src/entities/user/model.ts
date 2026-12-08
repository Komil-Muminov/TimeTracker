export const UserRoles = {
  ADMIN: 'admin',
  EMPLOYEE: 'employee'
} as const;

export type TUserRole = (typeof UserRoles)[keyof typeof UserRoles];

export interface IUser {
  id: string;
  login: string;
  role: TUserRole;
  employeeId: string | null;
  employeeName: string | null;
}

export interface ILoginDto {
  login: string;
  password: string;
}

export interface IUpdatePasswordDto {
  currentPassword: string;
  newPassword: string;
}
