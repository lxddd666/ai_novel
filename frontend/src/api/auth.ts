import axios from './index'
import type { User, AuthResponse, LoginRequest, RegisterRequest } from '@/types'

export const authApi = {
  login: (data: LoginRequest) =>
    axios.post<AuthResponse>('/auth/login', data),

  register: (data: RegisterRequest) =>
    axios.post<AuthResponse>('/auth/register', data),

  me: () =>
    axios.get<User>('/auth/me'),
}
