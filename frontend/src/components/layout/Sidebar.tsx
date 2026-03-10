import { NavLink, useParams } from 'react-router-dom'
import styles from './Sidebar.module.css'

const menuItems = [
  { path: '/app/novels', label: '小说', icon: '📚' },
  { path: '/app/personal-center', label: '个人中心', icon: '👤' },
]

export default function Sidebar() {
  const { novelId } = useParams()

  const novelItems = novelId
    ? [
        { path: `/app/novels/${novelId}/characters`, label: '角色', icon: '👥' },
        { path: `/app/novels/${novelId}/items`, label: '物品', icon: '🎁' },
        { path: `/app/novels/${novelId}/plot`, label: '情节', icon: '🗺️' },
      ]
    : []

  return (
    <aside className={styles.sidebar}>
      <div className={styles.logo}>
        <span className={styles.logoIcon}>N</span>
        <span className={styles.logoText}>NovelAI</span>
      </div>

      <nav className={styles.nav}>
        <div className={styles.section}>
          <span className={styles.sectionTitle}>导航</span>
          {menuItems.map((item) => (
            <NavLink
              key={item.path}
              to={item.path}
              className={({ isActive }) =>
                `${styles.navItem} ${isActive ? styles.active : ''}`
              }
            >
              <span className={styles.icon}>{item.icon}</span>
              <span>{item.label}</span>
            </NavLink>
          ))}
        </div>

        {novelItems.length > 0 && (
          <div className={styles.section}>
            <span className={styles.sectionTitle}>当前小说</span>
            {novelItems.map((item) => (
              <NavLink
                key={item.path}
                to={item.path}
                className={({ isActive }) =>
                  `${styles.navItem} ${isActive ? styles.active : ''}`
                }
              >
                <span className={styles.icon}>{item.icon}</span>
                <span>{item.label}</span>
              </NavLink>
            ))}
          </div>
        )}
      </nav>
    </aside>
  )
}
