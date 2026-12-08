import { IUpdatePasswordDto } from '@/entities/user';

export interface IPasswordChangeProps {
  isOpen: boolean;
  isSubmitting: boolean;
  onClose: () => void;
  onSubmit: (dto: IUpdatePasswordDto) => void;
}

export interface IPasswordChangeFormValues extends IUpdatePasswordDto {
  confirmPassword: string;
}

export const PASSWORD_MIN_LENGTH = 8;
