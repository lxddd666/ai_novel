import { create } from 'zustand'
import type { User, LoginRequest, RegisterRequest, AuthResponse } from '@/types'
import { authApi } from '@/api/auth'

interface AuthState {
  user: User | null
  token: string | null
  loading: boolean

  login: (data: LoginRequest) => Promise<void>
  register: (data: RegisterRequest) => Promise<void>
  logout: () => void
  fetchUser: () => Promise<void>
}

export const useAuthStore = create<AuthState>((set, get) => ({
  user: null,
  token: localStorage.getItem('token'),
  loading: false,

  login: async (data) => {
    set({ loading: true })
    try {
      const response = await authApi.login(data)
      localStorage.setItem('token', response.token)
      set({ token: response.token, user: response.user })
    } finally {
      set({ loading: false })
    }
  },

  register: async (data) => {
    set({ loading: true })
    try {
      const response = await authApi.register(data)
      localStorage.setItem('token', response.token)
      set({ token: response.token, user: response.user })
    } finally {
      set({ loading: false })
    }
  },

  logout: () => {
    localStorage.removeItem('token')
    set({ token: null, user: null })
  },

  fetchUser: async () => {
    const token = get().token
    if (!token) return

    set({ loading: true })
    try {
      const user = await authApi.me()
      set({ user })
    } catch {
      get().logout()
    } finally {
      set({ loading: false })
    }
  },
}))
