import client from './client'
import type { Comment, PaginatedResponse, CreateCommentRequest } from '@/types/comment'

export const commentApi = {
  list(documentId: string, page: number = 1, pageSize: number = 20) {
    return client.get<PaginatedResponse<Comment>>('/comments', {
      params: { document_id: documentId, page, page_size: pageSize },
    })
  },

  create(data: CreateCommentRequest) {
    return client.post<Comment>('/comments', data)
  },

  delete(id: string) {
    return client.delete(`/comments/${id}`)
  },

  like(id: string) {
    return client.post(`/comments/${id}/like`)
  },
}