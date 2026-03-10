import { useEffect, useState } from 'react'
import { useParams } from 'react-router-dom'
import { characterApi } from '@/api/character'
import Loader from '@/components/common/Loader'
import type { Character } from '@/types'
import styles from './Detail.module.css'

export default function CharacterDetail() {
  const { id } = useParams<{ id: string }>()
  const [character, setCharacter] = useState<Character | null>(null)
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    if (!id) return
    characterApi
      .getById(Number(id))
      .then((res) => setCharacter(res.data))
      .finally(() => setLoading(false))
  }, [id])

  if (loading || !character) {
    return (
      <div className={styles.loading}>
        <Loader size="lg" />
      </div>
    )
  }

  return (
    <div className={styles.container}>
      <div className={styles.header}>
        <div className={styles.avatar}>
          {character.avatar_url ? (
            <img src={character.avatar_url} alt={character.name} />
          ) : (
            <span>{character.name[0]}</span>
          )}
        </div>
        <div className={styles.info}>
          <h1 className={styles.name}>{character.name}</h1>
          {character.relation_to_main && (
            <span className={styles.relation}>{character.relation_to_main}</span>
          )}
        </div>
      </div>

      <div className={styles.content}>
        <div className={styles.section}>
          <h3 className={styles.sectionTitle}>性格描述</h3>
          <p>{character.personality || '暂无'}</p>
        </div>

        <div className={styles.section}>
          <h3 className={styles.sectionTitle}>背景故事</h3>
          <p>{character.background || '暂无'}</p>
        </div>

        <div className={styles.section}>
          <h3 className={styles.sectionTitle}>当前位置</h3>
          <p>{character.current_location || '暂无'}</p>
        </div>

        <div className={styles.tags}>
          {character.is_dead && <span className={styles.tagDead}>已故</span>}
          {character.has_future_plot && <span className={styles.tagFuture}>有后续剧情</span>}
        </div>
      </div>
    </div>
  )
}
