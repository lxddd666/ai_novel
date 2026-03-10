import axios from './index'
import type { Character, CreateCharacterRequest, UpdateCharacterRequest } from '@/types'

export const characterApi = {
  list: (novelId: number) =>
    axios.get<Character[]>(`/novels/${novelId}/characters`),

  getById: (id: number) =>
    axios.get<Character>(`/characters/${id}`),

  create: (novelId: number, data: CreateCharacterRequest) =>
    axios.post<Character>(`/novels/${novelId}/characters`, data),

  update: (id: number, data: UpdateCharacterRequest) =>
    axios.put<Character>(`/characters/${id}`, data),

  delete: (id: number) =>
    axios.delete(`/characters/${id}`),

  getItems: (id: number) =>
    axios.get(`/characters/${id}/items`),
}
