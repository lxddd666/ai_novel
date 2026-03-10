import axios from './index'
import type { AiConfig, CreateAiConfigRequest, UpdateAiConfigRequest } from '@/types'

export const aiConfigApi = {
  list: () =>
    axios.get<AiConfig[]>('/ai-configs'),

  getById: (id: number) =>
    axios.get<AiConfig>(`/ai-configs/${id}`),

  create: (data: CreateAiConfigRequest) =>
    axios.post<AiConfig>('/ai-configs', data),

  update: (id: number, data: UpdateAiConfigRequest) =>
    axios.put<AiConfig>(`/ai-configs/${id}`, data),

  delete: (id: number) =>
    axios.delete(`/ai-configs/${id}`),
}
