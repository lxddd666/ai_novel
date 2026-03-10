import axios from './index'
import type { Item, CreateItemRequest } from '@/types'

export const itemApi = {
  list: (novelId: number) =>
    axios.get<Item[]>(`/novels/${novelId}/items`),

  getById: (id: number) =>
    axios.get<Item>(`/items/${id}`),

  create: (novelId: number, data: CreateItemRequest) =>
    axios.post<Item>(`/novels/${novelId}/items`, data),

  getTimeline: (id: number) =>
    axios.get(`/items/${id}/timeline`),
}
