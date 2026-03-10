import axios from './index'
import type { Chapter, CreateChapterRequest, UpdateChapterRequest } from '@/types'

export const chapterApi = {
  list: (novelId: number) =>
    axios.get<Chapter[]>(`/novels/${novelId}/chapters`),

  getById: (id: number) =>
    axios.get<Chapter>(`/chapters/${id}`),

  create: (novelId: number, data: CreateChapterRequest) =>
    axios.post<Chapter>(`/novels/${novelId}/chapters`, data),

  update: (id: number, data: UpdateChapterRequest) =>
    axios.put<Chapter>(`/chapters/${id}`, data),

  delete: (id: number) =>
    axios.delete(`/chapters/${id}`),

  generateOutline: (id: number) =>
    axios.post(`/chapters/${id}/generate-outline`),

  generateContent: (id: number) =>
    axios.post(`/chapters/${id}/generate-content`),
}
