import axios from './index'
import type { PlotHole, CreatePlotHoleRequest, UpdatePlotHoleRequest } from '@/types'

export const plotHoleApi = {
  list: (novelId: number) =>
    axios.get<PlotHole[]>(`/novels/${novelId}/plot-holes`),

  listByOutline: (outlineId: number) =>
    axios.get<PlotHole[]>(`/outlines/${outlineId}/plot-holes`),

  getById: (id: number) =>
    axios.get<PlotHole>(`/plot-holes/${id}`),

  create: (outlineId: number, data: CreatePlotHoleRequest) =>
    axios.post<PlotHole>(`/outlines/${outlineId}/plot-holes`, data),

  update: (id: number, data: UpdatePlotHoleRequest) =>
    axios.put<PlotHole>(`/plot-holes/${id}`, data),
}
