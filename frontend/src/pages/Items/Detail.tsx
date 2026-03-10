import { useEffect, useState } from 'react'
import { useParams } from 'react-router-dom'
import { itemApi } from '@/api/item'
import Loader from '@/components/common/Loader'
import type { Item } from '@/types'
import styles from './Detail.module.css'

export default function ItemDetail() {
  const { id } = useParams<{ id: string }>()
  const [item, setItem] = useState<Item | null>(null)
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    if (!id) return
    itemApi
      .getById(Number(id))
      .then((res) => setItem(res.data))
      .finally(() => setLoading(false))
  }, [id])

  if (loading || !item) {
    return (
      <div className={styles.loading}>
        <Loader size="lg" />
      </div>
    )
  }

  return (
    <div className={styles.container}>
      <div className={styles.header}>
        <div className={styles.icon}>
          {item.image_url ? (
            <img src={item.image_url} alt={item.name} />
          ) : (
            <span>🎁</span>
          )}
        </div>
        <div>
          <h1 className={styles.name}>{item.name}</h1>
          {item.category && <span className={styles.category}>{item.category}</span>}
        </div>
      </div>

      <div className={styles.section}>
        <h3>描述</h3>
        <p>{item.description || '暂无'}</p>
      </div>

      <div className={styles.section}>
        <h3>功能说明</h3>
        <p>{item.function_desc || '暂无'}</p>
      </div>

      <div className={styles.section}>
        <h3>当前位置</h3>
        <p>{item.current_location || '暂无'}</p>
      </div>
    </div>
  )
}
