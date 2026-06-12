export interface Comment {
  id: string
  document_id: string
  user_id: string
  content: string
  parent_id?: string
  likes: number
  created_at: string
  updated_at: string
}

export interface CreateCommentRequest {
  document_id: string
  content: string
  parent_id?: string
}

export interface PaginatedResponse<T> {
  items: T[]
  total: number
  page: number
  page_size: number
}