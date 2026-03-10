import { useNavigate } from 'react-router-dom'
import { useAuthStore } from '@/stores/authStore'
import styles from './Header.module.css'

export default function Header() {
  const navigate = useNavigate()
  const { user, logout } = useAuthStore()

  const handleLogout = () => {
    logout()
    navigate('/login')
  }

  return (
    <header className={styles.header}>
      <div className={styles.title}>智能小说创作平台</div>
      <div className={styles.actions}>
        <span className={styles.username}>{user?.username}</span>
        <button className={styles.logout} onClick={handleLogout}>
          退出
        </button>
      </div>
    </header>
  )
}
