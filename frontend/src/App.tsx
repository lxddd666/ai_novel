import { Routes, Route, Navigate } from 'react-router-dom'
import { useAuthStore } from './stores/authStore'
import { useEffect } from 'react'
import Layout from './components/layout/Layout'
import Novels from './pages/Novels'
import NovelDetail from './pages/Novels/Detail'
import Characters from './pages/Characters'
import CharacterDetail from './pages/Characters/Detail'
import Items from './pages/Items'
import ItemDetail from './pages/Items/Detail'
import Plot from './pages/Plot'
import PlotDetail from './pages/Plot/Detail'
import Editor from './pages/Editor'
import PersonalCenter from './pages/PersonalCenter'
import AiConfig from './pages/PersonalCenter/AiConfig'

// 开发模式：自动登录
const DEV_TOKEN = 'dev-token-12345'

function PrivateRoute({ children }: { children: React.ReactNode }) {
  const { token, login } = useAuthStore()

  useEffect(() => {
    // 开发模式下自动登录
    if (!token) {
      localStorage.setItem('token', DEV_TOKEN)
      login({ username: 'dev', password: 'dev' }).catch(() => {})
    }
  }, [])

  return token ? <>{children}</> : <Navigate to="/app" />
}

export default function App() {
  return (
    <Routes>
      <Route
        path="/app"
        element={
          <PrivateRoute>
            <Layout />
          </PrivateRoute>
        }
      >
        <Route index element={<Navigate to="/app/novels" />} />
        <Route path="personal-center" element={<PersonalCenter />} />
        <Route path="personal-center/ai-configs" element={<AiConfig />} />
        <Route path="novels" element={<Novels />} />
        <Route path="novels/:id" element={<NovelDetail />} />
        <Route path="novels/:novelId/chapters/:chapterId" element={<Editor />} />
        <Route path="novels/:novelId/characters" element={<Characters />} />
        <Route path="novels/:novelId/characters/:id" element={<CharacterDetail />} />
        <Route path="novels/:novelId/items" element={<Items />} />
        <Route path="novels/:novelId/items/:id" element={<ItemDetail />} />
        <Route path="novels/:novelId/plot" element={<Plot />} />
        <Route path="novels/:novelId/plot/:id" element={<PlotDetail />} />
      </Route>
      <Route path="/" element={<Navigate to="/app" />} />
    </Routes>
  )
}
