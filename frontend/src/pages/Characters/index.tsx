import { useEffect, useState } from 'react'
import { useParams, Link } from 'react-router-dom'
import { characterApi } from '@/api/character'
import Button from '@/components/common/Button'
import Card from '@/components/common/Card'
import Modal from '@/components/common/Modal'
import Input from '@/components/common/Input'
import Loader from '@/components/common/Loader'
import type { Character } from '@/types'
import styles from './index.module.css'

export default function Characters() {
  const { novelId } = useParams<{ novelId: string }>()
  const [characters, setCharacters] = useState<Character[]>([])
  const [loading, setLoading] = useState(true)
  const [isModalOpen, setIsModalOpen] = useState(false)
  const [filter, setFilter] = useState<'all' | 'alive' | 'dead' | 'future'>('all')
  const [newCharacter, setNewCharacter] = useState({ name: '' })
  const [isCreating, setIsCreating] = useState(false)

  useEffect(() => {
    if (!novelId) return
    setLoading(true)
    characterApi
      .list(Number(novelId))
      .then((res) => setCharacters(res.data))
      .finally(() => setLoading(false))
  }, [novelId])

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault()
    if (!novelId) return

    setIsCreating(true)
    try {
      const res = await characterApi.create(Number(novelId), {
        name: newCharacter.name,
      })
      setCharacters([...characters, res.data])
      setIsModalOpen(false)
      setNewCharacter({ name: '' })
    } finally {
      setIsCreating(false)
    }
  }

  const filteredCharacters = characters.filter((c) => {
    if (filter === 'alive') return !c.is_dead
    if (filter === 'dead') return c.is_dead
    if (filter === 'future') return c.has_future_plot
    return true
  })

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
        <h1 className={styles.title}>角色画廊</h1>
        <Button onClick={() => setIsModalOpen(true)}>创建角色</Button>
      </div>

      <div className={styles.filters}>
        <button
          className={`${styles.filterBtn} ${filter === 'all' ? styles.active : ''}`}
          onClick={() => setFilter('all')}
        >
          全部
        </button>
        <button
          className={`${styles.filterBtn} ${filter === 'alive' ? styles.active : ''}`}
          onClick={() => setFilter('alive')}
        >
          存活
        </button>
        <button
          className={`${styles.filterBtn} ${filter === 'dead' ? styles.active : ''}`}
          onClick={() => setFilter('dead')}
        >
          已故
        </button>
        <button
          className={`${styles.filterBtn} ${filter === 'future' ? styles.active : ''}`}
          onClick={() => setFilter('future')}
        >
          有后续
        </button>
      </div>

      {filteredCharacters.length === 0 ? (
        <div className={styles.empty}>
          <p>还没有角色，快来创建第一个角色吧!</p>
        </div>
      ) : (
        <div className={styles.grid}>
          {filteredCharacters.map((character) => (
            <Link
              key={character.id}
              to={`/app/novels/${novelId}/characters/${character.id}`}
              className={styles.link}
            >
              <Card hover className={styles.card}>
                <div className={styles.avatar}>
                  {character.avatar_url ? (
                    <img src={character.avatar_url} alt={character.name} />
                  ) : (
                    <span>{character.name[0]}</span>
                  )}
                </div>
                <h3 className={styles.name}>{character.name}</h3>
                <p className={styles.personality}>{character.personality || '暂无性格描述'}</p>
                <div className={styles.tags}>
                  {character.is_dead && <span className={styles.tagDead}>已故</span>}
                  {character.has_future_plot && <span className={styles.tagFuture}>有后续</span>}
                  {character.relation_to_main && (
                    <span className={styles.tag}>{character.relation_to_main}</span>
                  )}
                </div>
              </Card>
            </Link>
          ))}
        </div>
      )}

      <Modal isOpen={isModalOpen} onClose={() => setIsModalOpen(false)} title="创建角色">
        <form onSubmit={handleCreate} className={styles.form}>
          <Input
            label="角色名称"
            value={newCharacter.name}
            onChange={(e) => setNewCharacter({ ...newCharacter, name: e.target.value })}
            placeholder="请输入角色名称"
            required
          />
          <div className={styles.actions}>
            <Button type="button" variant="secondary" onClick={() => setIsModalOpen(false)}>
              取消
            </Button>
            <Button type="submit" loading={isCreating}>
              创建
            </Button>
          </div>
        </form>
      </Modal>
    </div>
  )
}
