import client from './client'
import type { Document, DocumentQuery, PaginatedResponse, CreateDocumentRequest, UpdateDocumentRequest } from '@/types/document'

export const documentApi = {
  list(query: DocumentQuery) {
    return client.get<PaginatedResponse<Document>>('/documents', { params: query })
  },

  get(id: string) {
    return client.get<Document>(`/documents/${id}`)
  },

  create(data: CreateDocumentRequest) {
    return client.post<Document>('/documents', data)
  },

  update(id: string, data: UpdateDocumentRequest) {
    return client.put<Document>(`/documents/${id}`, data)
  },

  delete(id: string) {
    return client.delete(`/documents/${id}`)
  },
}