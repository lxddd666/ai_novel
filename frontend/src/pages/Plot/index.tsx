import { useEffect, useState } from 'react'
import { useParams, Link } from 'react-router-dom'
import { outlineApi } from '@/api/outline'
import Button from '@/components/common/Button'
import Card from '@/components/common/Card'
import Loader from '@/components/common/Loader'
import type { Outline } from '@/types'
import styles from './index.module.css'

export default function Plot() {
  const { novelId } = useParams<{ novelId: string }>()
  const [outlines, setOutlines] = useState<Outline[]>([])
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    if (!novelId) return
    setLoading(true)
    outlineApi
      .list(Number(novelId))
      .then((res) => setOutlines(res.data))
      .finally(() => setLoading(false))
  }, [novelId])

  if (loading) {
    return (
      <div className={styles.loading}>
        <Loader size="lg" />
      </div>
    )
  }

  return (
    <div className={styles.container}>
      <div className={styles.header}>
        <h1 className={styles.title}>情节线索板</h1>
      </div>

      {outlines.length === 0 ? (
        <div className={styles.empty}>
          <p>还没有大纲，快来创建第一个情节大纲吧!</p>
        </div>
      ) : (
        <div className={styles.grid}>
          {outlines.map((outline) => (
            <Link
              key={outline.id}
              to={`/app/novels/${novelId}/plot/${outline.id}`}
              className={styles.link}
            >
              <Card hover className={styles.card}>
                <h3 className={styles.outlineTitle}>{outline.title || '未命名大纲'}</h3>
                {outline.map_name && (
                  <span className={styles.mapName}>{outline.map_name}</span>
                )}
                <p className={styles.summary}>{outline.summary || '暂无概要'}</p>
                <div className={styles.status}>
                  {outline.status === 0 && <span className={styles.status0}>待生成</span>}
                  {outline.status === 1 && <span className={styles.status1}>生成中</span>}
                  {outline.status === 2 && <span className={styles.status2}>已完成</span>}
                </div>
              </Card>
            </Link>
          ))}
        </div>
      )}
    </div>
  )
}
