export interface Document {
  id: string
  title: string
  content: string
  summary?: string
  author_id: string
  category_id?: string
  status: 'draft' | 'published' | 'archived'
  version: number
  view_count: number
  created_at: string
  updated_at: string
}

export interface DocumentQuery {
  page?: number
  page_size?: number
  category_id?: string
  status?: string
  keyword?: string
}

export interface CreateDocumentRequest {
  title: string
  content: string
  summary?: string
  category_id?: string
}

export interface UpdateDocumentRequest {
  title?: string
  content?: string
  summary?: string
  category_id?: string
  status?: string
}

export interface PaginatedResponse<T> {
  items: T[]
  total: number
  page: number
  page_size: number
}