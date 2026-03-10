import { useEffect, useState } from 'react'
import { useParams } from 'react-router-dom'
import { outlineApi } from '@/api/outline'
import { plotHoleApi } from '@/api/plotHole'
import Loader from '@/components/common/Loader'
import type { Outline, PlotHole } from '@/types'
import styles from './Detail.module.css'

export default function PlotDetail() {
  const { id } = useParams<{ id: string }>()
  const [outline, setOutline] = useState<Outline | null>(null)
  const [plotHoles, setPlotHoles] = useState<PlotHole[]>([])
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    if (!id) return
    Promise.all([
      outlineApi.getById(Number(id)).then((r) => r.data),
      outlineApi.getPlotHoles(Number(id)).then((r) => r.data),
    ])
      .then(([o, p]) => {
        setOutline(o)
        setPlotHoles(p)
      })
      .finally(() => setLoading(false))
  }, [id])

  if (loading || !outline) {
    return (
      <div className={styles.loading}>
        <Loader size="lg" />
      </div>
    )
  }

  return (
    <div className={styles.container}>
      <div className={styles.header}>
        <h1 className={styles.title}>{outline.title || '未命名大纲'}</h1>
        {outline.map_name && <span className={styles.mapName}>{outline.map_name}</span>}
      </div>

      <div className={styles.section}>
        <h3>概要</h3>
        <p>{outline.summary || '暂无'}</p>
      </div>

      <div className={styles.section}>
        <h3>转折点</h3>
        <p>{outline.turning_point || '暂无'}</p>
      </div>

      <div className={styles.section}>
        <h3>主角发展</h3>
        <p>{outline.character_growth || '暂无'}</p>
      </div>

      <div className={styles.section}>
        <h3>坑列表</h3>
        {plotHoles.length === 0 ? (
          <p className={styles.empty}>暂无坑</p>
        ) : (
          <div className={styles.plotHoles}>
            {plotHoles.map((ph) => (
              <div key={ph.id} className={styles.plotHole}>
                <span className={`${styles.status} ${ph.status === 1 ? styles.filled : styles.unfilled}`}>
                  {ph.status === 1 ? '已填' : '未填'}
                </span>
                <span className={styles.plotHoleTitle}>{ph.title}</span>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  )
}
