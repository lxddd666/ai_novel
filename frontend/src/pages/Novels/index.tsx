import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import { useNovelStore } from '@/stores/novelStore'
import Button from '@/components/common/Button'
import Card from '@/components/common/Card'
import Modal from '@/components/common/Modal'
import Input from '@/components/common/Input'
import Loader from '@/components/common/Loader'
import styles from './index.module.css'

export default function Novels() {
  const { novels, loading, fetchNovels, createNovel, deleteNovel } = useNovelStore()
  const [isModalOpen, setIsModalOpen] = useState(false)
  const [newNovel, setNewNovel] = useState({ title: '', description: '' })
  const [isCreating, setIsCreating] = useState(false)

  useEffect(() => {
    fetchNovels()
  }, [fetchNovels])

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault()
    setIsCreating(true)
    try {
      await createNovel(newNovel)
      setIsModalOpen(false)
      setNewNovel({ title: '', description: '' })
    } finally {
      setIsCreating(false)
    }
  }

  const handleDelete = async (id: number, e: React.MouseEvent) => {
    e.preventDefault()
    if (confirm('确定要删除这本小说吗?')) {
      await deleteNovel(id)
    }
  }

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
        <h1 className={styles.title}>我的小说</h1>
        <Button onClick={() => setIsModalOpen(true)}>创建小说</Button>
      </div>

      {(!novels || novels.length === 0) ? (
        <div className={styles.empty}>
          <p>还没有小说，快来创建您的第一部作品吧!</p>
        </div>
      ) : (
        <div className={styles.grid}>
          {novels?.map((novel) => (
            <Link key={novel.id} to={`/app/novels/${novel.id}`} className={styles.link}>
              <Card hover className={styles.card}>
                <h3 className={styles.novelTitle}>{novel.title}</h3>
                <p className={styles.description}>{novel.description || '暂无简介'}</p>
                <div className={styles.meta}>
                  <span>创建于 {new Date(novel.created_at).toLocaleDateString()}</span>
                </div>
                <button
                  className={styles.delete}
                  onClick={(e) => handleDelete(novel.id, e)}
                >
                  删除
                </button>
              </Card>
            </Link>
          ))}
        </div>
      )}

      <Modal isOpen={isModalOpen} onClose={() => setIsModalOpen(false)} title="创建小说">
        <form onSubmit={handleCreate} className={styles.form}>
          <Input
            label="小说标题"
            value={newNovel.title}
            onChange={(e) => setNewNovel({ ...newNovel, title: e.target.value })}
            placeholder="请输入小说标题"
            required
          />
          <Input
            label="简介"
            value={newNovel.description}
            onChange={(e) => setNewNovel({ ...newNovel, description: e.target.value })}
            placeholder="请输入小说简介"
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
