export interface User {
  id: string
  username: string
  email: string
  display_name?: string
  avatar_url?: string
  role: 'admin' | 'user'
  created_at: string
}

export interface LoginRequest {
  username: string
  password: string
}

export interface RegisterRequest {
  username: string
  email: string
  password: string
  display_name?: string
}

export interface AuthResponse {
  token: string
  user: User
}