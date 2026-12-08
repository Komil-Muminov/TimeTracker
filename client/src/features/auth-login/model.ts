import { ILoginDto } from '@/entities/user';

export interface IAuthLoginProps {
  isSubmitting: boolean;
  errorMessage?: string;
  onSubmit: (dto: ILoginDto) => void;
}

export type TLoginFormState = ILoginDto;
