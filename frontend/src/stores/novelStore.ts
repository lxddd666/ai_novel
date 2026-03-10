import { create } from 'zustand'
import type { Novel, CreateNovelRequest } from '@/types'
import { novelApi } from '@/api/novel'

interface NovelState {
  novels: Novel[]
  currentNovel: Novel | null
  loading: boolean

  fetchNovels: () => Promise<void>
  setCurrentNovel: (novel: Novel | null) => void
  createNovel: (data: CreateNovelRequest) => Promise<Novel>
  updateNovel: (id: number, data: Partial<CreateNovelRequest>) => Promise<Novel>
  deleteNovel: (id: number) => Promise<void>
}

export const useNovelStore = create<NovelState>((set, get) => ({
  novels: [],
  currentNovel: null,
  loading: false,

  fetchNovels: async () => {
    set({ loading: true })
    try {
      const data = await novelApi.list()
      // 确保 data 是数组
      set({ novels: Array.isArray(data) ? data : [] })
    } catch (e) {
      console.error('Failed to fetch novels:', e)
      set({ novels: [] })
    } finally {
      set({ loading: false })
    }
  },

  setCurrentNovel: (novel) => set({ currentNovel: novel }),

  createNovel: async (data) => {
    const novel = await novelApi.create(data)
    set({ novels: [...get().novels, novel] })
    return novel
  },

  updateNovel: async (id, data) => {
    const novel = await novelApi.update(id, data)
    set({
      novels: get().novels.map((n) => (n.id === id ? novel : n)),
      currentNovel: get()?.currentNovel?.id === id ? novel : get().currentNovel,
    })
    return novel
  },

  deleteNovel: async (id) => {
    await novelApi.delete(id)
    set({
      novels: get().novels.filter((n) => n.id !== id),
      currentNovel: get()?.currentNovel?.id === id ? null : get().currentNovel,
    })
  },
}))
