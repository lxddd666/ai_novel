import { Link } from 'react-router-dom'
import { useAuthStore } from '@/stores/authStore'
import Card from '@/components/common/Card'
import styles from './index.module.css'

export default function PersonalCenter() {
  const { user } = useAuthStore()

  return (
    <div className={styles.container}>
      <h1 className={styles.title}>个人中心</h1>

      <div className={styles.info}>
        <Card className={styles.card}>
          <div className={styles.avatar}>{user?.username[0].toUpperCase()}</div>
          <div className={styles.userInfo}>
            <h2 className={styles.username}>{user?.username}</h2>
            <p className={styles.email}>{user?.email}</p>
          </div>
        </Card>
      </div>

      <div className={styles.menu}>
        <Link to="/app/personal-center/ai-configs" className={styles.menuItem}>
          <span className={styles.menuIcon}>🤖</span>
          <span>AI模型配置</span>
          <span className={styles.arrow}>→</span>
        </Link>
      </div>
    </div>
  )
}
