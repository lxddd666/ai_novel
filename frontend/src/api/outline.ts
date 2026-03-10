import axios from './index'
import type { Outline, CreateOutlineRequest, UpdateOutlineRequest } from '@/types'

export const outlineApi = {
  list: (novelId: number) =>
    axios.get<Outline[]>(`/novels/${novelId}/outlines`),

  getById: (id: number) =>
    axios.get<Outline>(`/outlines/${id}`),

  create: (novelId: number, data: CreateOutlineRequest) =>
    axios.post<Outline>(`/novels/${novelId}/outlines`, data),

  update: (id: number, data: UpdateOutlineRequest) =>
    axios.put<Outline>(`/outlines/${id}`, data),

  getPlotHoles: (id: number) =>
    axios.get(`/outlines/${id}/plot-holes`),
}
