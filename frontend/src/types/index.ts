// User types
export interface User {
  id: number
  username: string
  email: string
  created_at: string
  updated_at: string
}

export interface AuthResponse {
  token: string
  user: User
}

export interface LoginRequest {
  username: string
  password: string
}

export interface RegisterRequest {
  username: string
  email: string
  password: string
}

// AI Config types
export interface AiConfig {
  id: number
  user_id: number
  name: string
  provider: string
  api_key: string
  base_url: string
  is_enabled: boolean
  created_at: string
}

export interface CreateAiConfigRequest {
  name: string
  provider: string
  api_key: string
  base_url?: string
  is_enabled?: boolean
}

export interface UpdateAiConfigRequest {
  name?: string
  provider?: string
  api_key?: string
  base_url?: string
  is_enabled?: boolean
}

// Novel types
export interface Novel {
  id: number
  user_id: number
  title: string
  description?: string
  settings?: Record<string, unknown>
  created_at: string
  updated_at: string
}

export interface CreateNovelRequest {
  title: string
  description?: string
  settings?: Record<string, unknown>
}

export interface UpdateNovelRequest {
  title?: string
  description?: string
  settings?: Record<string, unknown>
}

// Chapter types
export interface Chapter {
  id: number
  novel_id: number
  chapter_number: number
  title: string
  content?: string
  outline_id?: number
  status: number
  word_count: number
  created_at: string
  updated_at: string
}

export interface CreateChapterRequest {
  chapter_number: number
  title: string
}

export interface UpdateChapterRequest {
  title?: string
  content?: string
  status?: number
}

// Character types
export interface Character {
  id: number
  novel_id: number
  name: string
  avatar_url?: string
  personality?: string
  background?: string
  relation_to_main?: string
  current_location?: string
  is_dead: boolean
  has_future_plot: boolean
  character_arc?: Record<string, unknown>
  created_at: string
  updated_at: string
}

export interface CreateCharacterRequest {
  name: string
  avatar_url?: string
  personality?: string
  background?: string
  relation_to_main?: string
  current_location?: string
  is_dead?: boolean
  has_future_plot?: boolean
}

export interface UpdateCharacterRequest {
  name?: string
  avatar_url?: string
  personality?: string
  background?: string
  relation_to_main?: string
  current_location?: string
  is_dead?: boolean
  has_future_plot?: boolean
}

// Item types
export interface Item {
  id: number
  novel_id: number
  name: string
  description?: string
  image_url?: string
  category?: string
  function_desc?: string
  current_holder?: number
  current_location?: string
  created_at: string
  updated_at: string
}

export interface CreateItemRequest {
  name: string
  description?: string
  image_url?: string
  category?: string
  function_desc?: string
  current_holder?: number
  current_location?: string
}

// Outline types
export interface Outline {
  id: number
  novel_id: number
  chapter_id?: number
  title?: string
  map_name?: string
  summary?: string
  plot_points?: unknown[]
  turning_point?: string
  characters_involved?: number[]
  items_involved?: number[]
  character_growth?: string
  status: number
  created_at: string
  updated_at: string
}

export interface CreateOutlineRequest {
  chapter_id?: number
  title?: string
  map_name?: string
  summary?: string
  plot_points?: unknown[]
  turning_point?: string
  characters_involved?: number[]
  items_involved?: number[]
  character_growth?: string
}

export interface UpdateOutlineRequest {
  title?: string
  map_name?: string
  summary?: string
  plot_points?: unknown[]
  turning_point?: string
  characters_involved?: number[]
  items_involved?: number[]
  character_growth?: string
  status?: number
}

// Plot Hole types
export interface PlotHole {
  id: number
  outline_id: number
  title: string
  description?: string
  status: number
  filled_at?: string
  related_outline_id?: number
  created_at: string
}

export interface CreatePlotHoleRequest {
  title: string
  description?: string
}

export interface UpdatePlotHoleRequest {
  title?: string
  description?: string
  status?: number
  related_outline_id?: number
}
