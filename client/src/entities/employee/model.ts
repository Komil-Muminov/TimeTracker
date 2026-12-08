export interface IEmployee {
  id: string;
  name: string;
  position: string;
  department: string;
  login: string | null;
  isActive: boolean;
  createdAt: string;
}

export interface ICreateEmployeeDto {
  name: string;
  position: string;
  department: string;
  login: string;
  password: string;
}

export interface IUpdateEmployeeDto {
  name: string;
  position: string;
  department: string;
  login?: string;
  password?: string;
}
