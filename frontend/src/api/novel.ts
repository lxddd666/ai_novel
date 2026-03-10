import axios from './index'
import type { Novel, CreateNovelRequest, UpdateNovelRequest } from '@/types'

export const novelApi = {
  list: async () => {
    const res = await axios.get('/novels')
    // 确保返回数组
    const data = res.data
    return Array.isArray(data) ? data : (data?.data || [])
  },

  getById: (id: number) =>
    axios.get(`/novels/${id}`).then(res => res.data),

  create: (data: CreateNovelRequest) =>
    axios.post('/novels', data).then(res => res.data),

  update: (id: number, data: UpdateNovelRequest) =>
    axios.put(`/novels/${id}`, data).then(res => res.data),

  delete: (id: number) =>
    axios.delete(`/novels/${id}`),
}
